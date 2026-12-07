export function StatusBadge({
  status,
  label,
  tone,
}: {
  status?: string;
  label?: string;
  tone?: string;
}) {
  const text = (label ?? status ?? "").trim();
  const isOk =
    tone === "success" ||
    text === "Tercantum" ||
    text === "terverifikasi" ||
    text === "Lulus" ||
    text === "berjalan" ||
    text === "Berjalan";
  const isWarn =
    tone === "warning" ||
    text === "Padanan resmi" ||
    text === "Perlu konfirmasi" ||
    text === "Latihan pendukung" ||
    text === "akan_datang" ||
    text === "Akan datang";

  const cls = isOk
    ? "bg-[var(--status-ok-bg)] text-[var(--status-ok)]"
    : isWarn
      ? "bg-[var(--status-warn-bg)] text-[var(--status-warn)]"
      : "bg-[var(--status-no-bg)] text-[var(--status-no)]";

  const dotCls = isOk
    ? "bg-[var(--status-ok)]"
    : isWarn
      ? "bg-[var(--status-warn)]"
      : "bg-[#9ca3af]";

  return (
    <span
      className={`inline-flex w-fit items-center gap-1.5 whitespace-nowrap rounded-lg px-2.5 py-1 text-xs font-semibold ${cls}`}
    >
      <span className={`h-1.5 w-1.5 shrink-0 rounded-full ${dotCls}`} aria-hidden="true" />
      <span>{text}</span>
    </span>
  );
}
