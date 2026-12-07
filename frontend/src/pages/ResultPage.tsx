import { useEffect, useMemo, useState } from "react";
import { ArrowLeft, Bookmark, CheckCircle2, XCircle } from "lucide-react";
import { AttemptResult, api, formatWibDateTime } from "../lib/api";
import { StatusBadge } from "../components/StatusBadge";

interface ResultPageProps {
  attemptId: string;
  onBackToStudy: () => void;
}

export function ResultPage({ attemptId, onBackToStudy }: ResultPageProps) {
  const [result, setResult] = useState<AttemptResult | null>(null);
  const [bookmarkedIds, setBookmarkedIds] = useState<Set<string>>(new Set());
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [onlyMistakes, setOnlyMistakes] = useState(false);
  const [sectionFilter, setSectionFilter] = useState<string>("ALL");

  useEffect(() => {
    async function load() {
      setLoading(true);
      setError(null);
      try {
        const [res, bms] = await Promise.all([
          api.skdGetResult(attemptId),
          api.skdBookmarks(),
        ]);
        setResult(res);
        setBookmarkedIds(new Set(bms.map((b) => b.question_id)));
      } catch (e) {
        setError(e instanceof Error ? e.message : "Gagal memuat hasil ujian.");
      } finally {
        setLoading(false);
      }
    }
    void load();
  }, [attemptId]);

  async function toggleBookmark(qid: string) {
    const exists = bookmarkedIds.has(qid);
    try {
      if (exists) {
        await api.skdDeleteBookmark(qid);
        setBookmarkedIds((prev) => {
          const next = new Set(prev);
          next.delete(qid);
          return next;
        });
      } else {
        await api.skdUpsertBookmark(qid, "");
        setBookmarkedIds((prev) => new Set(prev).add(qid));
      }
    } catch {
      // ignore transient error
    }
  }

  const filteredReview = useMemo(() => {
    if (!result) return [];
    return result.review.filter((item) => {
      if (sectionFilter !== "ALL" && item.section !== sectionFilter) return false;
      if (onlyMistakes && item.earned >= item.max) return false;
      return true;
    });
  }, [onlyMistakes, result, sectionFilter]);

  if (loading) {
    return (
      <div className="paper-surface rounded-2xl p-8 text-sm text-[var(--text-muted)]">
        Memuat hasil &amp; pembahasan...
      </div>
    );
  }

  if (error || !result) {
    return (
      <div className="paper-surface rounded-2xl p-6">
        <p className="text-sm font-semibold text-[var(--accent-primary)]">
          {error ?? "Hasil tidak ditemukan."}
        </p>
        <button
          type="button"
          onClick={onBackToStudy}
          className="mt-4 min-h-[44px] rounded-full bg-[var(--text-primary)] px-5 text-sm font-semibold text-white"
        >
          Kembali ke Belajar
        </button>
      </div>
    );
  }

  const minutesUsed = Math.max(1, Math.round(result.duration_used_seconds / 60));

  return (
    <div className="space-y-8">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <button
          type="button"
          onClick={onBackToStudy}
          className="inline-flex min-h-[40px] items-center gap-1.5 rounded-full border border-[var(--border-strong)] bg-white/80 px-4 text-xs font-semibold text-[var(--text-primary)] backdrop-blur hover:bg-white"
        >
          <ArrowLeft className="h-4 w-4" aria-hidden="true" />
          <span>Kembali ke Belajar</span>
        </button>
        <span className="font-mono text-xs text-[var(--text-muted)]">
          {result.ruleset_code} · Selesai {formatWibDateTime(result.finished_at)}
        </span>
      </div>

      {/* Scorecard Hero */}
      <section className="liquid-glass-strong rounded-2xl p-6 sm:p-8">
        <div className="flex flex-col justify-between gap-6 md:flex-row md:items-end">
          <div>
            <div className="flex flex-wrap items-center gap-2">
              {result.thresholds_applicable ? (
                result.passed_all ? (
                  <StatusBadge status="Lulus" />
                ) : (
                  <StatusBadge status="Belum lulus NAB" />
                )
              ) : (
                <StatusBadge status="Mode Latihan / Diagnosis" />
              )}
              <span className="font-mono text-xs text-[var(--text-muted)]">
                Kategori: {result.need_category} · Durasi {minutesUsed} mnt
              </span>
            </div>
            <h1 className="mt-3 text-3xl font-bold tracking-tight text-[var(--text-primary)]">
              Skor Total{" "}
              <span className="font-mono text-[var(--accent-primary)]">{result.total_score}</span>
              <span className="font-mono text-lg font-medium text-[var(--text-muted)]">
                {" "}
                / {result.max_total}
              </span>
            </h1>
          </div>
        </div>

        {/* Section Breakdown */}
        <div className="mt-6 grid gap-3 sm:grid-cols-3">
          {result.sections.map((sec) => (
            <div key={sec.section} className="paper-surface rounded-xl p-4">
              <div className="flex items-center justify-between">
                <span className="font-mono text-xs font-bold text-[var(--text-primary)]">
                  {sec.section}
                </span>
                {sec.passed !== null && (
                  <span
                    className={`inline-flex items-center gap-1 text-xs font-semibold ${
                      sec.passed ? "text-[var(--status-ok)]" : "text-[var(--accent-primary)]"
                    }`}
                  >
                    {sec.passed ? (
                      <CheckCircle2 className="h-3.5 w-3.5" aria-hidden="true" />
                    ) : (
                      <XCircle className="h-3.5 w-3.5" aria-hidden="true" />
                    )}
                    {sec.passed ? "Lulus NAB" : `NAB ${sec.threshold}`}
                  </span>
                )}
              </div>
              <p className="mt-2 font-mono text-2xl font-bold text-[var(--text-primary)]">
                {sec.score}
                <span className="text-xs font-normal text-[var(--text-muted)]">/{sec.max}</span>
              </p>
              <p className="mt-1 text-xs text-[var(--text-muted)]">
                Skor maks {sec.correct}/{sec.total} · Terjawab {sec.answered}/{sec.total}
              </p>
            </div>
          ))}
        </div>
      </section>

      {/* Topic Breakdown */}
      <section className="paper-surface rounded-2xl p-6">
        <h2 className="text-lg font-bold tracking-tight text-[var(--text-primary)]">
          Peta Penguasaan per Topik
        </h2>
        <div className="mt-4 grid gap-3 sm:grid-cols-2 lg:grid-cols-3">
          {result.topics.map((t) => {
            const pct = t.max > 0 ? Math.round((t.earned / t.max) * 100) : 0;
            return (
              <div
                key={`${t.section}-${t.topic}`}
                className="rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-subtle)] p-3.5"
              >
                <div className="flex items-baseline justify-between gap-2">
                  <span className="text-xs font-semibold text-[var(--text-primary)]">
                    {t.section} · {t.topic}
                  </span>
                  <span className="font-mono text-xs font-bold text-[var(--text-primary)]">
                    {t.earned}/{t.max}
                  </span>
                </div>
                <div className="mt-2 h-1.5 w-full overflow-hidden rounded-full bg-black/10">
                  <div
                    className={`h-full rounded-full ${
                      pct >= 70 ? "bg-[var(--status-ok)]" : "bg-[var(--accent-primary)]"
                    }`}
                    style={{ width: `${pct}%` }}
                  />
                </div>
              </div>
            );
          })}
        </div>
      </section>

      {/* Review & Mistake Filter */}
      <section className="space-y-4">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h2 className="text-xl font-bold tracking-tight text-[var(--text-primary)]">
            Pembahasan Soal ({filteredReview.length})
          </h2>
          <div className="flex flex-wrap items-center gap-2">
            {["ALL", ...result.sections.map((s) => s.section)].map((sec) => (
              <button
                key={sec}
                type="button"
                onClick={() => setSectionFilter(sec)}
                className={`min-h-[36px] rounded-full px-3.5 text-xs font-semibold ${
                  sectionFilter === sec
                    ? "bg-[var(--text-primary)] text-white"
                    : "border border-[var(--border-hairline)] bg-white text-[var(--text-secondary)]"
                }`}
              >
                {sec === "ALL" ? "Semua" : sec}
              </button>
            ))}
            <button
              type="button"
              onClick={() => setOnlyMistakes((v) => !v)}
              aria-pressed={onlyMistakes}
              className={`min-h-[36px] rounded-full border px-4 text-xs font-semibold ${
                onlyMistakes
                  ? "border-[var(--accent-primary)] bg-[var(--accent-primary)] text-white"
                  : "border-[var(--border-strong)] bg-white text-[var(--text-primary)]"
              }`}
            >
              Ulang Kesalahan (Skor &lt; 5)
            </button>
          </div>
        </div>

        <div className="space-y-4">
          {filteredReview.map((item) => {
            const isMax = item.earned >= item.max;
            const isBookmarked = bookmarkedIds.has(item.question_id);
            return (
              <article key={item.position} className="paper-surface rounded-2xl p-5 sm:p-6">
                <div className="flex flex-wrap items-center justify-between gap-2 border-b border-[var(--border-hairline)] pb-3">
                  <div className="flex flex-wrap items-center gap-2">
                    <span className="font-mono text-xs font-bold text-[var(--text-primary)]">
                      #{item.position} · {item.question_id}
                    </span>
                    <span className="text-xs text-[var(--text-muted)]">
                      {item.section} · {item.topic}
                    </span>
                    <span
                      className={`rounded-md px-2 py-0.5 font-mono text-xs font-bold ${
                        isMax
                          ? "bg-[var(--status-ok-bg)] text-[var(--status-ok)]"
                          : "bg-[var(--accent-soft)] text-[var(--accent-primary)]"
                      }`}
                    >
                      +{item.earned}/{item.max}
                    </span>
                  </div>

                  <button
                    type="button"
                    onClick={() => void toggleBookmark(item.question_id)}
                    aria-pressed={isBookmarked}
                    className={`inline-flex min-h-[36px] items-center gap-1.5 rounded-full border px-3 text-xs font-semibold ${
                      isBookmarked
                        ? "border-[var(--accent-primary)] bg-[var(--accent-soft)] text-[var(--accent-primary)]"
                        : "border-[var(--border-hairline)] bg-[var(--bg-subtle)] text-[var(--text-secondary)]"
                    }`}
                  >
                    <Bookmark
                      className="h-3.5 w-3.5"
                      fill={isBookmarked ? "currentColor" : "none"}
                      aria-hidden="true"
                    />
                    <span>{isBookmarked ? "Ditandai" : "Bookmark"}</span>
                  </button>
                </div>

                <p className="mt-4 whitespace-pre-line text-sm leading-relaxed text-[var(--text-primary)]">
                  {item.stem}
                </p>

                {item.figure_svg && (
                  <div
                    className="mt-4 overflow-x-auto rounded-xl border border-[var(--border-hairline)] bg-[#fbfcfd] p-3"
                    dangerouslySetInnerHTML={{ __html: item.figure_svg }}
                  />
                )}

                <div className="mt-4 space-y-1.5">
                  {item.options.map((opt) => {
                    const isPicked = item.selected_key === opt.key;
                    const isBest = opt.key === item.correct_key;
                    return (
                      <div
                        key={opt.key}
                        className={`flex items-start justify-between gap-3 rounded-xl border px-3.5 py-2.5 text-sm ${
                          isBest
                            ? "border-[var(--status-ok)]/40 bg-[var(--status-ok-bg)]"
                            : isPicked
                              ? "border-[var(--accent-primary)]/40 bg-[var(--accent-soft)]"
                              : "border-[var(--border-hairline)] bg-white"
                        }`}
                      >
                        <div className="flex gap-2.5">
                          <span className="font-mono font-bold">{opt.key}.</span>
                          <span>{opt.text}</span>
                        </div>
                        <span className="shrink-0 font-mono text-xs font-semibold text-[var(--text-secondary)]">
                          {isPicked ? "Pilihanmu · " : ""}
                          {opt.weight} pt
                        </span>
                      </div>
                    );
                  })}
                </div>

                <div className="mt-4 rounded-xl bg-[var(--bg-subtle)] p-4 text-sm text-[var(--text-secondary)]">
                  <p className="text-xs font-bold text-[var(--text-primary)]">Pembahasan</p>
                  <p className="mt-1 leading-relaxed">{item.explanation}</p>
                </div>
              </article>
            );
          })}
        </div>
      </section>
    </div>
  );
}
