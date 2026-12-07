import { FormEvent, useEffect, useState } from "react";
import { LogOut, Save, Users } from "lucide-react";
import { api, ApiClientError, PlanningOverview, UserProfile } from "../lib/api";

interface SettingsPageProps {
  user: UserProfile;
  onUpdated: (user: UserProfile) => void;
  onLogout: () => void;
}

export function SettingsPage({
  user,
  onUpdated,
  onLogout,
}: SettingsPageProps) {
  const [nickname, setNickname] = useState(user.nickname);
  const [educationLevel, setEducationLevel] = useState(user.education_level);
  const [exactMajor, setExactMajor] = useState(user.exact_major_name);
  const [needCategory, setNeedCategory] = useState(user.need_category);
  const [targetExamDate, setTargetExamDate] = useState(
    user.target_exam_date ?? "2027-02-02",
  );
  const [extraTime, setExtraTime] = useState(user.accessibility_extra_time);
  const [saving, setSaving] = useState(false);
  const [feedback, setFeedback] = useState<{
    type: "ok" | "err";
    text: string;
  } | null>(null);

  // Study plan & mutual partner consent state (E-07)
  const [planning, setPlanning] = useState<PlanningOverview | null>(null);
  const [targetSessions, setTargetSessions] = useState(4);
  const [targetQuestions, setTargetQuestions] = useState(150);
  const [planNotes, setPlanNotes] = useState("");
  const [savingPlan, setSavingPlan] = useState(false);
  const [planMsg, setPlanMsg] = useState<string | null>(null);
  const [savingConsent, setSavingConsent] = useState(false);

  useEffect(() => {
    void api
      .planningOverview()
      .then((ov) => {
        setPlanning(ov);
        setTargetSessions(ov.study_plan.weekly_target_sessions);
        setTargetQuestions(ov.study_plan.weekly_target_questions);
        setPlanNotes(ov.study_plan.notes);
      })
      .catch(() => undefined);
  }, []);

  async function handleSavePlan(e: FormEvent) {
    e.preventDefault();
    setSavingPlan(true);
    setPlanMsg(null);
    try {
      const ov = await api.updateStudyPlan({
        weekly_target_sessions: Number(targetSessions) || 4,
        weekly_target_questions: Number(targetQuestions) || 150,
        focus_topics: planning?.study_plan.focus_topics ?? [
          "Penalaran Induktif",
          "Penalaran Matriks",
          "Adaptasi terhadap Perkembangan TIK",
        ],
        notes: planNotes,
      });
      setPlanning(ov);
      setPlanMsg("Rencana belajar mingguan tersimpan.");
    } catch (err) {
      setPlanMsg(err instanceof Error ? err.message : "Gagal menyimpan rencana belajar.");
    } finally {
      setSavingPlan(false);
    }
  }

  async function handleToggleConsent(next: boolean) {
    setSavingConsent(true);
    try {
      const ov = await api.updatePartnerConsent(next);
      setPlanning(ov);
    } finally {
      setSavingConsent(false);
    }
  }

  async function handleSubmit(e: FormEvent) {
    e.preventDefault();
    setSaving(true);
    setFeedback(null);
    try {
      const { user: updated } = await api.updateProfile({
        nickname,
        education_level: educationLevel,
        exact_major_name: exactMajor,
        need_category: needCategory,
        target_exam_date: targetExamDate || null,
        accessibility_extra_time: extraTime,
      });
      onUpdated(updated);
      setFeedback({
        type: "ok",
        text: "Pengaturan profil ijazah dan target berhasil disimpan.",
      });
    } catch (err) {
      setFeedback({
        type: "err",
        text:
          err instanceof ApiClientError
            ? err.message
            : "Gagal menyimpan pengaturan.",
      });
    } finally {
      setSaving(false);
    }
  }

  return (
    <div className="max-w-2xl space-y-6">
      <header className="space-y-1 border-b border-[var(--border-hairline)] pb-5">
        <h1 className="text-2xl font-bold tracking-tight text-[var(--text-primary)]">
          Pengaturan Profil &amp; Ijazah
        </h1>
        <p className="text-sm text-[var(--text-secondary)]">
          Akun aktif: <strong>{user.email}</strong>. Nama program studi persis
          pada ijazah dipakai untuk menilai kecocokan formasi secara akurat.
        </p>
      </header>

      <form
        onSubmit={handleSubmit}
        className="space-y-5 rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)] p-5 sm:p-6"
      >
        <div>
          <label
            htmlFor="set-nick"
            className="block text-sm font-semibold text-[var(--text-primary)]"
          >
            Nama Panggilan
          </label>
          <input
            id="set-nick"
            type="text"
            required
            value={nickname}
            onChange={(e) => setNickname(e.target.value)}
            className="mt-1.5 min-h-[44px] w-full rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3.5 text-sm"
          />
        </div>

        <div className="grid gap-4 sm:grid-cols-2">
          <div>
            <label
              htmlFor="set-level"
              className="block text-sm font-semibold text-[var(--text-primary)]"
            >
              Jenjang Ijazah
            </label>
            <select
              id="set-level"
              value={educationLevel}
              onChange={(e) => setEducationLevel(e.target.value)}
              className="mt-1.5 min-h-[44px] w-full rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3.5 text-sm"
            >
              <option value="S-1">S-1 (Sarjana)</option>
              <option value="D-IV">D-IV (Sarjana Terapan)</option>
              <option value="D-III">D-III (Diploma Tiga)</option>
              <option value="S-2">S-2 (Magister)</option>
            </select>
          </div>

          <div>
            <label
              htmlFor="set-need"
              className="block text-sm font-semibold text-[var(--text-primary)]"
            >
              Kategori Kebutuhan
            </label>
            <select
              id="set-need"
              value={needCategory}
              onChange={(e) => setNeedCategory(e.target.value)}
              className="mt-1.5 min-h-[44px] w-full rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3.5 text-sm"
            >
              <option value="umum">Kebutuhan Umum (NAB 65/80/166)</option>
              <option value="cumlaude">Cum Laude (Total ≥311, TIU ≥85)</option>
              <option value="disabilitas">
                Penyandang Disabilitas (Total ≥286, TIU ≥60)
              </option>
              <option value="papua">
                Putra/Putri Papua (Total ≥286, TIU ≥60)
              </option>
              <option value="diaspora">Diaspora (Total ≥311, TIU ≥85)</option>
            </select>
          </div>
        </div>

        <div>
          <label
            htmlFor="set-major"
            className="block text-sm font-semibold text-[var(--text-primary)]"
          >
            Nama Program Studi Persis di Ijazah
          </label>
          <input
            id="set-major"
            type="text"
            value={exactMajor}
            onChange={(e) => setExactMajor(e.target.value)}
            placeholder="Contoh: S-1 Teknik Informatika atau S-1 Informatika"
            className="mt-1.5 min-h-[44px] w-full rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3.5 text-sm"
          />
          <div className="mt-2 flex flex-wrap gap-2">
            {[
              "S-1 Teknik Informatika",
              "S-1 Informatika",
              "D-IV Teknik Informatika",
              "D-III Teknik Informatika",
            ].map((preset) => (
              <button
                key={preset}
                type="button"
                onClick={() => {
                  setExactMajor(preset);
                  if (preset.startsWith("S-1")) setEducationLevel("S-1");
                  if (preset.startsWith("D-IV")) setEducationLevel("D-IV");
                  if (preset.startsWith("D-III")) setEducationLevel("D-III");
                }}
                className="min-h-[38px] rounded-md border border-[var(--border-hairline)] bg-[var(--bg-subtle)] px-2.5 text-xs font-medium text-[var(--text-primary)] hover:border-[var(--accent-primary)]"
              >
                {preset}
              </button>
            ))}
          </div>
        </div>

        <div>
          <label
            htmlFor="set-date"
            className="block text-sm font-semibold text-[var(--text-primary)]"
          >
            Target Tanggal Ujian SKD (WIB)
          </label>
          <input
            id="set-date"
            type="date"
            value={targetExamDate}
            onChange={(e) => setTargetExamDate(e.target.value)}
            className="mt-1.5 min-h-[44px] w-full rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] px-3.5 text-sm tabular-nums"
          />
        </div>

        <label className="flex min-h-[44px] cursor-pointer items-start gap-3 rounded-lg border border-[var(--border-hairline)] bg-[var(--bg-canvas)] p-3.5">
          <input
            type="checkbox"
            checked={extraTime}
            onChange={(e) => setExtraTime(e.target.checked)}
            className="mt-1 h-4 w-4 accent-[var(--accent-primary)]"
          />
          <span className="text-xs text-[var(--text-secondary)]">
            <strong className="block text-sm text-[var(--text-primary)]">
              Durasi aksesibilitas disabilitas sensorik netra
            </strong>
            Menggunakan durasi 130 menit SKD dan 120 menit SKB sesuai
            KepmenPANRB 674/2026 Lampiran I bagian F &amp; G.
          </span>
        </label>

        {feedback && (
          <div
            role="status"
            className={`rounded-lg border px-3.5 py-2.5 text-sm font-medium ${
              feedback.type === "ok"
                ? "border-[#b7dfc8] bg-[var(--status-verified-bg)] text-[var(--status-verified-fg)]"
                : "border-[#efc0c0] bg-[var(--status-danger-bg)] text-[var(--status-danger-fg)]"
            }`}
          >
            {feedback.text}
          </div>
        )}

        <div className="flex flex-wrap items-center justify-between gap-3 pt-2">
          <button
            type="submit"
            disabled={saving}
            className="inline-flex min-h-[46px] items-center gap-2 rounded-lg bg-[var(--accent-primary)] px-5 text-sm font-semibold text-white transition-colors hover:bg-[var(--accent-hover)] disabled:opacity-60"
          >
            <Save className="h-4 w-4" aria-hidden="true" />
            <span>{saving ? "Menyimpan..." : "Simpan Pengaturan"}</span>
          </button>

          <button
            type="button"
            onClick={onLogout}
            className="inline-flex min-h-[46px] items-center gap-2 rounded-lg border border-[var(--border-hairline)] px-4 text-sm font-semibold text-[var(--status-danger-fg)] hover:bg-[var(--status-danger-bg)]"
          >
            <LogOut className="h-4 w-4" aria-hidden="true" />
            <span>Keluar dari Sesi</span>
          </button>
        </div>
      </form>

      {/* Weekly Study Plan & Mutual Partner Opt-In (E-07) */}
      <div className="mt-6 grid gap-6 lg:grid-cols-2">
        <form
          onSubmit={(e) => void handleSavePlan(e)}
          className="paper-surface space-y-4 rounded-2xl p-6"
        >
          <div>
            <h2 className="text-lg font-bold tracking-tight text-[var(--text-primary)]">
              Rencana Belajar Mingguan
            </h2>
            <p className="mt-1 text-xs text-[var(--text-secondary)]">
              Target ini dipantau otomatis pada halaman Ikhtisar berdasarkan aktivitas 7 hari
              terakhir.
            </p>
          </div>

          <div className="grid grid-cols-2 gap-3">
            <div>
              <label
                htmlFor="plan-sessions"
                className="block text-xs font-semibold text-[var(--text-secondary)]"
              >
                Target Sesi / Minggu
              </label>
              <input
                id="plan-sessions"
                type="number"
                min={1}
                max={30}
                value={targetSessions}
                onChange={(e) => setTargetSessions(Number(e.target.value))}
                className="mt-1.5 min-h-[42px] w-full rounded-xl border border-[var(--border-strong)] bg-white px-3 font-mono text-sm"
              />
            </div>
            <div>
              <label
                htmlFor="plan-questions"
                className="block text-xs font-semibold text-[var(--text-secondary)]"
              >
                Target Soal / Minggu
              </label>
              <input
                id="plan-questions"
                type="number"
                min={10}
                max={2000}
                value={targetQuestions}
                onChange={(e) => setTargetQuestions(Number(e.target.value))}
                className="mt-1.5 min-h-[42px] w-full rounded-xl border border-[var(--border-strong)] bg-white px-3 font-mono text-sm"
              />
            </div>
          </div>

          <div>
            <label
              htmlFor="plan-notes"
              className="block text-xs font-semibold text-[var(--text-secondary)]"
            >
              Catatan Fokus Minggu Ini
            </label>
            <textarea
              id="plan-notes"
              rows={2}
              value={planNotes}
              onChange={(e) => setPlanNotes(e.target.value)}
              className="mt-1.5 w-full rounded-xl border border-[var(--border-strong)] bg-white p-2.5 text-xs"
            />
          </div>

          {planMsg && (
            <p className="text-xs font-semibold text-[var(--status-ok)]">{planMsg}</p>
          )}

          <button
            type="submit"
            disabled={savingPlan}
            className="inline-flex min-h-[42px] items-center gap-2 rounded-full bg-[var(--text-primary)] px-5 text-xs font-semibold text-white disabled:opacity-50"
          >
            <Save className="h-3.5 w-3.5" aria-hidden="true" />
            <span>{savingPlan ? "Menyimpan..." : "Simpan Rencana Mingguan"}</span>
          </button>
        </form>

        <section className="liquid-glass-strong flex flex-col justify-between rounded-2xl p-6">
          <div>
            <div className="flex items-center gap-2">
              <Users className="h-4 w-4 text-[var(--accent-primary)]" aria-hidden="true" />
              <h2 className="text-lg font-bold tracking-tight text-[var(--text-primary)]">
                Mode Berdua · Adit &amp; Debby (Opt-In)
              </h2>
            </div>
            <p className="mt-2 text-xs leading-relaxed text-[var(--text-secondary)]">
              Ringkasan progres pasangan (jumlah sesi &amp; soal 7 hari terakhir, tanpa isi jawaban
              pribadi) <strong>hanya tampil bila kedua pihak sama-sama menyetujui</strong>. Anda
              dapat mencabut persetujuan kapan saja dan ringkasan langsung hilang seketika.
            </p>

            <div className="mt-4 rounded-xl border border-[var(--border-hairline)] bg-white/80 p-4 text-xs">
              <p className="font-semibold text-[var(--text-primary)]">
                Status saat ini:{" "}
                {planning?.partner_mutual_enabled
                  ? "Aktif (keduanya menyetujui)"
                  : planning?.my_share_consent
                    ? "Anda setuju · menunggu pasangan"
                    : "Nonaktif (privat penuh)"}
              </p>
              {planning?.partner_summary && (
                <p className="mt-1 text-[var(--text-secondary)]">
                  Pasangan ({planning.partner_summary.nickname}):{" "}
                  <span className="font-mono font-semibold text-[var(--text-primary)]">
                    {planning.partner_summary.sessions_completed_7d} sesi ·{" "}
                    {planning.partner_summary.questions_answered_7d} soal
                  </span>{" "}
                  dalam 7 hari terakhir.
                </p>
              )}
            </div>
          </div>

          <div className="mt-5">
            <button
              type="button"
              disabled={savingConsent}
              onClick={() => void handleToggleConsent(!(planning?.my_share_consent ?? false))}
              className={`min-h-[44px] w-full rounded-full text-xs font-semibold transition disabled:opacity-50 ${
                planning?.my_share_consent
                  ? "border border-[var(--accent-primary)] bg-[var(--accent-soft)] text-[var(--accent-primary)] hover:bg-[var(--accent-primary)] hover:text-white"
                  : "bg-[var(--accent-primary)] text-white hover:bg-[var(--accent-hover)]"
              }`}
            >
              {planning?.my_share_consent
                ? "Cabut Persetujuan Berbagi Progres"
                : "Setujui Berbagi Ringkasan Progres"}
            </button>
          </div>
        </section>
      </div>
    </div>
  );
}
