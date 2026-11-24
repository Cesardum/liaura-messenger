interface SectionHeaderProps {
  title: string;
  count?: number;
  expanded: boolean;
  onToggle: () => void;
}

export function SectionHeader({ title, count, expanded, onToggle }: SectionHeaderProps) {
  return (
    <button
      type="button"
      onClick={onToggle}
      style={{
        display: "flex",
        alignItems: "center",
        justifyContent: "space-between",
        width: "100%",
        background: "transparent",
        border: "none",
        color: "var(--gold-accent)",
        fontSize: "11px",
        fontWeight: 700,
        textTransform: "uppercase",
        letterSpacing: "0.5px",
        cursor: "pointer",
        padding: "2px 0",
      }}
    >
      <span>
        {expanded ? "▾" : "▸"} {title}
      </span>
      {typeof count === "number" && (
        <span style={{ color: "var(--text-secondary)", fontWeight: 500 }}>({count})</span>
      )}
    </button>
  );
}
