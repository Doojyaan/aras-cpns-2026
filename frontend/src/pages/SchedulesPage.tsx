import { useEffect, useState } from "react";
import { CheckSquare, ExternalLink, ShieldAlert, Square } from "lucide-react";
import {
  api,
  ChecklistItem,
  ScheduleEventItem,
  SourceItem,
} from "../lib/api";
import { StatusBadge } from "../components/StatusBadge";

export function SchedulesPage() {
  const [schedules, setSchedules] = useState<ScheduleEventItem[]>([]);
  const [checklists, setChecklists] = useState<ChecklistItem[]>([]);
  const [sources, setSources] = useState<SourceItem[]>([]);
  const [activeTab, setActiveTab] = useState<"jadwal" | "checklist" | "sumber">(
    "jadwal",
  );
  const [loading, setLoading] = useState(true);

  useEffect(() => {
    async function load() {
      setLoading(true);
      try {
        const [sch, chk, src] = await Promise.all([
          api.schedules(),
          api.checklists(),
          api.sources(),
        ]);
        setSchedules(sch);
        setChecklists(chk);
        setSources(src);
      } finally {
        setLoading(false);
      }
    }
    void load();
  }, []);

  async function handleToggle(item: ChecklistItem) {
    const next = !item.is_checked;
    setChecklists((prev) =>
      prev.map((c) =>
        c.item_key === item.item_key ? { ...c, is_checked: next } : c,
      ),
    );
    try {
      const updated = await api.toggleChecklist(item.item_key, next);
      setChecklists((prev) =>
        prev.map((c) => (c.item_key === updated.item_key ? updated : c)),
      );
    } catch {
      setChecklists((prev) =>
        prev.map((c) =>
          c.item_key === item.item_key ? { ...c, is_checked: !next } : c,
        ),
      );
    }
  }

  const completed = checklists.filter((c) => c.is_checked).length;

  return (
    <div className="space-y-6">
      <header className="space-y-2 border-b border-[var(--border-hairline)] pb-5">
        <h1 className="text-2xl font-bold tracking-tight text-[var(--text-primary)]">
          Jadwal Resmi, Checklist Dokumen &amp; Audit Sumber
        </h1>
        <p className="measure-prose text-sm text-[var(--text-secondary)]">
          Seluruh tanggal mengacu pada Tahun Anggaran 2026 (pelaksanaan kalender
          2026–2027) dalam zona waktu <code>Asia/Jakarta</code> (WIB).
          Pendaftaran dilakukan mandiri di{" "}
          <a
            href="https://sscasn.bkn.go.id/"
            target="_blank"
            rel="noreferrer"
            className="font-semibold text-[var(--accent-primary)] underline underline-offset-2"
          >
            sscasn.bkn.go.id
          </a>
          .
        </p>

        <div className="flex flex-wrap gap-2 pt-2" role="tablist">
          {[
            { id: "jadwal", label: `Jadwal Seleksi (${schedules.length})` },
            {
              id: "checklist",
              label: `Checklist Pribadi (${completed}/${checklists.length})`,
            },
            { id: "sumber", label: `Audit Sumber (${sources.length})` },
          ].map((tab) => (
            <button
              key={tab.id}
              type="button"
              role="tab"
              aria-selected={activeTab === tab.id}
              onClick={() =>
                setActiveTab(tab.id as "jadwal" | "checklist" | "sumber")
              }
              className={`min-h-[44px] rounded-lg border px-4 text-xs font-semibold transition-colors ${
                activeTab === tab.id
                  ? "border-[var(--accent-primary)] bg-[var(--accent-primary)] text-white"
                  : "border-[var(--border-hairline)] bg-[var(--bg-surface)] text-[var(--text-primary)] hover:bg-[var(--bg-subtle)]"
              }`}
            >
              {tab.label}
            </button>
          ))}
        </div>
      </header>

      {loading ? (
        <div className="h-48 animate-pulse rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-subtle)]" />
      ) : activeTab === "jadwal" ? (
        <div className="divide-y divide-[var(--border-hairline)] rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)]">
          {schedules.map((ev) => (
            <div
              key={ev.event_id}
              className="flex flex-col gap-2 p-4 sm:flex-row sm:items-start sm:justify-between"
            >
              <div className="space-y-1">
                <div className="flex flex-wrap items-center gap-2">
                  <StatusBadge
                    label={
                      ev.phase_state === "berjalan"
                        ? "Sedang Berjalan"
                        : ev.phase_state === "selesai"
                          ? "Selesai"
                          : "Akan Datang"
                    }
                    tone={
                      ev.phase_state === "berjalan"
                        ? "warn"
                        : ev.phase_state === "selesai"
                          ? "neutral"
                          : "info"
                    }
                  />
                  <span className="text-xs font-semibold text-[var(--text-secondary)]">
                    {ev.agency_code ?? "Nasional"} · TA {ev.fiscal_year}{" "}
                    (Kalender {ev.calendar_year_label})
                  </span>
                </div>
                <h2 className="text-sm font-bold text-[var(--text-primary)]">
                  {ev.stage_name}
                </h2>
                <p className="tabular-nums text-xs font-medium text-[var(--text-primary)]">
                  {ev.date_range_label} · Batas: {ev.close_label}
                </p>
                {ev.notes && (
                  <p className="text-xs text-[var(--text-secondary)]">
                    {ev.notes}
                  </p>
                )}
              </div>

              <div className="shrink-0 text-left sm:text-right">
                {ev.days_until_end >= 0 && (
                  <p className="tabular-nums text-xs font-bold text-[var(--accent-primary)]">
                    {ev.phase_state === "berjalan"
                      ? `Tutup H-${ev.days_until_end}`
                      : `Mulai H-${Math.max(ev.days_until_start, 0)}`}
                  </p>
                )}
                <a
                  href={ev.source_url}
                  target="_blank"
                  rel="noreferrer"
                  className="mt-1 inline-flex min-h-[44px] items-center gap-1 text-xs font-semibold text-[var(--accent-primary)] underline underline-offset-2"
                >
                  <span>{ev.source_id}</span>
                  <ExternalLink className="h-3.5 w-3.5" aria-hidden="true" />
                </a>
              </div>
            </div>
          ))}
        </div>
      ) : activeTab === "checklist" ? (
        <div className="space-y-4">
          <div className="flex items-start gap-3 rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-subtle)] p-4 text-xs text-[var(--text-secondary)]">
            <ShieldAlert
              className="mt-0.5 h-4 w-4 shrink-0 text-[var(--accent-primary)]"
              aria-hidden="true"
            />
            <p>
              <strong>Privasi terjaga:</strong> Checklist ini hanya menyimpan
              tanda centang persiapan milik akun Anda. Jangan unggah ijazah/KTP
              atau memasukkan NIK di aplikasi ini; seluruh pengunggahan dokumen
              hanya dilakukan di portal resmi{" "}
              <a
                href="https://sscasn.bkn.go.id/"
                target="_blank"
                rel="noreferrer"
                className="font-semibold text-[var(--accent-primary)] underline"
              >
                SSCASN BKN
              </a>
              .
            </p>
          </div>

          <div className="divide-y divide-[var(--border-hairline)] rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)]">
            {checklists.map((item) => (
              <button
                key={item.item_key}
                type="button"
                role="checkbox"
                aria-checked={item.is_checked}
                onClick={() => void handleToggle(item)}
                className="flex min-h-[56px] w-full items-start gap-3 p-4 text-left transition-colors hover:bg-[var(--bg-canvas)]"
              >
                {item.is_checked ? (
                  <CheckSquare
                    className="mt-0.5 h-5 w-5 shrink-0 text-[var(--accent-primary)]"
                    aria-hidden="true"
                  />
                ) : (
                  <Square
                    className="mt-0.5 h-5 w-5 shrink-0 text-[var(--text-secondary)]"
                    aria-hidden="true"
                  />
                )}
                <div className="space-y-1">
                  <span className="inline-block rounded bg-[var(--bg-subtle)] px-2 py-0.5 text-[11px] font-semibold text-[var(--text-secondary)]">
                    {item.category}
                  </span>
                  <p
                    className={`text-sm ${
                      item.is_checked
                        ? "text-[var(--text-secondary)] line-through"
                        : "font-medium text-[var(--text-primary)]"
                    }`}
                  >
                    {item.label}
                  </p>
                </div>
              </button>
            ))}
          </div>
        </div>
      ) : (
        <div className="divide-y divide-[var(--border-hairline)] rounded-xl border border-[var(--border-hairline)] bg-[var(--bg-surface)]">
          {sources.map((s) => (
            <div key={s.source_id} className="space-y-1.5 p-4 text-xs">
              <div className="flex flex-wrap items-center justify-between gap-2">
                <div className="flex flex-wrap items-center gap-2">
                  <code className="rounded bg-[var(--bg-subtle)] px-2 py-0.5 font-semibold text-[var(--text-primary)]">
                    {s.source_id}
                  </code>
                  <StatusBadge
                    label={s.status}
                    tone={
                      s.status === "terverifikasi"
                        ? "verified"
                        : s.status === "perlu konfirmasi" ||
                            s.status === "akses terbatas"
                          ? "warn"
                          : "info"
                    }
                  />
                </div>
                <span className="text-[var(--text-secondary)]">{s.issuer}</span>
              </div>
              <p className="text-sm font-bold text-[var(--text-primary)]">
                {s.title}
              </p>
              <p className="text-[var(--text-secondary)]">
                {s.doc_number} · {s.scope}
              </p>
              {s.notes && (
                <p className="italic text-[var(--text-secondary)]">
                  Catatan: {s.notes}
                </p>
              )}
              <a
                href={s.url}
                target="_blank"
                rel="noreferrer"
                className="inline-flex min-h-[44px] items-center gap-1 font-semibold text-[var(--accent-primary)] underline underline-offset-2"
              >
                <span>Buka Dokumen / Portal</span>
                <ExternalLink className="h-3.5 w-3.5" aria-hidden="true" />
              </a>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
