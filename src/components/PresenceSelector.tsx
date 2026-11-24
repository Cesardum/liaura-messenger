import { PRESENCE_META, type PresenceStatus } from "./PresenceBadge";

interface PresenceSelectorProps {
  value: PresenceStatus;
  onChange: (next: PresenceStatus) => void;
}

const SELECTABLE: PresenceStatus[] = ["online", "busy", "away", "invisible"];

export function PresenceSelector({ value, onChange }: PresenceSelectorProps) {
  return (
    <select
      aria-label="Disponibilidade"
      value={value}
      onChange={(e) => onChange(e.target.value as PresenceStatus)}
      style={{
        background: "var(--bg-elevated)",
        color: "var(--text-primary)",
        border: "1px solid var(--border-subtle)",
        borderRadius: "6px",
        padding: "2px 6px",
        fontSize: "11px",
        outline: "none",
        cursor: "pointer",
      }}
    >
      {SELECTABLE.map((st) => (
        <option key={st} value={st}>
          {PRESENCE_META[st].label}
        </option>
      ))}
    </select>
  );
}
