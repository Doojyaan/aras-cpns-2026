import { useCallback, useEffect, useState } from "react";
import { ArrowRight, Bookmark, ExternalLink, Search } from "lucide-react";
import { FormationItem, FormationsResponse, UserProfile, api } from "../lib/api";
import { AGENCY_ASSETS, getAgencyLogo } from "../lib/agencies";
import { StatusBadge } from "../components/StatusBadge";

interface FormationsPageProps {
  user: UserProfile;
  onGoSettings: () => void;
  onOpenSkb: (jobTitle: string) => void;
}

export function FormationsPage({ user, onGoSettings, onOpenSkb }: FormationsPageProps) {
  const [resp, setResp] = useState<FormationsResponse | null>(null);
  const [loading, setLoading] = useState(true);
  const [error, setError] = useState<string | null>(null);
  const [agency, setAgency] = useState("ALL");
  const [search, setSearch] = useState("");
  const [onlyEligible, setOnlyEligible] = useState(false);
  const [onlySaved, setOnlySaved] = useState(false);
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [noteDraft, setNoteDraft] = useState("");
  const [savingNote, setSavingNote] = useState(false);

  const load = useCallback(async () => {
    setLoading(true);
    setError(null);
    try {
      const data = await api.formations({
        agency,
        q: search.trim(),
        shortlist: onlySaved ? "true" : "",
      });
      setResp(data);
      setSelectedId((prev) => {
        if (prev && data.items.some((x) => x.id === prev)) return prev;
        return data.items[0]?.id ?? null;
      });
    } catch (e) {
      setError(e instanceof Error ? e.message : "Gagal memuat katalog formasi.");
    } finally {
      setLoading(false);
    }
  }, [agency, onlySaved, search]);

  useEffect(() => {
    void load();
  }, [load]);

  const filteredItems: FormationItem[] = (resp?.items ?? []).filter((f) => {
    if (onlyEligible && f.profile_match.status === "Tidak tercantum") return false;
    return true;
  });

  const selected =
    filteredItems.find((f) => f.id === selectedId) ?? filteredItems[0] ?? null;

  useEffect(() => {
    setNoteDraft(selected?.personal_notes ?? "");
  }, [selected?.id, selected?.personal_notes]);

  async function toggleShortlist(item: FormationItem) {
    try {
      if (item.is_shortlisted) {
        await api.removeShortlist(item.id);
      } else {
        await api.addShortlist(item.id, "");
      }
      await load();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Gagal memperbarui shortlist.");
    }
  }

  async function savePersonalNote() {
    if (!selected) return;
    setSavingNote(true);
    try {
      if (!selected.is_shortlisted) {
        await api.addShortlist(selected.id, noteDraft);
      } else {
        await api.updateShortlistNote(selected.id, noteDraft);
      }
      await load();
    } catch (e) {
      setError(e instanceof Error ? e.message : "Gagal menyimpan catatan.");
    } finally {
      setSavingNote(false);
    }
  }

  return (
    <div className="space-y-6">
      {/* Header */}
      <div className="flex flex-wrap items-end justify-between gap-4">
        <div>
          <h1 className="text-3xl font-bold tracking-tight text-[var(--text-primary)]">
            Direktori Formasi Terverifikasi
          </h1>
          <p className="mt-1.5 text-sm text-[var(--text-secondary)]">
            Dievaluasi untuk{" "}
            <strong className="font-semibold text-[var(--text-primary)]">
              {user.nickname} ({user.exact_major_name || user.education_level})
            </strong>{" "}
            ·{" "}
            <button
              type="button"
              onClick={onGoSettings}
              className="font-semibold text-[var(--accent-primary)] underline underline-offset-4"
            >
              Ubah prodi
            </button>
          </p>
        </div>

        <div className="relative w-full sm:w-72">
          <Search
            className="pointer-events-none absolute left-3.5 top-1/2 h-4 w-4 -translate-y-1/2 text-[var(--text-muted)]"
            aria-hidden="true"
          />
          <input
            type="search"
            value={search}
            onChange={(e) => setSearch(e.target.value)}
            placeholder="Cari jabatan, unit, kota..."
            aria-label="Cari formasi"
            className="min-h-[42px] w-full rounded-full border border-[var(--border-strong)] bg-white/85 pl-10 pr-4 text-sm text-[var(--text-primary)] backdrop-blur"
          />
        </div>
      </div>

      {/* Agency Lens Rail (Liquid Glass) */}
      <div className="liquid-glass flex flex-wrap items-center justify-between gap-3 rounded-[22px] p-2.5">
        <div className="flex flex-wrap items-center gap-1.5" role="group" aria-label="Filter Instansi">
          <button
            type="button"
            onClick={() => setAgency("ALL")}
            className={`h-11 rounded-xl px-3.5 text-xs font-semibold transition ${
              agency === "ALL"
                ? "bg-white text-[var(--text-primary)] shadow-sm"
                : "text-[var(--text-secondary)] hover:bg-white/60"
            }`}
          >
            Semua Instansi
          </button>
          {Object.values(AGENCY_ASSETS).map((a) => (
            <button
              key={a.code}
              type="button"
              onClick={() => setAgency(a.code)}
              className={`inline-flex h-11 items-center gap-2 rounded-xl px-3 text-xs font-semibold transition ${
                agency === a.code
                  ? "bg-white text-[var(--text-primary)] shadow-sm"
                  : "text-[var(--text-secondary)] hover:bg-white/60"
              }`}
            >
              <img src={a.logo} alt="" className="h-5 w-5 object-contain" />
              <span>{a.shortName}</span>
            </button>
          ))}
        </div>

        <div className="flex items-center gap-2">
          <button
            type="button"
            aria-pressed={onlyEligible}
            onClick={() => setOnlyEligible((v) => !v)}
            className={`h-10 rounded-xl border px-3.5 text-xs font-semibold transition ${
              onlyEligible
                ? "border-[var(--text-primary)] bg-[var(--text-primary)] text-white"
                : "border-[var(--border-strong)] bg-white/60 text-[var(--text-secondary)] hover:bg-white"
            }`}
          >
            Cocok Profil Saya
          </button>
          <button
            type="button"
            aria-pressed={onlySaved}
            onClick={() => setOnlySaved((v) => !v)}
            className={`h-10 rounded-xl border px-3.5 text-xs font-semibold transition ${
              onlySaved
                ? "border-[var(--accent-primary)] bg-[var(--accent-primary)] text-white"
                : "border-[var(--border-strong)] bg-white/60 text-[var(--text-secondary)] hover:bg-white"
            }`}
          >
            Shortlist
          </button>
        </div>
      </div>

      {error && (
        <div className="rounded-2xl bg-[var(--accent-soft)] px-4 py-3 text-sm text-[var(--accent-primary)]">
          {error}
        </div>
      )}

      {/* Split Ledger (Solid Crisp Paper) + Sticky Optical Dossier (Liquid Glass) */}
      <div className="grid items-start gap-6 lg:grid-cols-12">
        <div className="paper-surface overflow-hidden rounded-[22px] lg:col-span-7">
          <div className="hidden grid-cols-[minmax(0,1.5fr)_122px_122px_72px_40px] gap-3 border-b border-[var(--border-hairline)] bg-[var(--bg-subtle)] px-5 py-3 text-[11px] font-semibold text-[var(--text-muted)] md:grid">
            <span>Jabatan &amp; Instansi</span>
            <span>Adit · S-1 TI</span>
            <span>Debby · S-1 Inf</span>
            <span className="text-right">Kuota</span>
            <span />
          </div>

          {loading ? (
            <div className="p-8 text-sm text-[var(--text-muted)]">Memuat katalog formasi...</div>
          ) : filteredItems.length === 0 ? (
            <div className="p-8 text-center text-sm text-[var(--text-muted)]">
              Tidak ada formasi yang cocok dengan filter saat ini.
            </div>
          ) : (
            <div className="divide-y divide-[var(--border-hairline)]">
              {filteredItems.map((f) => {
                const isSel = selected?.id === f.id;
                const logo = getAgencyLogo(f.agency_code);
                return (
                  <div
                    key={f.id}
                    onClick={() => setSelectedId(f.id)}
                    role="button"
                    tabIndex={0}
                    onKeyDown={(e) => {
                      if (e.key === "Enter" || e.key === " ") {
                        e.preventDefault();
                        setSelectedId(f.id);
                      }
                    }}
                    className={`grid cursor-pointer items-center gap-3 px-5 py-4 transition md:grid-cols-[minmax(0,1.5fr)_122px_122px_72px_40px] ${
                      isSel
                        ? "bg-[#f4f6f9] shadow-[inset_3px_0_0_var(--accent-primary)]"
                        : "bg-white hover:bg-[#f8fafc]"
                    }`}
                  >
                    <div className="flex min-w-0 items-center gap-3.5">
                      {logo && (
                        <div className="flex h-10 w-10 shrink-0 items-center justify-center rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-subtle)] p-1.5">
                          <img src={logo} alt={f.agency_name} className="max-h-7 max-w-7 object-contain" />
                        </div>
                      )}
                      <div className="min-w-0">
                        <p className="truncate text-sm font-semibold text-[var(--text-primary)]">
                          {f.job_title}
                        </p>
                        <p className="truncate text-xs text-[var(--text-muted)]">
                          {f.agency_name}
                          {f.formation_code ? ` · Kode ${f.formation_code}` : ""}
                        </p>
                      </div>
                    </div>

                    <div className="flex items-center gap-1.5 md:block">
                      <span className="text-[11px] text-[var(--text-muted)] md:hidden">S-1 TI:</span>
                      <StatusBadge status={f.match_s1_teknik_informatika} />
                    </div>

                    <div className="flex items-center gap-1.5 md:block">
                      <span className="text-[11px] text-[var(--text-muted)] md:hidden">S-1 Inf:</span>
                      <StatusBadge status={f.match_s1_informatika} />
                    </div>

                    <div className="font-mono text-xs font-semibold text-[var(--text-primary)] md:text-right">
                      <span className="mr-1 font-sans text-[11px] font-normal text-[var(--text-muted)] md:hidden">
                        Kuota:
                      </span>
                      {f.quota_total}
                    </div>

                    <button
                      type="button"
                      onClick={(e) => {
                        e.stopPropagation();
                        void toggleShortlist(f);
                      }}
                      aria-label={f.is_shortlisted ? "Hapus dari shortlist" : "Simpan ke shortlist"}
                      className={`flex h-9 w-9 items-center justify-center rounded-xl transition ${
                        f.is_shortlisted
                          ? "bg-[var(--accent-soft)] text-[var(--accent-primary)]"
                          : "text-[var(--text-muted)] hover:bg-black/5 hover:text-[var(--text-primary)]"
                      }`}
                    >
                      <Bookmark
                        className="h-4 w-4"
                        fill={f.is_shortlisted ? "currentColor" : "none"}
                        aria-hidden="true"
                      />
                    </button>
                  </div>
                );
              })}
            </div>
          )}
        </div>

        {/* Sticky Liquid Glass Optical Dossier */}
        <aside className="liquid-glass-strong rounded-[22px] p-6 lg:sticky lg:top-24 lg:col-span-5">
          {!selected ? (
            <p className="text-sm text-[var(--text-muted)]">
              Pilih salah satu formasi di daftar kiri untuk melihat detail persyaratan &amp; sitasi
              PDF resmi.
            </p>
          ) : (
            <div className="space-y-5">
              <div className="flex items-center gap-3.5 border-b border-[var(--border-hairline)] pb-4">
                {getAgencyLogo(selected.agency_code) && (
                  <div className="flex h-14 w-14 shrink-0 items-center justify-center rounded-2xl border border-[var(--border-hairline)] bg-white p-2">
                    <img
                      src={getAgencyLogo(selected.agency_code)!}
                      alt={selected.agency_name}
                      className="max-h-10 max-w-10 object-contain"
                    />
                  </div>
                )}
                <div>
                  <p className="text-xs font-semibold text-[var(--text-muted)]">
                    {selected.agency_name}
                  </p>
                  <h2 className="text-xl font-bold leading-tight tracking-tight text-[var(--text-primary)]">
                    {selected.job_title}
                  </h2>
                </div>
              </div>

              <div className="flex flex-wrap gap-2">
                <StatusBadge status={selected.profile_match.status} />
                <span className="rounded-lg bg-black/[0.05] px-2.5 py-1 font-mono text-xs font-semibold text-[var(--text-primary)]">
                  Jenjang {selected.education_level}
                </span>
              </div>

              <p className="text-xs text-[var(--text-secondary)]">{selected.profile_match.reason}</p>

              <div className="grid grid-cols-2 gap-4 text-xs">
                <div>
                  <p className="font-semibold text-[var(--text-muted)]">Batas Pendaftaran</p>
                  <p className="mt-1 font-mono font-semibold text-[var(--text-primary)]">
                    {selected.registration_close_label}
                  </p>
                </div>
                <div>
                  <p className="font-semibold text-[var(--text-muted)]">Kuota Total</p>
                  <p className="mt-1 font-mono font-semibold text-[var(--text-primary)]">
                    {selected.quota_total} ({selected.need_category})
                  </p>
                </div>
                <div>
                  <p className="font-semibold text-[var(--text-muted)]">IPK Minimal</p>
                  <p className="mt-1 font-mono font-semibold text-[var(--text-primary)]">
                    {selected.min_gpa ? `≥ ${selected.min_gpa.toFixed(2)}` : "Cek pengumuman"}
                  </p>
                </div>
                <div>
                  <p className="font-semibold text-[var(--text-muted)]">Bahasa Inggris</p>
                  <p className="mt-1 font-semibold text-[var(--text-primary)]">
                    {selected.english_req || "Tidak dipersyaratkan"}
                  </p>
                </div>
              </div>

              <div className="border-t border-[var(--border-hairline)] pt-4 text-xs">
                <p className="font-semibold text-[var(--text-muted)]">Format SKB &amp; Penempatan</p>
                <p className="mt-1 font-semibold text-[var(--text-primary)]">{selected.skb_format}</p>
                <p className="mt-1 text-[var(--text-secondary)]">
                  {selected.placement_unit} · {selected.placement_location}
                </p>
                <button
                  type="button"
                  onClick={() => onOpenSkb(selected.job_title)}
                  className="mt-3 inline-flex min-h-[38px] items-center gap-1.5 rounded-full border border-[var(--accent-primary)]/40 bg-[var(--accent-soft)] px-4 text-xs font-semibold text-[var(--accent-primary)] transition hover:bg-[var(--accent-primary)] hover:text-white"
                >
                  <span>Pelajari SKB Jabatan Ini</span>
                  <ArrowRight className="h-3.5 w-3.5" aria-hidden="true" />
                </button>
              </div>

              {selected.special_requirements && (
                <div className="border-t border-[var(--border-hairline)] pt-4 text-xs">
                  <p className="font-semibold text-[var(--text-muted)]">Syarat Khusus &amp; Sitasi</p>
                  <p className="mt-1 leading-relaxed text-[var(--text-secondary)]">
                    {selected.special_requirements}
                  </p>
                  <a
                    href={selected.source_url}
                    target="_blank"
                    rel="noreferrer"
                    className="mt-2 inline-flex items-center gap-1 font-mono text-[11px] font-semibold text-[var(--accent-primary)] underline underline-offset-4"
                  >
                    <span>{selected.source_ref}</span>
                    <ExternalLink className="h-3 w-3" aria-hidden="true" />
                  </a>
                </div>
              )}

              {/* Personal Shortlist Notes */}
              <div className="border-t border-[var(--border-hairline)] pt-4">
                <label
                  htmlFor="personal-note"
                  className="block text-xs font-semibold text-[var(--text-muted)]"
                >
                  Catatan Pribadi Anda
                </label>
                <textarea
                  id="personal-note"
                  rows={2}
                  value={noteDraft}
                  onChange={(e) => setNoteDraft(e.target.value)}
                  placeholder="Mis. cek akreditasi prodi saat lulus atau skor TOEFL..."
                  className="mt-1.5 w-full rounded-xl border border-[var(--border-strong)] bg-white p-2.5 text-xs text-[var(--text-primary)]"
                />
                <div className="mt-3 flex gap-2">
                  <button
                    type="button"
                    onClick={() => void toggleShortlist(selected)}
                    className={`min-h-[42px] flex-1 rounded-full text-xs font-semibold transition ${
                      selected.is_shortlisted
                        ? "bg-[var(--accent-primary)] text-white"
                        : "bg-[var(--text-primary)] text-white"
                    }`}
                  >
                    {selected.is_shortlisted ? "Tersimpan di Shortlist" : "Simpan ke Shortlist"}
                  </button>
                  <button
                    type="button"
                    disabled={savingNote}
                    onClick={() => void savePersonalNote()}
                    className="min-h-[42px] rounded-full border border-[var(--border-strong)] bg-white px-4 text-xs font-semibold text-[var(--text-primary)]"
                  >
                    {savingNote ? "Menyimpan..." : "Simpan Catatan"}
                  </button>
                </div>
              </div>
            </div>
          )}
        </aside>
      </div>
    </div>
  );
}
