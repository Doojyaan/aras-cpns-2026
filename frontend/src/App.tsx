import { useCallback, useEffect, useState } from "react";
import {
  BookOpenCheck,
  BriefcaseBusiness,
  CalendarClock,
  Home,
  Settings,
} from "lucide-react";
import { api, UserProfile } from "./lib/api";
import { KineticOpticalCanvas } from "./components/KineticOpticalCanvas";
import { LoginPage } from "./pages/LoginPage";
import { DashboardPage } from "./pages/DashboardPage";
import { FormationsPage } from "./pages/FormationsPage";
import { SchedulesPage } from "./pages/SchedulesPage";
import { SettingsPage } from "./pages/SettingsPage";
import { StudyPage } from "./pages/StudyPage";
import { ExamPage } from "./pages/ExamPage";
import { ResultPage } from "./pages/ResultPage";
import { AGENCY_ASSETS, PORTAL_SEALS } from "./lib/agencies";

type TabId = "today" | "formations" | "study" | "schedules" | "settings";

type ViewState =
  | { kind: "tab"; tab: TabId }
  | { kind: "exam"; attemptId: string }
  | { kind: "result"; attemptId: string };

const NAV_ITEMS: { id: TabId; label: string; icon: typeof Home }[] = [
  { id: "today", label: "Ikhtisar", icon: Home },
  { id: "formations", label: "Formasi", icon: BriefcaseBusiness },
  { id: "study", label: "Belajar CAT", icon: BookOpenCheck },
  { id: "schedules", label: "Jadwal", icon: CalendarClock },
  { id: "settings", label: "Pengaturan", icon: Settings },
];

export default function App() {
  const [user, setUser] = useState<UserProfile | null>(null);
  const [checkingAuth, setCheckingAuth] = useState(true);
  const [view, setView] = useState<ViewState>(() => {
    const hash = window.location.hash;
    if (hash.startsWith("#ujian/")) {
      return { kind: "exam", attemptId: decodeURIComponent(hash.slice(7)) };
    }
    if (hash.startsWith("#hasil/")) {
      return { kind: "result", attemptId: decodeURIComponent(hash.slice(7)) };
    }
    return { kind: "tab", tab: "today" };
  });
  const [scrolled, setScrolled] = useState(false);
  const [studyInit, setStudyInit] = useState<{
    tab: "skd" | "skb" | "riwayat" | "bookmark";
    roleHint: string | null;
  }>({ tab: "skd", roleHint: null });

  useEffect(() => {
    async function check() {
      try {
        const res = await api.me();
        setUser(res.user);
      } catch {
        setUser(null);
      } finally {
        setCheckingAuth(false);
      }
    }
    void check();
  }, []);

  useEffect(() => {
    if (view.kind === "exam") return;
    const onScroll = () => setScrolled(window.scrollY > 24);
    window.addEventListener("scroll", onScroll, { passive: true });
    return () => window.removeEventListener("scroll", onScroll);
  }, [view.kind]);

  const handleExamFinished = useCallback((id: string) => {
    setView({ kind: "result", attemptId: id });
  }, []);

  const handleExamExit = useCallback(() => {
    setView({ kind: "tab", tab: "study" });
  }, []);

  useEffect(() => {
    if (view.kind === "exam") {
      window.history.replaceState(null, "", `#ujian/${encodeURIComponent(view.attemptId)}`);
    } else if (view.kind === "result") {
      window.history.replaceState(null, "", `#hasil/${encodeURIComponent(view.attemptId)}`);
    } else if (window.location.hash) {
      window.history.replaceState(null, "", "#");
    }
  }, [view]);

  async function handleLogout() {
    try {
      await api.logout();
    } finally {
      setUser(null);
      setStudyInit({ tab: "skd", roleHint: null });
      setView({ kind: "tab", tab: "today" });
    }
  }

  if (checkingAuth) {
    return (
      <div className="flex min-h-screen items-center justify-center text-sm text-[var(--text-secondary)]">
        Memeriksa sesi ARAS...
      </div>
    );
  }

  if (!user) {
    return (
      <>
        <KineticOpticalCanvas />
        <div className="relative z-10">
          <LoginPage onSuccess={(u) => setUser(u)} />
        </div>
      </>
    );
  }

  // Active CAT exam runs in calm zero-distraction mode (NO animated canvas, NO floating glass chrome)
  if (view.kind === "exam") {
    return (
      <ExamPage
        attemptId={view.attemptId}
        onFinished={handleExamFinished}
        onExit={handleExamExit}
      />
    );
  }

  const activeTab: TabId = view.kind === "tab" ? view.tab : "study";

  return (
    <>
      <KineticOpticalCanvas />

      <div className="relative z-10 mx-auto max-w-[1360px] px-4 pb-24 pt-3 sm:px-7 md:pb-16 md:pt-4">
        {/* Floating Single-Line Liquid Glass Top Navigation (ARAS Signature) */}
        <header
          className={`sticky top-3.5 z-40 flex h-[60px] items-center justify-between gap-4 rounded-full border border-white/90 px-3 pl-4 transition-colors ${
            scrolled ? "bg-white/92" : "bg-white/72"
          } backdrop-blur-2xl backdrop-saturate-200 shadow-[0_14px_34px_-16px_rgba(15,23,42,0.16),0_1px_2px_rgba(15,23,42,0.05),inset_0_1.5px_0_#ffffff]`}
        >
          <button
            type="button"
            onClick={() => setView({ kind: "tab", tab: "today" })}
            className="flex shrink-0 items-center gap-2.5 text-left"
          >
            <img src="/favicon.svg" alt="" aria-hidden="true" className="h-7 w-7" />
            <span className="text-[18px] font-extrabold tracking-[-0.045em] text-[var(--text-primary)]">
              ARAS
            </span>
            <span
              className="hidden h-4 w-px bg-[var(--border-strong)] sm:inline-block"
              aria-hidden="true"
            />
            <span className="hidden text-xs font-medium text-[var(--text-muted)] sm:inline">
              CPNS TA 2026
            </span>
          </button>

          <nav aria-label="Navigasi utama" className="hidden items-center gap-1 md:flex">
            {NAV_ITEMS.map((item) => {
              const active = activeTab === item.id;
              return (
                <button
                  key={item.id}
                  type="button"
                  aria-current={active ? "page" : undefined}
                  onClick={() => setView({ kind: "tab", tab: item.id })}
                  className={`h-9 whitespace-nowrap rounded-full px-3.5 text-[13.5px] transition-colors ${
                    active
                      ? "bg-[var(--text-primary)] font-semibold text-white"
                      : "font-medium text-[var(--text-secondary)] hover:bg-black/5 hover:text-[var(--text-primary)]"
                  }`}
                >
                  {item.label}
                </button>
              );
            })}
          </nav>

          <button
            type="button"
            onClick={() => setView({ kind: "tab", tab: "settings" })}
            className="inline-flex h-9 shrink-0 items-center gap-2 rounded-full bg-black/[0.06] px-3.5 text-xs font-semibold text-[var(--text-primary)] hover:bg-black/[0.1]"
          >
            <span>{user.nickname}</span>
            <span className="hidden text-[var(--text-muted)] lg:inline">
              · {user.exact_major_name || user.education_level}
            </span>
          </button>
        </header>

        {/* Main View */}
        <main className="pt-7 sm:pt-9">
          {view.kind === "result" ? (
            <ResultPage
              attemptId={view.attemptId}
              onBackToStudy={() => setView({ kind: "tab", tab: "study" })}
            />
          ) : (
            <>
              {activeTab === "today" && (
                <DashboardPage
                  user={user}
                  onNavigate={(next) => setView({ kind: "tab", tab: next })}
                  onOpenExam={(id) => setView({ kind: "exam", attemptId: id })}
                />
              )}
              {activeTab === "formations" && (
                <FormationsPage
                  user={user}
                  onGoSettings={() => setView({ kind: "tab", tab: "settings" })}
                  onOpenSkb={(jobTitle) => {
                    setStudyInit({ tab: "skb", roleHint: jobTitle });
                    setView({ kind: "tab", tab: "study" });
                  }}
                />
              )}
              {activeTab === "study" && (
                <StudyPage
                  user={user}
                  initialTab={studyInit.tab}
                  roleHint={studyInit.roleHint}
                  onOpenExam={(id) => setView({ kind: "exam", attemptId: id })}
                  onOpenResult={(id) => setView({ kind: "result", attemptId: id })}
                />
              )}
              {activeTab === "schedules" && <SchedulesPage />}
              {activeTab === "settings" && (
                <SettingsPage
                  user={user}
                  onUpdated={(u) => setUser(u)}
                  onLogout={() => void handleLogout()}
                />
              )}
            </>
          )}
        </main>

        {/* Architectural Footer with Official Seals & Independence Disclaimer */}
        <footer className="mt-16 flex flex-wrap items-center justify-between gap-5 border-t border-[var(--border-strong)] pt-6 text-xs text-[var(--text-muted)]">
          <div className="flex flex-wrap items-center gap-4" aria-label="Logo Instansi Referensi">
            <img src={PORTAL_SEALS.sscasn.logo} alt="SSCASN" className="h-5 w-auto object-contain opacity-85" />
            <img src={PORTAL_SEALS.bkn.logo} alt="BKN" className="h-5 w-auto object-contain opacity-85" />
            <img src={PORTAL_SEALS.kemenpanrb.logo} alt="KemenPANRB" className="h-5 w-auto object-contain opacity-85" />
            {Object.values(AGENCY_ASSETS).map((a) => (
              <img
                key={a.code}
                src={a.logo}
                alt={a.shortName}
                className="h-5 w-auto object-contain opacity-85"
              />
            ))}
          </div>
          <p className="max-w-xl">
            ARAS adalah ruang belajar &amp; pemetaan formasi pribadi untuk Adit &amp; Debby (bukan
            situs resmi pemerintah). Logo instansi ditampilkan sebagai penanda sumber pengumuman;
            pendaftaran resmi hanya di{" "}
            <a
              href="https://sscasn.bkn.go.id"
              target="_blank"
              rel="noreferrer"
              className="font-semibold text-[var(--text-primary)] underline underline-offset-2"
            >
              sscasn.bkn.go.id
            </a>
            .
          </p>
        </footer>
      </div>

      {/* Mobile Bottom Navigation */}
      <nav
        aria-label="Navigasi bawah mobile"
        className="fixed inset-x-0 bottom-0 z-30 grid grid-cols-5 border-t border-[var(--border-hairline)] bg-white/95 backdrop-blur-lg md:hidden"
      >
        {NAV_ITEMS.map((item) => {
          const Icon = item.icon;
          const active = activeTab === item.id;
          return (
            <button
              key={item.id}
              type="button"
              aria-current={active ? "page" : undefined}
              onClick={() => setView({ kind: "tab", tab: item.id })}
              className={`flex min-h-[56px] flex-col items-center justify-center gap-1 text-[10px] font-semibold ${
                active ? "text-[var(--accent-primary)]" : "text-[var(--text-muted)]"
              }`}
            >
              <Icon className="h-4 w-4" aria-hidden="true" />
              <span>{item.label}</span>
            </button>
          );
        })}
      </nav>
    </>
  );
}
