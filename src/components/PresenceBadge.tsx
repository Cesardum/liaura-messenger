export type PresenceStatus = "online" | "busy" | "away" | "invisible" | "offline";

export const PRESENCE_META: Record<PresenceStatus, { label: string; color: string }> = {
  online: { label: "Online", color: "var(--status-online)" },
  busy: { label: "Ocupado", color: "var(--status-busy)" },
  away: { label: "Ausente", color: "var(--status-away)" },
  invisible: { label: "Invisível", color: "var(--status-invisible)" },
  offline: { label: "Offline", color: "var(--status-offline)" },
};

interface PresenceBadgeProps {
  status?: PresenceStatus;
  label?: string;
}

export function PresenceBadge({ status = "online", label }: PresenceBadgeProps) {
  const meta = PRESENCE_META[status];
  return (
    <span
      style={{
        display: "inline-flex",
        alignItems: "center",
        gap: "5px",
        fontSize: "11px",
        color: "var(--text-primary)",
        background: "var(--bg-elevated)",
        border: "1px solid var(--border-soft)",
        padding: "3px 8px",
        borderRadius: "999px",
        whiteSpace: "nowrap",
      }}
    >
      <span
        style={{
          width: "7px",
          height: "7px",
          borderRadius: "50%",
          background: meta.color,
        }}
      />
      {label ?? meta.label}
    </span>
  );
}
