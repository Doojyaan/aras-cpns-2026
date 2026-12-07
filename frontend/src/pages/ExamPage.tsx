import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import {
  AlertTriangle,
  CheckCircle2,
  ChevronLeft,
  ChevronRight,
  Clock,
  Flag,
  Grid2x2,
  WifiOff,
} from "lucide-react";
import {
  ActiveAttemptItem,
  ApiClientError,
  AttemptState,
  api,
} from "../lib/api";

interface ExamPageProps {
  attemptId: string;
  onFinished: (attemptId: string) => void;
  onExit: () => void;
}

interface QueuedAnswer {
  position: number;
  selected_key: string | null;
  flagged: boolean;
  client_seq: number;
}

function queueStorageKey(attemptId: string) {
  return `aras_offline_queue_${attemptId}`;
}

function readQueue(attemptId: string): Record<number, QueuedAnswer> {
  try {
    const raw = localStorage.getItem(queueStorageKey(attemptId));
    return raw ? (JSON.parse(raw) as Record<number, QueuedAnswer>) : {};
  } catch {
    return {};
  }
}

function writeQueue(attemptId: string, q: Record<number, QueuedAnswer>) {
  try {
    if (Object.keys(q).length === 0) {
      localStorage.removeItem(queueStorageKey(attemptId));
    } else {
      localStorage.setItem(queueStorageKey(attemptId), JSON.stringify(q));
    }
  } catch {
    // ignore storage quota
  }
}

function formatCountdown(totalSec: number): string {
  const clamped = Math.max(0, Math.floor(totalSec));
  const h = Math.floor(clamped / 3600);
  const m = Math.floor((clamped % 3600) / 60);
  const s = clamped % 60;
  if (h > 0) {
    return `${String(h).padStart(2, "0")}:${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
  }
  return `${String(m).padStart(2, "0")}:${String(s).padStart(2, "0")}`;
}

export function ExamPage({ attemptId, onFinished, onExit }: ExamPageProps) {
  const [state, setState] = useState<AttemptState | null>(null);
  const [items, setItems] = useState<ActiveAttemptItem[]>([]);
  const [currentIdx, setCurrentIdx] = useState(0);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [syncState, setSyncState] = useState<"saved" | "saving" | "offline">("saved");
  const [pendingCount, setPendingCount] = useState(0);
  const [remainingSec, setRemainingSec] = useState<number>(0);
  const [multiTabWarning, setMultiTabWarning] = useState(false);
  const [confirmOpen, setConfirmOpen] = useState(false);
  const [finishing, setFinishing] = useState(false);
  const [showNavMobile, setShowNavMobile] = useState(false);

  const serverOffsetRef = useRef<number>(0);
  const deadlineMsRef = useRef<number>(0);
  const seqMapRef = useRef<Record<number, number>>({});
  const autoFinishTriggeredRef = useRef(false);
  const onFinishedRef = useRef(onFinished);
  onFinishedRef.current = onFinished;

  // Calm exam mode body class
  useEffect(() => {
    document.body.classList.add("exam-calm-mode");
    return () => document.body.classList.remove("exam-calm-mode");
  }, []);

  // Multi-tab detection via BroadcastChannel
  useEffect(() => {
    if (typeof BroadcastChannel === "undefined") return;
    const ch = new BroadcastChannel("aras_exam_tab");
    const tabId = `${Date.now()}-${Math.random()}`;
    ch.postMessage({ type: "ping", attemptId, tabId });
    ch.onmessage = (ev) => {
      const msg = ev.data;
      if (!msg || msg.attemptId !== attemptId || msg.tabId === tabId) return;
      if (msg.type === "ping") {
        setMultiTabWarning(true);
        ch.postMessage({ type: "pong", attemptId, tabId });
      } else if (msg.type === "pong") {
        setMultiTabWarning(true);
      }
    };
    return () => ch.close();
  }, [attemptId]);

  const flushQueue = useCallback(async () => {
    const q = readQueue(attemptId);
    const entries = Object.values(q);
    setPendingCount(entries.length);
    if (entries.length === 0) {
      setSyncState("saved");
      return;
    }

    setSyncState("saving");
    let anyFailed = false;
    const nextQueue = { ...q };

    for (const entry of entries) {
      try {
        const res = await api.skdSaveAnswer(attemptId, entry.position, {
          selected_key: entry.selected_key,
          flagged: entry.flagged,
          client_seq: entry.client_seq,
        });
        delete nextQueue[entry.position];
        seqMapRef.current[entry.position] = Math.max(
          seqMapRef.current[entry.position] ?? 0,
          res.answer_version,
        );
      } catch (e) {
        if (e instanceof ApiClientError && e.code === "ATTEMPT_CLOSED") {
          writeQueue(attemptId, {});
          onFinishedRef.current(attemptId);
          return;
        }
        if (e instanceof ApiClientError && e.code === "STALE_ANSWER") {
          delete nextQueue[entry.position];
        } else {
          anyFailed = true;
        }
      }
    }

    writeQueue(attemptId, nextQueue);
    const remaining = Object.keys(nextQueue).length;
    setPendingCount(remaining);
    setSyncState(anyFailed || remaining > 0 ? "offline" : "saved");
  }, [attemptId]);

  const loadState = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const st = await api.skdGetAttempt(attemptId);
      if (st.status !== "active") {
        onFinishedRef.current(attemptId);
        return;
      }
      const serverNowMs = new Date(st.server_now).getTime();
      serverOffsetRef.current = serverNowMs - Date.now();
      deadlineMsRef.current = new Date(st.deadline_at).getTime();
      setRemainingSec(Math.max(0, Math.floor((deadlineMsRef.current - serverNowMs) / 1000)));

      // Merge any queued offline answers whose client_seq > server answer_version
      const q = readQueue(attemptId);
      const merged = st.items.map((item) => {
        const queued = q[item.position];
        const baseVer = item.answer_version;
        if (queued && queued.client_seq > baseVer) {
          seqMapRef.current[item.position] = queued.client_seq;
          return {
            ...item,
            selected_key: queued.selected_key,
            flagged: queued.flagged,
            answer_version: queued.client_seq,
          };
        }
        seqMapRef.current[item.position] = baseVer;
        return item;
      });

      setState(st);
      setItems(merged);
      setPendingCount(Object.keys(q).length);
      if (Object.keys(q).length > 0) {
        void flushQueue();
      }
    } catch (e) {
      setError(e instanceof Error ? e.message : "Gagal memuat sesi ujian.");
    } finally {
      setLoading(false);
    }
  }, [attemptId, flushQueue]);

  useEffect(() => {
    void loadState();
  }, [loadState]);

  useEffect(() => {
    const onOnline = () => void flushQueue();
    window.addEventListener("online", onOnline);
    return () => window.removeEventListener("online", onOnline);
  }, [flushQueue]);

  // Server-calibrated countdown timer
  useEffect(() => {
    if (!state || state.status !== "active") return;
    const timer = window.setInterval(() => {
      const estNow = Date.now() + serverOffsetRef.current;
      const rem = Math.max(0, Math.floor((deadlineMsRef.current - estNow) / 1000));
      setRemainingSec(rem);
      if (rem === 0 && !autoFinishTriggeredRef.current) {
        autoFinishTriggeredRef.current = true;
        void api
          .skdFinishAttempt(attemptId)
          .catch(() => undefined)
          .finally(() => onFinishedRef.current(attemptId));
      }
    }, 1000);
    return () => window.clearInterval(timer);
  }, [attemptId, state]);

  const updateCurrentAnswer = useCallback(
    (selected_key: string | null, flagged: boolean) => {
      const item = items[currentIdx];
      if (!item) return;
      const nextSeq = (seqMapRef.current[item.position] ?? item.answer_version ?? 0) + 1;
      seqMapRef.current[item.position] = nextSeq;

      setItems((prev) =>
        prev.map((it) =>
          it.position === item.position
            ? { ...it, selected_key, flagged, answer_version: nextSeq }
            : it,
        ),
      );

      const q = readQueue(attemptId);
      q[item.position] = {
        position: item.position,
        selected_key,
        flagged,
        client_seq: nextSeq,
      };
      writeQueue(attemptId, q);
      setPendingCount(Object.keys(q).length);
      void flushQueue();
    },
    [attemptId, currentIdx, flushQueue, items],
  );

  // Keyboard shortcuts (A-E, Left/Right, F)
  useEffect(() => {
    function onKeyDown(e: KeyboardEvent) {
      if (confirmOpen || !items.length) return;
      const tag = (e.target as HTMLElement | null)?.tagName;
      if (tag === "INPUT" || tag === "TEXTAREA" || tag === "SELECT") return;

      const cur = items[currentIdx];
      if (!cur) return;
      const up = e.key.toUpperCase();
      if (["A", "B", "C", "D", "E"].includes(up)) {
        e.preventDefault();
        updateCurrentAnswer(up, cur.flagged);
      } else if (e.key === "ArrowRight") {
        e.preventDefault();
        setCurrentIdx((i) => Math.min(items.length - 1, i + 1));
      } else if (e.key === "ArrowLeft") {
        e.preventDefault();
        setCurrentIdx((i) => Math.max(0, i - 1));
      } else if (up === "F") {
        e.preventDefault();
        updateCurrentAnswer(cur.selected_key, !cur.flagged);
      }
    }
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [confirmOpen, currentIdx, items, updateCurrentAnswer]);

  async function handleConfirmFinish() {
    setFinishing(true);
    try {
      await flushQueue();
      await api.skdFinishAttempt(attemptId);
      writeQueue(attemptId, {});
      onFinished(attemptId);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Gagal menyelesaikan ujian.");
      setFinishing(false);
      setConfirmOpen(false);
    }
  }

  const stats = useMemo(() => {
    let answered = 0;
    let flagged = 0;
    for (const it of items) {
      if (it.selected_key) answered += 1;
      if (it.flagged) flagged += 1;
    }
    return { answered, flagged, unanswered: items.length - answered };
  }, [items]);

  const sectionStarts = useMemo(() => {
    const map: { section: string; index: number }[] = [];
    const seen = new Set<string>();
    items.forEach((it, idx) => {
      if (!seen.has(it.section)) {
        seen.add(it.section);
        map.push({ section: it.section, index: idx });
      }
    });
    return map;
  }, [items]);

  if (loading) {
    return (
      <div className="mx-auto max-w-4xl px-4 py-16 text-center text-sm text-[var(--text-secondary)]">
        Memuat sesi ujian CAT...
      </div>
    );
  }

  if (error || !state || items.length === 0) {
    return (
      <div className="mx-auto max-w-xl px-4 py-16">
        <div className="paper-surface rounded-2xl p-6 text-center">
          <p className="text-sm font-semibold text-[var(--accent-primary)]">
            {error ?? "Sesi ujian tidak dapat dimuat."}
          </p>
          <button
            type="button"
            onClick={onExit}
            className="mt-4 min-h-[44px] rounded-full bg-[var(--text-primary)] px-5 text-sm font-semibold text-white"
          >
            Kembali ke Belajar
          </button>
        </div>
      </div>
    );
  }

  const current = items[currentIdx];
  const isLowTime = remainingSec <= 300;

  return (
    <div className="min-h-screen bg-[#f5f7fa] text-[var(--text-primary)]">
      {/* Calm Opaque Sticky Exam Header */}
      <header className="sticky top-0 z-30 border-b border-[var(--border-hairline)] bg-white/95 backdrop-blur">
        <div className="mx-auto flex h-16 max-w-[1360px] items-center justify-between gap-3 px-4 sm:px-6">
          <div className="flex items-center gap-3">
            <img src="/favicon.svg" alt="" aria-hidden="true" className="h-7 w-7" />
            <div>
              <p className="text-sm font-bold leading-none text-[var(--text-primary)]">
                ARAS CAT · {state.mode.toUpperCase()}
              </p>
              <p className="mt-1 font-mono text-[11px] text-[var(--text-muted)]">
                Terjawab {stats.answered}/{items.length}
                {stats.flagged > 0 ? ` · Ragu ${stats.flagged}` : ""}
              </p>
            </div>
          </div>

          <div className="flex items-center gap-2 sm:gap-3">
            {/* Sync badge */}
            <span
              className={`hidden items-center gap-1.5 rounded-full px-3 py-1 text-xs font-medium sm:inline-flex ${
                syncState === "offline"
                  ? "bg-[var(--status-warn-bg)] text-[var(--status-warn)]"
                  : "bg-[var(--bg-subtle)] text-[var(--text-secondary)]"
              }`}
            >
              {syncState === "offline" ? (
                <>
                  <WifiOff className="h-3.5 w-3.5" aria-hidden="true" />
                  <span>Antrean offline ({pendingCount})</span>
                </>
              ) : syncState === "saving" ? (
                <span>Menyimpan...</span>
              ) : (
                <>
                  <CheckCircle2 className="h-3.5 w-3.5 text-[var(--status-ok)]" aria-hidden="true" />
                  <span>Tersimpan</span>
                </>
              )}
            </span>

            {/* Server Countdown */}
            <div
              aria-live="off"
              className={`inline-flex min-h-[40px] items-center gap-2 rounded-full border px-3.5 font-mono text-sm font-bold ${
                isLowTime
                  ? "border-[var(--accent-primary)] bg-[var(--accent-soft)] text-[var(--accent-primary)]"
                  : "border-[var(--border-strong)] bg-white text-[var(--text-primary)]"
              }`}
            >
              <Clock className="h-4 w-4" aria-hidden="true" />
              <span>{formatCountdown(remainingSec)}</span>
            </div>

            <button
              type="button"
              onClick={() => setShowNavMobile((v) => !v)}
              className="inline-flex min-h-[40px] items-center gap-1.5 rounded-full border border-[var(--border-strong)] bg-white px-3 text-xs font-semibold lg:hidden"
            >
              <Grid2x2 className="h-4 w-4" aria-hidden="true" />
              <span>Nomor</span>
            </button>

            <button
              type="button"
              onClick={() => setConfirmOpen(true)}
              className="min-h-[40px] rounded-full bg-[var(--accent-primary)] px-4 text-xs font-semibold text-white hover:bg-[var(--accent-hover)] sm:px-5 sm:text-sm"
            >
              Selesai
            </button>
          </div>
        </div>
      </header>

      {multiTabWarning && (
        <div
          role="alert"
          className="border-b border-[var(--status-warn)]/25 bg-[var(--status-warn-bg)] px-4 py-2.5 text-center text-xs font-semibold text-[var(--status-warn)]"
        >
          <AlertTriangle className="mr-1.5 inline h-3.5 w-3.5" aria-hidden="true" />
          Sesi ini terdeteksi terbuka di tab lain. Gunakan satu tab saja agar sinkronisasi jawaban
          tetap aman.
        </div>
      )}

      {/* Main Split Workspace */}
      <div className="mx-auto grid max-w-[1360px] gap-6 px-4 py-6 sm:px-6 lg:grid-cols-12">
        {/* Question Canvas */}
        <main className="lg:col-span-8">
          <article className="paper-surface rounded-2xl p-5 sm:p-8">
            <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--border-hairline)] pb-4">
              <div className="flex items-center gap-2.5">
                <span className="rounded-lg bg-[var(--text-primary)] px-2.5 py-1 font-mono text-xs font-bold text-white">
                  Soal {current.position} / {items.length}
                </span>
                <span className="font-mono text-xs font-semibold text-[var(--accent-primary)]">
                  {current.section}
                </span>
                <span className="text-xs text-[var(--text-muted)]">· {current.topic}</span>
              </div>

              <button
                type="button"
                onClick={() => updateCurrentAnswer(current.selected_key, !current.flagged)}
                aria-pressed={current.flagged}
                className={`inline-flex min-h-[38px] items-center gap-1.5 rounded-full border px-3.5 text-xs font-semibold transition ${
                  current.flagged
                    ? "border-[var(--status-warn)] bg-[var(--status-warn-bg)] text-[var(--status-warn)]"
                    : "border-[var(--border-hairline)] bg-[var(--bg-subtle)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                }`}
              >
                <Flag className="h-3.5 w-3.5" aria-hidden="true" />
                <span>{current.flagged ? "Ditandai Ragu" : "Ragu-ragu (F)"}</span>
              </button>
            </div>

            {/* Stem */}
            <div className="mt-6 max-w-[70ch] whitespace-pre-line text-base leading-relaxed text-[var(--text-primary)]">
              {current.stem}
            </div>

            {/* Inline SVG Figure (Figural & Penalaran Matriks) */}
            {current.figure_svg && (
              <div
                className="mt-5 overflow-x-auto rounded-xl border border-[var(--border-hairline)] bg-[#fbfcfd] p-4"
                dangerouslySetInnerHTML={{ __html: current.figure_svg }}
              />
            )}

            {/* Options A-E */}
            <fieldset className="mt-6 space-y-2.5">
              <legend className="sr-only">Pilihan jawaban soal {current.position}</legend>
              {current.options.map((opt) => {
                const selected = current.selected_key === opt.key;
                return (
                  <button
                    key={opt.key}
                    type="button"
                    onClick={() => updateCurrentAnswer(opt.key, current.flagged)}
                    aria-pressed={selected}
                    className={`flex min-h-[52px] w-full items-start gap-3.5 rounded-xl border p-3.5 text-left transition ${
                      selected
                        ? "border-[var(--text-primary)] bg-[#f4f6f9] ring-1 ring-[var(--text-primary)]"
                        : "border-[var(--border-hairline)] bg-white hover:border-[var(--border-strong)] hover:bg-[var(--bg-subtle)]"
                    }`}
                  >
                    <span
                      className={`mt-0.5 flex h-7 w-7 shrink-0 items-center justify-center rounded-lg font-mono text-xs font-bold ${
                        selected
                          ? "bg-[var(--text-primary)] text-white"
                          : "border border-[var(--border-strong)] bg-[var(--bg-subtle)] text-[var(--text-primary)]"
                      }`}
                    >
                      {opt.key}
                    </span>
                    <span className="text-sm leading-relaxed text-[var(--text-primary)]">
                      {opt.text}
                    </span>
                  </button>
                );
              })}
            </fieldset>

            {/* Footer Controls */}
            <div className="mt-8 flex flex-wrap items-center justify-between gap-3 border-t border-[var(--border-hairline)] pt-5">
              <button
                type="button"
                disabled={currentIdx === 0}
                onClick={() => setCurrentIdx((i) => Math.max(0, i - 1))}
                className="inline-flex min-h-[44px] items-center gap-1.5 rounded-full border border-[var(--border-strong)] bg-white px-5 text-sm font-semibold text-[var(--text-primary)] disabled:opacity-40"
              >
                <ChevronLeft className="h-4 w-4" aria-hidden="true" />
                <span>Sebelumnya</span>
              </button>

              {current.selected_key && (
                <button
                  type="button"
                  onClick={() => updateCurrentAnswer(null, current.flagged)}
                  className="text-xs font-semibold text-[var(--text-muted)] underline underline-offset-4 hover:text-[var(--text-primary)]"
                >
                  Kosongkan pilihan
                </button>
              )}

              {currentIdx < items.length - 1 ? (
                <button
                  type="button"
                  onClick={() => setCurrentIdx((i) => Math.min(items.length - 1, i + 1))}
                  className="inline-flex min-h-[44px] items-center gap-1.5 rounded-full bg-[var(--text-primary)] px-6 text-sm font-semibold text-white hover:bg-[#1f242c]"
                >
                  <span>Berikutnya</span>
                  <ChevronRight className="h-4 w-4" aria-hidden="true" />
                </button>
              ) : (
                <button
                  type="button"
                  onClick={() => setConfirmOpen(true)}
                  className="inline-flex min-h-[44px] items-center gap-1.5 rounded-full bg-[var(--accent-primary)] px-6 text-sm font-semibold text-white hover:bg-[var(--accent-hover)]"
                >
                  <span>Selesaikan Ujian</span>
                </button>
              )}
            </div>
          </article>
        </main>

        {/* Question Number Grid Sidebar */}
        <aside className={`${showNavMobile ? "block" : "hidden"} lg:col-span-4 lg:block`}>
          <div className="paper-surface sticky top-20 rounded-2xl p-5">
            <div className="flex items-center justify-between gap-2 pb-3">
              <h2 className="text-sm font-bold text-[var(--text-primary)]">Navigasi Nomor</h2>
              <button
                type="button"
                onClick={onExit}
                className="text-xs font-semibold text-[var(--text-muted)] hover:text-[var(--text-primary)]"
              >
                Keluar (tersimpan)
              </button>
            </div>

            {sectionStarts.length > 1 && (
              <div className="mb-3 flex gap-1.5">
                {sectionStarts.map((s) => (
                  <button
                    key={s.section}
                    type="button"
                    onClick={() => setCurrentIdx(s.index)}
                    className={`flex-1 rounded-lg py-1.5 font-mono text-xs font-semibold ${
                      current.section === s.section
                        ? "bg-[var(--text-primary)] text-white"
                        : "bg-[var(--bg-subtle)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                    }`}
                  >
                    {s.section}
                  </button>
                ))}
              </div>
            )}

            <div className="grid max-h-[55vh] grid-cols-5 gap-1.5 overflow-y-auto pr-1 sm:grid-cols-6 lg:grid-cols-5">
              {items.map((it, idx) => {
                const isCurrent = idx === currentIdx;
                const isAnswered = Boolean(it.selected_key);
                let cls =
                  "border-[var(--border-hairline)] bg-white text-[var(--text-secondary)] hover:border-[var(--border-strong)]";
                if (it.flagged) {
                  cls =
                    "border-[var(--status-warn)] bg-[var(--status-warn-bg)] text-[var(--status-warn)]";
                } else if (isAnswered) {
                  cls =
                    "border-[var(--status-ok)]/40 bg-[var(--status-ok-bg)] text-[var(--status-ok)]";
                }
                if (isCurrent) {
                  cls += " ring-2 ring-[var(--text-primary)] ring-offset-1 font-bold";
                }
                return (
                  <button
                    key={it.position}
                    type="button"
                    onClick={() => {
                      setCurrentIdx(idx);
                      setShowNavMobile(false);
                    }}
                    className={`flex h-10 items-center justify-center rounded-lg border font-mono text-xs transition ${cls}`}
                  >
                    {it.position}
                  </button>
                );
              })}
            </div>

            <div className="mt-4 flex flex-wrap gap-3 border-t border-[var(--border-hairline)] pt-3 text-[11px] text-[var(--text-muted)]">
              <span className="inline-flex items-center gap-1.5">
                <span className="h-2.5 w-2.5 rounded-sm bg-[var(--status-ok)]" /> Terjawab (
                {stats.answered})
              </span>
              <span className="inline-flex items-center gap-1.5">
                <span className="h-2.5 w-2.5 rounded-sm bg-[var(--status-warn)]" /> Ragu (
                {stats.flagged})
              </span>
              <span className="inline-flex items-center gap-1.5">
                <span className="h-2.5 w-2.5 rounded-sm border border-[var(--border-strong)] bg-white" />{" "}
                Kosong ({stats.unanswered})
              </span>
            </div>
          </div>
        </aside>
      </div>

      {/* Confirm Finish Modal */}
      {confirmOpen && (
        <div
          role="dialog"
          aria-modal="true"
          aria-labelledby="finish-dialog-title"
          className="fixed inset-0 z-50 flex items-center justify-center bg-black/40 p-4 backdrop-blur-sm"
        >
          <div className="paper-surface w-full max-w-md rounded-2xl p-6">
            <h2 id="finish-dialog-title" className="text-lg font-bold text-[var(--text-primary)]">
              Selesaikan Sesi Ujian?
            </h2>
            <p className="mt-2 text-sm text-[var(--text-secondary)]">
              Setelah diselesaikan, skor akan dihitung oleh server dan pembahasan seluruh soal akan
              terbuka.
            </p>
            <div className="mt-4 grid grid-cols-3 gap-2 rounded-xl bg-[var(--bg-subtle)] p-3 text-center">
              <div>
                <p className="font-mono text-lg font-bold text-[var(--status-ok)]">
                  {stats.answered}
                </p>
                <p className="text-[11px] text-[var(--text-muted)]">Terjawab</p>
              </div>
              <div>
                <p className="font-mono text-lg font-bold text-[var(--status-warn)]">
                  {stats.flagged}
                </p>
                <p className="text-[11px] text-[var(--text-muted)]">Ragu-ragu</p>
              </div>
              <div>
                <p className="font-mono text-lg font-bold text-[var(--text-primary)]">
                  {stats.unanswered}
                </p>
                <p className="text-[11px] text-[var(--text-muted)]">Kosong</p>
              </div>
            </div>
            <div className="mt-6 flex justify-end gap-2">
              <button
                type="button"
                disabled={finishing}
                onClick={() => setConfirmOpen(false)}
                className="min-h-[44px] rounded-full border border-[var(--border-strong)] bg-white px-5 text-sm font-semibold text-[var(--text-primary)]"
              >
                Batal
              </button>
              <button
                type="button"
                disabled={finishing}
                onClick={() => void handleConfirmFinish()}
                className="min-h-[44px] rounded-full bg-[var(--accent-primary)] px-6 text-sm font-semibold text-white hover:bg-[var(--accent-hover)] disabled:opacity-50"
              >
                {finishing ? "Menghitung skor..." : "Ya, Selesaikan"}
              </button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
