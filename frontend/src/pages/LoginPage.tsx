import { FormEvent, useEffect, useState } from "react";
import { ArrowRight, Lock, ShieldCheck } from "lucide-react";
import { api, UserProfile } from "../lib/api";
import { AGENCY_ASSETS, PORTAL_SEALS } from "../lib/agencies";

interface LoginPageProps {
  onSuccess: (user: UserProfile) => void;
}

export function LoginPage({ onSuccess }: LoginPageProps) {
  const [mode, setMode] = useState<"login" | "register">("login");
  const [openSlots, setOpenSlots] = useState<string[]>([]);
  const [slot, setSlot] = useState<"adit" | "debby">("adit");
  const [inviteCode, setInviteCode] = useState("");
  const [email, setEmail] = useState("");
  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [error, setError] = useState<string | null>(null);
  const [loading, setLoading] = useState(false);

  useEffect(() => {
    void api
      .registrationStatus()
      .then((res) => {
        setOpenSlots(res.open_slots);
        if (res.open_slots.includes("adit")) setSlot("adit");
        else if (res.open_slots.includes("debby")) setSlot("debby");
      })
      .catch(() => setOpenSlots([]));
  }, []);

  async function handleLogin(e: FormEvent) {
    e.preventDefault();
    setError(null);
    setLoading(true);
    try {
      const res = await api.login(email.trim(), password);
      onSuccess(res.user);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Email atau kata sandi tidak cocok.");
    } finally {
      setLoading(false);
    }
  }

  async function handleRegister(e: FormEvent) {
    e.preventDefault();
    setError(null);
    if (password.length < 8) {
      setError("Kata sandi minimal 8 karakter.");
      return;
    }
    if (password !== confirmPassword) {
      setError("Konfirmasi kata sandi tidak cocok.");
      return;
    }
    setLoading(true);
    try {
      const res = await api.registerPrivate({
        slot,
        invite_code: inviteCode.trim(),
        email: email.trim(),
        password,
        nickname: slot === "adit" ? "Adit" : "Debby",
        exact_major_name:
          slot === "adit" ? "S-1 Teknik Informatika" : "S-1 Informatika",
      });
      onSuccess(res.user);
    } catch (err) {
      setError(err instanceof Error ? err.message : "Pendaftaran gagal.");
    } finally {
      setLoading(false);
    }
  }

  return (
    <div className="mx-auto flex min-h-[100dvh] max-w-[1220px] flex-col justify-between px-4 py-8 sm:px-8">
      <header className="flex items-center justify-between">
        <div className="flex items-center gap-3">
          <img src="/favicon.svg" alt="" aria-hidden="true" className="h-8 w-8" />
          <span className="text-xl font-extrabold tracking-[-0.045em] text-[var(--text-primary)]">
            ARAS
          </span>
          <span className="h-4 w-px bg-[var(--border-strong)]" aria-hidden="true" />
          <span className="text-xs font-medium text-[var(--text-muted)]">CPNS TA 2026 / 2027</span>
        </div>
        <div className="hidden items-center gap-4 sm:flex">
          <img src={PORTAL_SEALS.sscasn.logo} alt="SSCASN" className="h-5 w-auto object-contain" />
          <img src={PORTAL_SEALS.bkn.logo} alt="BKN" className="h-5 w-auto object-contain" />
          <img src={PORTAL_SEALS.kemenpanrb.logo} alt="KemenPANRB" className="h-5 w-auto object-contain" />
        </div>
      </header>

      <div className="my-10 grid items-center gap-10 lg:grid-cols-12">
        <div className="lg:col-span-7">
          <h1 className="max-w-[15ch] text-4xl font-bold leading-[1.03] tracking-[-0.04em] text-[var(--text-primary)] sm:text-5xl">
            Formasi IT &amp; Ambang Batas CPNS 2026.
          </h1>
          <p className="mt-5 max-w-[46ch] text-base leading-relaxed text-[var(--text-secondary)]">
            Ruang kerja privat khusus{" "}
            <strong className="font-semibold text-[var(--text-primary)]">Adit &amp; Debby</strong>{" "}
            — memetakan kecocokan persis prodi{" "}
            <strong className="font-semibold text-[var(--text-primary)]">
              S-1 Teknik Informatika
            </strong>{" "}
            dan{" "}
            <strong className="font-semibold text-[var(--text-primary)]">S-1 Informatika</strong>{" "}
            serta latihan SKD &amp; SKB CAT.
          </p>

          <div className="mt-8 flex flex-wrap items-center gap-3 border-t border-[var(--border-hairline)] pt-6">
            {Object.values(AGENCY_ASSETS).map((a) => (
              <div
                key={a.code}
                className="flex items-center gap-2 rounded-xl border border-white/80 bg-white/70 px-3 py-2 backdrop-blur"
              >
                <img src={a.logo} alt={a.shortName} className="h-5 w-5 object-contain" />
                <span className="text-xs font-semibold text-[var(--text-primary)]">
                  {a.shortName}
                </span>
              </div>
            ))}
          </div>
        </div>

        <section className="liquid-glass-strong rounded-[22px] p-6 sm:p-8 lg:col-span-5">
          <div className="flex items-center justify-between gap-2">
            <h2 className="text-xl font-bold tracking-tight text-[var(--text-primary)]">
              {mode === "login" ? "Masuk ke ARAS" : "Aktifkan Akun Privat"}
            </h2>
            <span className="inline-flex items-center gap-1 rounded-full bg-black/[0.06] px-2.5 py-1 text-[11px] font-semibold text-[var(--text-secondary)]">
              <Lock className="h-3 w-3" aria-hidden="true" />
              Khusus 2 Akun
            </span>
          </div>

          <div className="mt-4 grid grid-cols-2 gap-1.5 rounded-full bg-black/[0.06] p-1">
            <button
              type="button"
              onClick={() => {
                setMode("login");
                setError(null);
              }}
              className={`min-h-[38px] rounded-full text-xs font-semibold transition ${
                mode === "login"
                  ? "bg-[var(--text-primary)] text-white"
                  : "text-[var(--text-secondary)]"
              }`}
            >
              Masuk
            </button>
            <button
              type="button"
              onClick={() => {
                setMode("register");
                setError(null);
              }}
              className={`min-h-[38px] rounded-full text-xs font-semibold transition ${
                mode === "register"
                  ? "bg-[var(--text-primary)] text-white"
                  : "text-[var(--text-secondary)]"
              }`}
            >
              Daftar ({openSlots.length} slot)
            </button>
          </div>

          {mode === "login" ? (
            <form onSubmit={(e) => void handleLogin(e)} className="mt-5 space-y-4">
              <div>
                <label
                  htmlFor="login-email"
                  className="block text-xs font-semibold text-[var(--text-secondary)]"
                >
                  Email
                </label>
                <input
                  id="login-email"
                  type="email"
                  required
                  autoComplete="email"
                  placeholder="nama@email.com"
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                  className="mt-1.5 min-h-[44px] w-full rounded-xl border border-[var(--border-strong)] bg-white px-3.5 text-sm text-[var(--text-primary)]"
                />
              </div>

              <div>
                <label
                  htmlFor="login-password"
                  className="block text-xs font-semibold text-[var(--text-secondary)]"
                >
                  Kata sandi
                </label>
                <input
                  id="login-password"
                  type="password"
                  required
                  autoComplete="current-password"
                  placeholder="Masukkan kata sandi pribadi"
                  value={password}
                  onChange={(e) => setPassword(e.target.value)}
                  className="mt-1.5 min-h-[44px] w-full rounded-xl border border-[var(--border-strong)] bg-white px-3.5 text-sm text-[var(--text-primary)]"
                />
              </div>

              {error && (
                <p
                  role="alert"
                  className="rounded-xl bg-[var(--accent-soft)] px-3.5 py-2.5 text-xs font-semibold text-[var(--accent-primary)]"
                >
                  {error}
                </p>
              )}

              <button
                type="submit"
                disabled={loading}
                className="inline-flex min-h-[46px] w-full items-center justify-center gap-2 rounded-full bg-[var(--accent-primary)] px-6 text-sm font-semibold text-white transition hover:bg-[var(--accent-hover)] disabled:opacity-50"
              >
                <span>{loading ? "Memverifikasi..." : "Masuk ke ARAS"}</span>
                <ArrowRight className="h-4 w-4" aria-hidden="true" />
              </button>
            </form>
          ) : openSlots.length === 0 ? (
            <div className="mt-5 rounded-xl border border-[var(--border-hairline)] bg-white/80 p-4 text-xs text-[var(--text-secondary)]">
              <p className="font-semibold text-[var(--text-primary)]">Pendaftaran Ditutup</p>
              <p className="mt-1">
                Kedua akun privat (Adit &amp; Debby) sudah aktif. Akses publik untuk orang lain
                dikunci permanen.
              </p>
            </div>
          ) : (
            <form onSubmit={(e) => void handleRegister(e)} className="mt-5 space-y-3.5">
              <div>
                <span className="block text-xs font-semibold text-[var(--text-secondary)]">
                  Pilih Slot Pemilik
                </span>
                <div className="mt-1.5 grid grid-cols-2 gap-2">
                  {(["adit", "debby"] as const).map((s) => {
                    const available = openSlots.includes(s);
                    return (
                      <button
                        key={s}
                        type="button"
                        disabled={!available}
                        onClick={() => setSlot(s)}
                        className={`min-h-[40px] rounded-xl border px-3 text-xs font-semibold transition ${
                          slot === s && available
                            ? "border-[var(--text-primary)] bg-[var(--text-primary)] text-white"
                            : "border-[var(--border-strong)] bg-white text-[var(--text-primary)] disabled:opacity-40"
                        }`}
                      >
                        {s === "adit" ? "Adit (S-1 TI)" : "Debby (S-1 Inf)"}
                        {!available ? " · Aktif" : ""}
                      </button>
                    );
                  })}
                </div>
              </div>

              <div>
                <label
                  htmlFor="reg-invite"
                  className="block text-xs font-semibold text-[var(--text-secondary)]"
                >
                  Kode Undangan Privat
                </label>
                <input
                  id="reg-invite"
                  type="password"
                  required
                  placeholder="Masukkan kode undangan"
                  value={inviteCode}
                  onChange={(e) => setInviteCode(e.target.value)}
                  className="mt-1.5 min-h-[42px] w-full rounded-xl border border-[var(--border-strong)] bg-white px-3.5 font-mono text-sm"
                />
              </div>

              <div>
                <label
                  htmlFor="reg-email"
                  className="block text-xs font-semibold text-[var(--text-secondary)]"
                >
                  Email Pribadi
                </label>
                <input
                  id="reg-email"
                  type="email"
                  required
                  placeholder="email.pribadi@gmail.com"
                  value={email}
                  onChange={(e) => setEmail(e.target.value)}
                  className="mt-1.5 min-h-[42px] w-full rounded-xl border border-[var(--border-strong)] bg-white px-3.5 text-sm"
                />
              </div>

              <div className="grid grid-cols-2 gap-2.5">
                <div>
                  <label
                    htmlFor="reg-pass"
                    className="block text-xs font-semibold text-[var(--text-secondary)]"
                  >
                    Kata Sandi (≥8)
                  </label>
                  <input
                    id="reg-pass"
                    type="password"
                    required
                    minLength={8}
                    value={password}
                    onChange={(e) => setPassword(e.target.value)}
                    className="mt-1.5 min-h-[42px] w-full rounded-xl border border-[var(--border-strong)] bg-white px-3 text-sm"
                  />
                </div>
                <div>
                  <label
                    htmlFor="reg-pass2"
                    className="block text-xs font-semibold text-[var(--text-secondary)]"
                  >
                    Ulangi Sandi
                  </label>
                  <input
                    id="reg-pass2"
                    type="password"
                    required
                    minLength={8}
                    value={confirmPassword}
                    onChange={(e) => setConfirmPassword(e.target.value)}
                    className="mt-1.5 min-h-[42px] w-full rounded-xl border border-[var(--border-strong)] bg-white px-3 text-sm"
                  />
                </div>
              </div>

              {error && (
                <p
                  role="alert"
                  className="rounded-xl bg-[var(--accent-soft)] px-3.5 py-2.5 text-xs font-semibold text-[var(--accent-primary)]"
                >
                  {error}
                </p>
              )}

              <button
                type="submit"
                disabled={loading}
                className="inline-flex min-h-[46px] w-full items-center justify-center gap-2 rounded-full bg-[var(--accent-primary)] px-6 text-sm font-semibold text-white transition hover:bg-[var(--accent-hover)] disabled:opacity-50"
              >
                <span>{loading ? "Mendaftarkan..." : "Aktifkan Akun & Masuk"}</span>
                <ArrowRight className="h-4 w-4" aria-hidden="true" />
              </button>
            </form>
          )}

          <p className="mt-5 flex items-start gap-2 text-[11.5px] text-[var(--text-muted)]">
            <ShieldCheck className="mt-0.5 h-4 w-4 shrink-0 text-[var(--status-ok)]" aria-hidden="true" />
            <span>
              Akses dikunci maksimal 2 akun privat (Adit &amp; Debby). ARAS tidak pernah meminta
              NIK, KTP, atau unggah ijazah.
            </span>
          </p>
        </section>
      </div>

      <footer className="text-xs text-[var(--text-muted)]">
        Bukan situs resmi pemerintah · Pendaftaran CPNS TA 2026 hanya melalui{" "}
        <a
          href="https://sscasn.bkn.go.id"
          target="_blank"
          rel="noreferrer"
          className="font-semibold text-[var(--text-primary)] underline underline-offset-2"
        >
          sscasn.bkn.go.id
        </a>
      </footer>
    </div>
  );
}
