import { useEffect, useState } from "react";
import {
  ArrowRight,
  Bookmark,
  CheckCircle2,
  Clock,
  FileCheck2,
  Play,
  Sparkles,
  Trash2,
} from "lucide-react";
import {
  ApiClientError,
  AttemptSummary,
  BookmarkItem,
  SkdPackageSummary,
  UserProfile,
  api,
  formatWibDateTime,
} from "../lib/api";
import { PORTAL_SEALS } from "../lib/agencies";
import { StatusBadge } from "../components/StatusBadge";

interface StudyPageProps {
  user: UserProfile;
  initialTab?: "skd" | "skb" | "riwayat" | "bookmark";
  roleHint?: string | null;
  onOpenExam: (attemptId: string) => void;
  onOpenResult: (attemptId: string) => void;
}

export function StudyPage({
  user,
  initialTab = "skd",
  roleHint = null,
  onOpenExam,
  onOpenResult,
}: StudyPageProps) {
  const [packages, setPackages] = useState<SkdPackageSummary[]>([]);
  const [attempts, setAttempts] = useState<AttemptSummary[]>([]);
  const [bookmarks, setBookmarks] = useState<BookmarkItem[]>([]);
  const [loading, setLoading] = useState(true);
  const [startingKey, setStartingKey] = useState<string | null>(null);
  const [error, setError] = useState<string | null>(null);
  const [activeTab, setActiveTab] = useState<"skd" | "skb" | "riwayat" | "bookmark">(initialTab);
  const [topicSection, setTopicSection] = useState<"TWK" | "TIU" | "TKP">("TIU");

  useEffect(() => {
    setActiveTab(initialTab);
  }, [initialTab, roleHint]);

  async function loadAll() {
    setLoading(true);
    setError(null);
    try {
      const [pkgs, atts, bms] = await Promise.all([
        api.skdPackages(),
        api.skdAttempts(),
        api.skdBookmarks(),
      ]);
      setPackages(pkgs);
      setAttempts(atts);
      setBookmarks(bms);
    } catch (e) {
      setError(e instanceof Error ? e.message : "Gagal memuat data belajar SKD.");
    } finally {
      setLoading(false);
    }
  }

  useEffect(() => {
    void loadAll();
  }, []);

  const activeAttempt = attempts.find((a) => a.status === "active") ?? null;
  const primaryPkg = packages.find((p) => p.exam_kind === "skd_cat") ?? packages[0] ?? null;
  const skbPkg = packages.find((p) => p.exam_kind === "skb_cat") ?? null;

  async function handleStart(
    mode: "simulasi" | "diagnosis" | "latihan" | "skb",
    section?: string,
    topic?: string,
    packageIdOverride?: string,
  ) {
    const pkgId = packageIdOverride ?? (mode === "skb" ? skbPkg?.package_id : primaryPkg?.package_id);
    if (!pkgId) return;
    const key = `${mode}:${section ?? ""}:${topic ?? ""}`;
    setStartingKey(key);
    setError(null);
    try {
      const st = await api.skdStartAttempt({
        package_id: pkgId,
        mode,
        section: section ?? null,
        topic: topic ?? null,
      });
      onOpenExam(st.id);
    } catch (e) {
      if (e instanceof ApiClientError && e.code === "ATTEMPT_ACTIVE") {
        await loadAll();
        setError(e.message);
      } else {
        setError(e instanceof Error ? e.message : "Gagal memulai sesi ujian.");
      }
    } finally {
      setStartingKey(null);
    }
  }

  async function handleRemoveBookmark(qid: string) {
    try {
      await api.skdDeleteBookmark(qid);
      setBookmarks((prev) => prev.filter((b) => b.question_id !== qid));
    } catch (e) {
      setError(e instanceof Error ? e.message : "Gagal menghapus bookmark.");
    }
  }

  const durMinutes = primaryPkg
    ? user.accessibility_extra_time
      ? primaryPkg.accessibility_duration_minutes
      : primaryPkg.duration_minutes
    : 100;

  return (
    <div className="space-y-8">
      {/* Header */}
      <section className="flex flex-col justify-between gap-4 md:flex-row md:items-end">
        <div>
          <h1 className="text-3xl font-bold tracking-tight text-[var(--text-primary)] sm:text-4xl">
            Belajar &amp; Simulasi SKD CAT
          </h1>
          <p className="mt-2 max-w-2xl text-sm text-[var(--text-secondary)]">
            Mengikuti standar terbaru{" "}
            <strong className="font-semibold text-[var(--text-primary)]">
              KepmenPANRB 674/2026
            </strong>{" "}
            (110 soal, {durMinutes} menit, NAB Umum 65/80/166) termasuk{" "}
            <em>Penalaran Induktif</em>, <em>Penalaran Matriks</em>, dan{" "}
            <em>Adaptasi TIK</em>.
          </p>
        </div>

        <div className="inline-flex flex-wrap rounded-full border border-[var(--border-hairline)] bg-white/80 p-1 backdrop-blur">
          {(
            [
              ["skd", "SKD 2026"],
              ["skb", "SKB Teknis"],
              ["riwayat", `Riwayat (${attempts.length})`],
              ["bookmark", `Bookmark (${bookmarks.length})`],
            ] as const
          ).map(([id, label]) => (
            <button
              key={id}
              type="button"
              onClick={() => setActiveTab(id)}
              className={`min-h-[38px] rounded-full px-4 text-xs font-semibold transition-colors ${
                activeTab === id
                  ? "bg-[var(--text-primary)] text-white"
                  : "text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
              }`}
            >
              {label}
            </button>
          ))}
        </div>
      </section>

      {error && (
        <div
          role="alert"
          className="rounded-2xl border border-[var(--accent-primary)]/30 bg-[var(--accent-soft)] px-4 py-3 text-sm text-[var(--accent-primary)]"
        >
          {error}
        </div>
      )}

      {/* Active Attempt Resume Banner */}
      {activeAttempt && (
        <div className="liquid-glass-strong flex flex-col items-start justify-between gap-4 rounded-2xl p-5 sm:flex-row sm:items-center">
          <div>
            <div className="flex items-center gap-2">
              <span className="h-2 w-2 rounded-full bg-[var(--accent-primary)]" />
              <p className="text-sm font-bold text-[var(--text-primary)]">
                Sesi Ujian Sedang Berlangsung ({activeAttempt.mode.toUpperCase()})
              </p>
            </div>
            <p className="mt-1 text-xs text-[var(--text-secondary)]">
              Terjawab{" "}
              <span className="font-mono font-semibold text-[var(--text-primary)]">
                {activeAttempt.answered_count}/{activeAttempt.question_count}
              </span>{" "}
              soal · Tenggat server:{" "}
              <span className="font-mono">{formatWibDateTime(activeAttempt.deadline_at)}</span>
            </p>
          </div>
          <button
            type="button"
            onClick={() => onOpenExam(activeAttempt.id)}
            className="inline-flex min-h-[44px] items-center gap-2 rounded-full bg-[var(--accent-primary)] px-5 text-sm font-semibold text-white transition hover:bg-[var(--accent-hover)]"
          >
            <Play className="h-4 w-4" aria-hidden="true" />
            <span>Lanjutkan Ujian</span>
          </button>
        </div>
      )}

      {loading ? (
        <div className="paper-surface rounded-2xl p-8 text-sm text-[var(--text-muted)]">
          Memuat paket soal SKD TA 2026...
        </div>
      ) : activeTab === "skd" ? (
        !primaryPkg ? (
          <div className="paper-surface rounded-2xl p-8 text-sm text-[var(--text-secondary)]">
            Bank soal SKD belum diimpor. Jalankan{" "}
            <code className="font-mono">cargo run -- task import_questions</code> pada backend.
          </div>
        ) : (
          <div className="space-y-6">
            {/* Primary Modes: Full Simulation + 15-item Diagnostic */}
            <div className="grid gap-5 lg:grid-cols-12">
              <article className="paper-surface flex flex-col justify-between rounded-2xl p-6 lg:col-span-7">
                <div>
                  <div className="flex items-center justify-between gap-3">
                    <span className="font-mono text-xs font-semibold text-[var(--accent-primary)]">
                      {primaryPkg.ruleset_code}
                    </span>
                    <img
                      src={PORTAL_SEALS.kemenpanrb.logo}
                      alt="KemenPANRB"
                      className="h-6 w-auto object-contain"
                    />
                  </div>
                  <h2 className="mt-3 text-2xl font-bold tracking-tight text-[var(--text-primary)]">
                    {primaryPkg.title}
                  </h2>
                  <p className="mt-2 text-sm text-[var(--text-secondary)]">
                    Simulasi penuh berbatas waktu server dengan timer terkalibrasi, navigasi 110
                    nomor, tanda ragu-ragu, antrean offline, serta evaluasi NAB otomatis sesuai
                    kategori{" "}
                    <strong className="font-semibold text-[var(--text-primary)]">
                      {user.need_category}
                    </strong>
                    .
                  </p>

                  <div className="mt-5 grid grid-cols-3 divide-x divide-[var(--border-hairline)] rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-subtle)] py-3 text-center">
                    <div>
                      <p className="font-mono text-lg font-bold text-[var(--text-primary)]">
                        {primaryPkg.section_counts.TWK ?? 30}
                      </p>
                      <p className="text-[11px] font-medium text-[var(--text-muted)]">
                        TWK · NAB 65
                      </p>
                    </div>
                    <div>
                      <p className="font-mono text-lg font-bold text-[var(--text-primary)]">
                        {primaryPkg.section_counts.TIU ?? 35}
                      </p>
                      <p className="text-[11px] font-medium text-[var(--text-muted)]">
                        TIU · NAB 80
                      </p>
                    </div>
                    <div>
                      <p className="font-mono text-lg font-bold text-[var(--text-primary)]">
                        {primaryPkg.section_counts.TKP ?? 45}
                      </p>
                      <p className="text-[11px] font-medium text-[var(--text-muted)]">
                        TKP · NAB 166
                      </p>
                    </div>
                  </div>
                </div>

                <div className="mt-6 flex flex-wrap items-center justify-between gap-3 border-t border-[var(--border-hairline)] pt-5">
                  <span className="inline-flex items-center gap-1.5 font-mono text-xs text-[var(--text-secondary)]">
                    <Clock className="h-4 w-4" aria-hidden="true" />
                    {durMinutes} menit · {primaryPkg.question_count} soal
                  </span>
                  <button
                    type="button"
                    disabled={!!startingKey || !!activeAttempt}
                    onClick={() => void handleStart("simulasi")}
                    className="inline-flex min-h-[44px] items-center gap-2 rounded-full bg-[var(--accent-primary)] px-6 text-sm font-semibold text-white transition hover:bg-[var(--accent-hover)] disabled:cursor-not-allowed disabled:opacity-50"
                  >
                    <span>
                      {startingKey === "simulasi::"
                        ? "Menyiapkan sesi..."
                        : "Mulai Simulasi 110 Soal"}
                    </span>
                    <ArrowRight className="h-4 w-4" aria-hidden="true" />
                  </button>
                </div>
              </article>

              <article className="liquid-glass flex flex-col justify-between rounded-2xl p-6 lg:col-span-5">
                <div>
                  <div className="inline-flex items-center gap-1.5 font-mono text-xs font-semibold text-[var(--text-secondary)]">
                    <Sparkles className="h-3.5 w-3.5 text-[var(--accent-primary)]" />
                    <span>Pemetaan Awal · 15 Menit</span>
                  </div>
                  <h2 className="mt-3 text-xl font-bold tracking-tight text-[var(--text-primary)]">
                    Diagnosis Cepat SKD 2026
                  </h2>
                  <p className="mt-2 text-sm text-[var(--text-secondary)]">
                    Uji cepat {primaryPkg.diagnostic_count} soal terkurasi (4 TWK, 5 TIU, 6 TKP)
                    untuk memetakan topik terlemah sebelum mengerjakan simulasi penuh.
                  </p>
                </div>

                <div className="mt-6 border-t border-[var(--border-hairline)] pt-5">
                  <button
                    type="button"
                    disabled={!!startingKey || !!activeAttempt}
                    onClick={() => void handleStart("diagnosis")}
                    className="inline-flex min-h-[44px] w-full items-center justify-center gap-2 rounded-full bg-[var(--text-primary)] px-5 text-sm font-semibold text-white transition hover:bg-[#1f242c] disabled:cursor-not-allowed disabled:opacity-50"
                  >
                    <span>
                      {startingKey === "diagnosis::"
                        ? "Menyiapkan diagnosis..."
                        : `Mulai Diagnosis (${primaryPkg.diagnostic_count} Soal)`}
                    </span>
                    <ArrowRight className="h-4 w-4" aria-hidden="true" />
                  </button>
                </div>
              </article>
            </div>

            {/* Topic Drills */}
            <section className="paper-surface rounded-2xl p-6">
              <div className="flex flex-col justify-between gap-4 border-b border-[var(--border-hairline)] pb-4 sm:flex-row sm:items-center">
                <div>
                  <h2 className="text-lg font-bold tracking-tight text-[var(--text-primary)]">
                    Latihan Terarah per Bagian &amp; Topik
                  </h2>
                  <p className="text-xs text-[var(--text-secondary)]">
                    Latih topik spesifik (termasuk materi baru KepmenPANRB 674/2026) — durasi 1
                    menit per soal.
                  </p>
                </div>
                <div className="flex items-center gap-2">
                  {(["TWK", "TIU", "TKP"] as const).map((sec) => (
                    <button
                      key={sec}
                      type="button"
                      onClick={() => setTopicSection(sec)}
                      className={`min-h-[38px] rounded-xl px-4 text-xs font-semibold transition ${
                        topicSection === sec
                          ? "bg-[var(--text-primary)] text-white"
                          : "border border-[var(--border-hairline)] bg-[var(--bg-subtle)] text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
                      }`}
                    >
                      {sec}
                    </button>
                  ))}
                  <button
                    type="button"
                    disabled={!!startingKey || !!activeAttempt}
                    onClick={() => void handleStart("latihan", topicSection)}
                    className="min-h-[38px] rounded-xl border border-[var(--border-strong)] bg-white px-3.5 text-xs font-semibold text-[var(--text-primary)] hover:border-[var(--text-primary)] disabled:opacity-50"
                  >
                    Semua {topicSection}
                  </button>
                </div>
              </div>

              <div className="mt-4 divide-y divide-[var(--border-hairline)]">
                {primaryPkg.topics
                  .filter((t) => t.section === topicSection)
                  .map((t) => {
                    const isNew2026 =
                      t.topic.includes("Induktif") ||
                      t.topic.includes("Matriks") ||
                      t.topic.includes("Adaptasi");
                    const key = `latihan:${t.section}:${t.topic}`;
                    return (
                      <div
                        key={`${t.section}-${t.topic}`}
                        className="flex flex-wrap items-center justify-between gap-3 py-3.5"
                      >
                        <div className="flex items-center gap-3">
                          <span className="font-mono text-xs font-semibold text-[var(--text-muted)]">
                            {t.section}
                          </span>
                          <span className="text-sm font-semibold text-[var(--text-primary)]">
                            {t.topic}
                          </span>
                          {isNew2026 && (
                            <span className="rounded-md bg-[var(--accent-soft)] px-2 py-0.5 font-mono text-[11px] font-semibold text-[var(--accent-primary)]">
                              Baru 674/2026
                            </span>
                          )}
                        </div>
                        <div className="flex items-center gap-4">
                          <span className="font-mono text-xs text-[var(--text-muted)]">
                            {t.count} soal · {t.count} mnt
                          </span>
                          <button
                            type="button"
                            disabled={!!startingKey || !!activeAttempt}
                            onClick={() => void handleStart("latihan", t.section, t.topic)}
                            className="inline-flex min-h-[38px] items-center gap-1.5 rounded-full border border-[var(--border-strong)] bg-white px-4 text-xs font-semibold text-[var(--text-primary)] transition hover:border-[var(--text-primary)] disabled:opacity-50"
                          >
                            <span>{startingKey === key ? "Memuat..." : "Latih"}</span>
                            <ArrowRight className="h-3.5 w-3.5" aria-hidden="true" />
                          </button>
                        </div>
                      </div>
                    );
                  })}
              </div>
            </section>
          </div>
        )
      ) : activeTab === "skb" ? (
        !skbPkg ? (
          <div className="paper-surface rounded-2xl p-8 text-sm text-[var(--text-secondary)]">
            Modul SKB belum diimpor. Jalankan{" "}
            <code className="font-mono">cargo run -- task import_questions</code> pada backend.
          </div>
        ) : (
          <div className="space-y-6">
            {roleHint && (
              <div className="liquid-glass rounded-2xl px-5 py-3.5 text-xs text-[var(--text-secondary)]">
                Dibuka dari formasi:{" "}
                <strong className="font-semibold text-[var(--text-primary)]">{roleHint}</strong> —
                materi di bawah selaras dengan kompetensi teknis bidang Informatika &amp; Pranata
                Komputer.
              </div>
            )}

            <article className="paper-surface rounded-2xl p-6">
              <div className="flex flex-wrap items-center justify-between gap-3">
                <div className="flex flex-wrap items-center gap-2.5">
                  <StatusBadge status={skbPkg.content_label || "Latihan pendukung"} />
                  <span className="font-mono text-xs text-[var(--text-muted)]">
                    {skbPkg.ruleset_code}
                  </span>
                </div>
                <span className="font-mono text-xs text-[var(--text-muted)]">
                  {skbPkg.question_count} soal · {skbPkg.question_count} menit
                </span>
              </div>

              <h2 className="mt-3 text-2xl font-bold tracking-tight text-[var(--text-primary)]">
                {skbPkg.title}
              </h2>
              <p className="mt-2 max-w-3xl text-sm text-[var(--text-secondary)]">
                Kisi-kisi resmi SKB TA 2026 belum diterbitkan per 7 Des 2026; seluruh soal pada
                modul ini diberi label <strong className="text-[var(--text-primary)]">Latihan pendukung</strong>{" "}
                berbasis kompetensi inti Informatika (Basis Data, Algoritma, Jaringan &amp; Keamanan
                Siber, RPL, dan SPBE/UU PDP).
              </p>

              {skbPkg.linked_roles.length > 0 && (
                <div className="mt-4 flex flex-wrap gap-1.5">
                  {skbPkg.linked_roles.map((r) => (
                    <span
                      key={r}
                      className="rounded-lg bg-[var(--bg-subtle)] px-2.5 py-1 text-xs font-medium text-[var(--text-secondary)]"
                    >
                      {r}
                    </span>
                  ))}
                </div>
              )}

              <div className="mt-6 flex flex-wrap items-center justify-between gap-3 border-t border-[var(--border-hairline)] pt-5">
                <span className="text-xs text-[var(--text-muted)]">
                  Jadwal SKB CAT BKN: <span className="font-mono font-semibold text-[var(--text-primary)]">30 Mar – 6 Apr 2027</span> (H-113)
                </span>
                <button
                  type="button"
                  disabled={!!startingKey || !!activeAttempt}
                  onClick={() => void handleStart("skb", "SKB", undefined, skbPkg.package_id)}
                  className="inline-flex min-h-[44px] items-center gap-2 rounded-full bg-[var(--accent-primary)] px-6 text-sm font-semibold text-white transition hover:bg-[var(--accent-hover)] disabled:opacity-50"
                >
                  <span>
                    {startingKey === "skb:SKB:"
                      ? "Menyiapkan sesi SKB..."
                      : `Mulai Latihan SKB (${skbPkg.question_count} Soal)`}
                  </span>
                  <ArrowRight className="h-4 w-4" aria-hidden="true" />
                </button>
              </div>
            </article>

            <section className="paper-surface rounded-2xl p-6">
              <h3 className="text-lg font-bold tracking-tight text-[var(--text-primary)]">
                Latihan SKB per Domain Teknis
              </h3>
              <div className="mt-4 divide-y divide-[var(--border-hairline)]">
                {skbPkg.topics.map((t) => {
                  const key = `skb:SKB:${t.topic}`;
                  return (
                    <div
                      key={t.topic}
                      className="flex flex-wrap items-center justify-between gap-3 py-3.5"
                    >
                      <div>
                        <span className="text-sm font-semibold text-[var(--text-primary)]">
                          {t.topic}
                        </span>
                      </div>
                      <div className="flex items-center gap-4">
                        <span className="font-mono text-xs text-[var(--text-muted)]">
                          {t.count} soal · {t.count} mnt
                        </span>
                        <button
                          type="button"
                          disabled={!!startingKey || !!activeAttempt}
                          onClick={() => void handleStart("skb", "SKB", t.topic, skbPkg.package_id)}
                          className="inline-flex min-h-[38px] items-center gap-1.5 rounded-full border border-[var(--border-strong)] bg-white px-4 text-xs font-semibold text-[var(--text-primary)] hover:border-[var(--text-primary)] disabled:opacity-50"
                        >
                          <span>{startingKey === key ? "Memuat..." : "Latih Domain"}</span>
                          <ArrowRight className="h-3.5 w-3.5" aria-hidden="true" />
                        </button>
                      </div>
                    </div>
                  );
                })}
              </div>
            </section>
          </div>
        )
      ) : activeTab === "riwayat" ? (
        <section className="paper-surface overflow-hidden rounded-2xl">
          {attempts.length === 0 ? (
            <div className="p-8 text-center text-sm text-[var(--text-muted)]">
              Belum ada riwayat sesi ujian. Mulai dari Diagnosis 15 soal atau Simulasi penuh 110
              soal.
            </div>
          ) : (
            <div className="divide-y divide-[var(--border-hairline)]">
              {attempts.map((a) => (
                <div
                  key={a.id}
                  className="flex flex-wrap items-center justify-between gap-4 px-5 py-4"
                >
                  <div>
                    <div className="flex flex-wrap items-center gap-2">
                      <span className="text-sm font-bold text-[var(--text-primary)]">
                        {a.mode === "simulasi"
                          ? "Simulasi SKD 110 Soal"
                          : a.mode === "diagnosis"
                            ? "Diagnosis Cepat 15 Soal"
                            : `Latihan ${a.section ?? ""}${a.topic ? ` · ${a.topic}` : ""}`}
                      </span>
                      {a.status === "active" ? (
                        <StatusBadge status="berjalan" />
                      ) : a.passed_all === true ? (
                        <StatusBadge status="Lulus" />
                      ) : a.passed_all === false ? (
                        <StatusBadge status="Belum lulus NAB" />
                      ) : (
                        <StatusBadge status="terverifikasi" />
                      )}
                    </div>
                    <p className="mt-1 font-mono text-xs text-[var(--text-muted)]">
                      Mulai: {formatWibDateTime(a.started_at)} · Terjawab {a.answered_count}/
                      {a.question_count}
                    </p>
                  </div>

                  <div className="flex items-center gap-4">
                    {a.total_score !== null && a.max_total !== null && (
                      <div className="text-right">
                        <p className="font-mono text-lg font-bold text-[var(--text-primary)]">
                          {a.total_score}
                          <span className="text-xs font-normal text-[var(--text-muted)]">
                            /{a.max_total}
                          </span>
                        </p>
                      </div>
                    )}
                    {a.status === "active" ? (
                      <button
                        type="button"
                        onClick={() => onOpenExam(a.id)}
                        className="inline-flex min-h-[40px] items-center gap-1.5 rounded-full bg-[var(--accent-primary)] px-4 text-xs font-semibold text-white"
                      >
                        <Play className="h-3.5 w-3.5" aria-hidden="true" />
                        Lanjutkan
                      </button>
                    ) : (
                      <button
                        type="button"
                        onClick={() => onOpenResult(a.id)}
                        className="inline-flex min-h-[40px] items-center gap-1.5 rounded-full border border-[var(--border-strong)] bg-white px-4 text-xs font-semibold text-[var(--text-primary)] hover:border-[var(--text-primary)]"
                      >
                        <FileCheck2 className="h-3.5 w-3.5" aria-hidden="true" />
                        Hasil &amp; Pembahasan
                      </button>
                    )}
                  </div>
                </div>
              ))}
            </div>
          )}
        </section>
      ) : (
        <section className="paper-surface overflow-hidden rounded-2xl">
          {bookmarks.length === 0 ? (
            <div className="p-8 text-center text-sm text-[var(--text-muted)]">
              Belum ada soal yang ditandai. Tandai soal sulit dari halaman Hasil &amp; Pembahasan
              untuk diulang kapan saja.
            </div>
          ) : (
            <div className="divide-y divide-[var(--border-hairline)]">
              {bookmarks.map((b) => (
                <div
                  key={b.question_id}
                  className="flex items-start justify-between gap-4 px-5 py-4"
                >
                  <div className="min-w-0">
                    <div className="flex items-center gap-2">
                      <Bookmark
                        className="h-3.5 w-3.5 shrink-0 text-[var(--accent-primary)]"
                        aria-hidden="true"
                      />
                      <span className="font-mono text-xs font-semibold text-[var(--text-primary)]">
                        {b.question_id}
                      </span>
                      <span className="text-xs text-[var(--text-muted)]">
                        {b.section} · {b.topic}
                      </span>
                    </div>
                    <p className="mt-1.5 line-clamp-2 text-sm text-[var(--text-secondary)]">
                      {b.stem}
                    </p>
                    {b.note && (
                      <p className="mt-1 text-xs font-medium text-[var(--text-primary)]">
                        Catatan: {b.note}
                      </p>
                    )}
                  </div>
                  <button
                    type="button"
                    onClick={() => void handleRemoveBookmark(b.question_id)}
                    aria-label={`Hapus bookmark ${b.question_id}`}
                    className="inline-flex h-10 w-10 shrink-0 items-center justify-center rounded-xl text-[var(--text-muted)] hover:bg-[var(--bg-subtle)] hover:text-[var(--accent-primary)]"
                  >
                    <Trash2 className="h-4 w-4" aria-hidden="true" />
                  </button>
                </div>
              ))}
            </div>
          )}
        </section>
      )}

      {/* Calm Reminder */}
      <div className="flex items-center gap-2 text-xs text-[var(--text-muted)]">
        <CheckCircle2 className="h-4 w-4 shrink-0 text-[var(--status-ok)]" aria-hidden="true" />
        <span>
          Saat sesi CAT berlangsung, latar animasi dinonaktifkan otomatis agar fokus membaca soal
          tetap tenang dan kunci jawaban tidak dikirim ke peramban sebelum sesi selesai.
        </span>
      </div>
    </div>
  );
}
