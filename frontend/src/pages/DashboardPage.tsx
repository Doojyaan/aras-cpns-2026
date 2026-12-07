import { useEffect, useRef, useState } from "react";
import gsap from "gsap";
import { ArrowRight, ArrowUpRight, BookOpenCheck, CheckCircle2 } from "lucide-react";
import { AttemptSummary, DashboardData, PlanningOverview, UserProfile, api } from "../lib/api";
import { AGENCY_ASSETS, PORTAL_SEALS, getAgencyLogo } from "../lib/agencies";
import { StatusBadge } from "../components/StatusBadge";

interface DashboardPageProps {
  user: UserProfile;
  onNavigate: (tab: "formations" | "study" | "schedules" | "settings") => void;
  onOpenExam: (attemptId: string) => void;
}

export function DashboardPage({ user, onNavigate, onOpenExam }: DashboardPageProps) {
  const [data, setData] = useState<DashboardData | null>(null);
  const [attempts, setAttempts] = useState<AttemptSummary[]>([]);
  const [planning, setPlanning] = useState<PlanningOverview | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const rootRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    async function load() {
      setLoading(true);
      setError(null);
      try {
        const [dash, atts, plan] = await Promise.all([
          api.dashboard(),
          api.skdAttempts(),
          api.planningOverview().catch(() => null),
        ]);
        setData(dash);
        setAttempts(atts);
        setPlanning(plan);
      } catch (e) {
        setError(e instanceof Error ? e.message : "Gagal memuat ringkasan.");
      } finally {
        setLoading(false);
      }
    }
    void load();
  }, []);

  useEffect(() => {
    if (loading || !rootRef.current) return;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const ctx = gsap.context(() => {
      gsap.from("[data-reveal]", {
        y: 16,
        opacity: 0,
        duration: 0.6,
        stagger: 0.08,
        ease: "expo.out",
        clearProps: "transform,opacity",
      });
    }, rootRef);
    return () => ctx.revert();
  }, [loading]);

  const activeAttempt = attempts.find((a) => a.status === "active") ?? null;
  const regDays = data?.nearest_registration_deadline?.days_until_end ?? 14;
  const skdDays = data?.nearest_skd_event?.days_until_start ?? 57;

  return (
    <div ref={rootRef} className="space-y-10">
      {/* Asymmetric 7/5 First-Viewport Thesis + Liquid Glass Chronometer */}
      <section className="grid items-center gap-8 py-4 lg:grid-cols-12 lg:gap-10">
        <div className="lg:col-span-7" data-reveal>
          <h1 className="max-w-[14ch] text-4xl font-bold leading-[1.03] tracking-[-0.04em] text-[var(--text-primary)] sm:text-5xl lg:text-[56px]">
            Formasi IT &amp; Ambang Batas CPNS 2026.
          </h1>
          <p className="mt-5 max-w-[48ch] text-base leading-relaxed text-[var(--text-secondary)]">
            Halo <strong className="font-semibold text-[var(--text-primary)]">{user.nickname}</strong>{" "}
            ({user.exact_major_name || user.education_level}). Pantau tenggat SSCASN, kecocokan
            prodi dari PDF resmi 5 instansi, dan latihan SKD CAT sesuai KepmenPANRB 674/2026.
          </p>

          <div className="mt-7 flex flex-wrap items-center gap-3">
            {activeAttempt ? (
              <button
                type="button"
                onClick={() => onOpenExam(activeAttempt.id)}
                className="inline-flex min-h-[46px] items-center gap-2 rounded-full bg-[var(--accent-primary)] px-6 text-sm font-semibold text-white shadow-[0_10px_24px_-8px_rgba(196,43,43,0.45)] transition hover:bg-[var(--accent-hover)]"
              >
                <span>Lanjutkan Sesi CAT</span>
                <ArrowRight className="h-4 w-4" aria-hidden="true" />
              </button>
            ) : (
              <button
                type="button"
                onClick={() => onNavigate("study")}
                className="inline-flex min-h-[46px] items-center gap-2 rounded-full bg-[var(--accent-primary)] px-6 text-sm font-semibold text-white shadow-[0_10px_24px_-8px_rgba(196,43,43,0.45)] transition hover:bg-[var(--accent-hover)]"
              >
                <BookOpenCheck className="h-4 w-4" aria-hidden="true" />
                <span>Mulai Latihan SKD</span>
              </button>
            )}

            <button
              type="button"
              onClick={() => onNavigate("formations")}
              className="inline-flex min-h-[46px] items-center gap-2 rounded-full border border-[var(--border-strong)] bg-white/70 px-5 text-sm font-semibold text-[var(--text-primary)] backdrop-blur transition hover:border-[var(--text-primary)] hover:bg-white"
            >
              <span>Periksa Formasi</span>
              <ArrowRight className="h-4 w-4" aria-hidden="true" />
            </button>

            <a
              href="https://sscasn.bkn.go.id"
              target="_blank"
              rel="noreferrer"
              className="inline-flex min-h-[46px] items-center gap-1.5 px-3 text-sm font-semibold text-[var(--text-secondary)] hover:text-[var(--text-primary)]"
            >
              <span>SSCASN</span>
              <ArrowUpRight className="h-4 w-4" aria-hidden="true" />
            </a>
          </div>
        </div>

        {/* Optical Chronometer Liquid Glass Sheet */}
        <aside className="liquid-glass rounded-[22px] p-6 lg:col-span-5" data-reveal>
          <div className="flex items-baseline justify-between gap-2 border-b border-[var(--border-hairline)] pb-4">
            <span className="text-sm font-semibold text-[var(--text-primary)]">
              Tenggat Terverifikasi
            </span>
            <span className="font-mono text-xs text-[var(--text-muted)]">
              BKN 7758 · {data?.today_wib ?? "7 Des 2026"}
            </span>
          </div>

          <div className="divide-y divide-[var(--border-hairline)]">
            <div className="grid grid-cols-[72px_minmax(0,1fr)_auto] items-center gap-3 py-4">
              <span className="font-mono text-2xl font-bold tracking-[-0.04em] text-[var(--accent-primary)]">
                H-{regDays}
              </span>
              <div>
                <p className="text-sm font-semibold text-[var(--text-primary)]">
                  Tutup Pendaftaran SSCASN
                </p>
                <p className="text-xs text-[var(--text-muted)]">
                  Kementan 23.59 WIB · Kemdiktisaintek buka 5 Des
                </p>
              </div>
              <span className="font-mono text-xs font-medium text-[var(--text-secondary)]">
                21 Des 2026
              </span>
            </div>

            <div className="grid grid-cols-[72px_minmax(0,1fr)_auto] items-center gap-3 py-4">
              <span className="font-mono text-2xl font-bold tracking-[-0.04em] text-[var(--text-primary)]">
                H-{skdDays}
              </span>
              <div>
                <p className="text-sm font-semibold text-[var(--text-primary)]">
                  Pelaksanaan SKD CAT BKN
                </p>
                <p className="text-xs text-[var(--text-muted)]">
                  110 soal · 100 mnt · KepmenPANRB 674/2026
                </p>
              </div>
              <span className="font-mono text-xs font-medium text-[var(--text-secondary)]">
                2–21 Feb 2027
              </span>
            </div>

            <div className="grid grid-cols-[72px_minmax(0,1fr)_auto] items-center gap-3 py-4">
              <span className="font-mono text-2xl font-bold tracking-[-0.04em] text-[var(--text-primary)]">
                H-113
              </span>
              <div>
                <p className="text-sm font-semibold text-[var(--text-primary)]">
                  Pelaksanaan SKB CAT &amp; Non-CAT
                </p>
                <p className="text-xs text-[var(--text-muted)]">
                  Hasil akhir 15–20 Apr · Usul NIP Mei 2027
                </p>
              </div>
              <span className="font-mono text-xs font-medium text-[var(--text-secondary)]">
                30 Mar–12 Apr
              </span>
            </div>
          </div>

          <div className="mt-2 flex flex-wrap items-center justify-between gap-3 border-t border-[var(--border-hairline)] pt-4">
            <div className="flex items-center gap-4">
              <img src={PORTAL_SEALS.sscasn.logo} alt="SSCASN" className="h-5 w-auto object-contain" />
              <img src={PORTAL_SEALS.bkn.logo} alt="BKN" className="h-5 w-auto object-contain" />
              <img src={PORTAL_SEALS.kemenpanrb.logo} alt="KemenPANRB" className="h-5 w-auto object-contain" />
            </div>
            <button
              type="button"
              onClick={() => onNavigate("schedules")}
              className="text-xs font-semibold text-[var(--text-primary)] underline underline-offset-4"
            >
              Lihat 16 tahap
            </button>
          </div>
        </aside>
      </section>

      {error && (
        <div className="rounded-2xl bg-[var(--accent-soft)] px-4 py-3 text-sm text-[var(--accent-primary)]">
          {error}
        </div>
      )}

      {/* Official Agency Optical Lens Rail */}
      <section className="liquid-glass rounded-[22px] p-3" data-reveal>
        <div className="flex flex-wrap items-center justify-between gap-3">
          <div className="flex flex-wrap items-center gap-2">
            {Object.values(AGENCY_ASSETS).map((a) => (
              <button
                key={a.code}
                type="button"
                onClick={() => onNavigate("formations")}
                className="inline-flex h-11 items-center gap-2.5 rounded-xl bg-white/70 px-3.5 text-xs font-semibold text-[var(--text-primary)] transition hover:bg-white"
              >
                <img src={a.logo} alt="" className="h-5 w-5 object-contain" />
                <span>{a.shortName}</span>
              </button>
            ))}
          </div>
          <span className="px-2 font-mono text-xs text-[var(--text-muted)]">
            {data?.verified_formations_count ?? 18} formasi · {data?.verified_sources_count ?? 27}{" "}
            sumber resmi
          </span>
        </div>
      </section>

      {/* Operational Split: Shortlist + Progress Summary */}
      <section className="grid gap-6 lg:grid-cols-12" data-reveal>
        <div className="paper-surface overflow-hidden rounded-[22px] lg:col-span-8">
          <div className="flex items-center justify-between border-b border-[var(--border-hairline)] px-6 py-4">
            <h2 className="text-lg font-bold tracking-tight text-[var(--text-primary)]">
              Shortlist Formasi Anda ({data?.shortlist_count ?? 0})
            </h2>
            <button
              type="button"
              onClick={() => onNavigate("formations")}
              className="text-xs font-semibold text-[var(--accent-primary)] hover:underline"
            >
              Kelola di Formasi →
            </button>
          </div>

          {!data || data.shortlisted_formations.length === 0 ? (
            <div className="p-8 text-sm text-[var(--text-muted)]">
              Belum ada formasi yang ditandai. Buka tab{" "}
              <button
                type="button"
                onClick={() => onNavigate("formations")}
                className="font-semibold text-[var(--text-primary)] underline"
              >
                Formasi
              </button>{" "}
              untuk memilih target utama Anda.
            </div>
          ) : (
            <div className="divide-y divide-[var(--border-hairline)]">
              {data.shortlisted_formations.map((f) => {
                const logo = getAgencyLogo(f.agency_code);
                return (
                  <div
                    key={f.id}
                    className="flex flex-wrap items-center justify-between gap-4 px-6 py-4"
                  >
                    <div className="flex items-center gap-3.5">
                      {logo && (
                        <div className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-subtle)] p-1.5">
                          <img src={logo} alt={f.agency_name} className="max-h-7 max-w-7 object-contain" />
                        </div>
                      )}
                      <div>
                        <p className="text-sm font-semibold text-[var(--text-primary)]">
                          {f.job_title}
                        </p>
                        <p className="text-xs text-[var(--text-muted)]">
                          {f.agency_name} · {f.registration_close_label}
                        </p>
                      </div>
                    </div>
                    <StatusBadge status={f.profile_match.status} />
                  </div>
                );
              })}
            </div>
          )}
        </div>

        <aside className="liquid-glass flex flex-col justify-between rounded-[22px] p-6 lg:col-span-4">
          <div className="space-y-5">
            <div>
              <h2 className="text-lg font-bold tracking-tight text-[var(--text-primary)]">
                Kesiapan Berkas &amp; CAT
              </h2>
              <p className="mt-1 text-xs text-[var(--text-secondary)]">
                Checklist pra-daftar SSCASN &amp; progres sesi SKD terbaru.
              </p>
            </div>

            <div className="space-y-3 border-t border-[var(--border-hairline)] pt-4">
              <div className="flex items-center justify-between text-sm">
                <span className="text-[var(--text-secondary)]">Checklist SSCASN</span>
                <span className="font-mono font-bold text-[var(--text-primary)]">
                  {data?.checklist_completed ?? 0}/{data?.checklist_total ?? 8}
                </span>
              </div>
              <div className="flex items-center justify-between text-sm">
                <span className="text-[var(--text-secondary)]">Sesi CAT Selesai</span>
                <span className="font-mono font-bold text-[var(--text-primary)]">
                  {attempts.filter((a) => a.status === "finished").length}
                </span>
              </div>
              <div className="flex items-center justify-between text-sm">
                <span className="text-[var(--text-secondary)]">Kisi-kisi SKB TA 2026</span>
                <StatusBadge status="Latihan pendukung" />
              </div>
            </div>
          </div>

          <button
            type="button"
            onClick={() => onNavigate("schedules")}
            className="mt-6 inline-flex min-h-[44px] w-full items-center justify-center gap-2 rounded-full bg-[var(--text-primary)] px-4 text-xs font-semibold text-white hover:bg-[#1f242c]"
          >
            <CheckCircle2 className="h-4 w-4" aria-hidden="true" />
            <span>Buka Checklist &amp; Jadwal</span>
          </button>
        </aside>
      </section>

      {/* Weekly Study Plan & Optional Mutual Partner Summary (E-07) */}
      {planning && (
        <section className="grid gap-6 lg:grid-cols-12" data-reveal>
          <div className="paper-surface rounded-[22px] p-6 lg:col-span-7">
            <div className="flex flex-wrap items-center justify-between gap-2">
              <h2 className="text-lg font-bold tracking-tight text-[var(--text-primary)]">
                Rencana Belajar Mingguan (7 Hari Terakhir)
              </h2>
              <button
                type="button"
                onClick={() => onNavigate("settings")}
                className="text-xs font-semibold text-[var(--accent-primary)] hover:underline"
              >
                Atur target →
              </button>
            </div>
            <div className="mt-4 grid gap-4 sm:grid-cols-2">
              <div className="rounded-xl bg-[var(--bg-subtle)] p-4">
                <p className="text-xs text-[var(--text-muted)]">Sesi CAT Selesai</p>
                <p className="mt-1 font-mono text-2xl font-bold text-[var(--text-primary)]">
                  {planning.weekly_progress.sessions_completed_7d}
                  <span className="text-xs font-normal text-[var(--text-muted)]">
                    /{planning.study_plan.weekly_target_sessions} sesi
                  </span>
                </p>
              </div>
              <div className="rounded-xl bg-[var(--bg-subtle)] p-4">
                <p className="text-xs text-[var(--text-muted)]">Soal Dikerjakan</p>
                <p className="mt-1 font-mono text-2xl font-bold text-[var(--text-primary)]">
                  {planning.weekly_progress.questions_answered_7d}
                  <span className="text-xs font-normal text-[var(--text-muted)]">
                    /{planning.study_plan.weekly_target_questions} soal
                  </span>
                </p>
              </div>
            </div>
            {planning.study_plan.focus_topics.length > 0 && (
              <div className="mt-4 flex flex-wrap gap-1.5">
                {planning.study_plan.focus_topics.map((t) => (
                  <span
                    key={t}
                    className="rounded-lg border border-[var(--border-hairline)] bg-white px-2.5 py-1 text-xs font-medium text-[var(--text-secondary)]"
                  >
                    {t}
                  </span>
                ))}
              </div>
            )}
          </div>

          <aside className="liquid-glass rounded-[22px] p-6 lg:col-span-5">
            <h2 className="text-lg font-bold tracking-tight text-[var(--text-primary)]">
              Mode Berdua · Adit &amp; Debby
            </h2>
            {planning.partner_mutual_enabled && planning.partner_summary ? (
              <div className="mt-4 space-y-3 text-sm">
                <div>
                  <p className="font-bold text-[var(--text-primary)]">
                    {planning.partner_summary.nickname}
                  </p>
                  <p className="text-xs text-[var(--text-muted)]">
                    {planning.partner_summary.exact_major_name}
                  </p>
                </div>
                <div className="grid grid-cols-2 gap-3 border-t border-[var(--border-hairline)] pt-3 text-xs">
                  <div>
                    <span className="text-[var(--text-muted)]">Sesi 7 hari</span>
                    <p className="mt-0.5 font-mono text-base font-bold text-[var(--text-primary)]">
                      {planning.partner_summary.sessions_completed_7d}/
                      {planning.partner_summary.weekly_target_sessions}
                    </p>
                  </div>
                  <div>
                    <span className="text-[var(--text-muted)]">Soal 7 hari</span>
                    <p className="mt-0.5 font-mono text-base font-bold text-[var(--text-primary)]">
                      {planning.partner_summary.questions_answered_7d}/
                      {planning.partner_summary.weekly_target_questions}
                    </p>
                  </div>
                </div>
              </div>
            ) : (
              <div className="mt-3 space-y-3 text-xs text-[var(--text-secondary)]">
                <p>
                  {planning.my_share_consent
                    ? "Anda sudah menyetujui berbagi ringkasan. Menunggu persetujuan timbal balik dari pasangan."
                    : "Ringkasan belajar pasangan bersifat privat dan hanya tampil bila kedua pihak sama-sama menyetujui di Pengaturan."}
                </p>
                <button
                  type="button"
                  onClick={() => onNavigate("settings")}
                  className="inline-flex min-h-[38px] items-center rounded-full border border-[var(--border-strong)] bg-white px-4 text-xs font-semibold text-[var(--text-primary)]"
                >
                  Atur Mode Berdua
                </button>
              </div>
            )}
          </aside>
        </section>
      )}
    </div>
  );
}
