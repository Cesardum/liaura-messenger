import { PresenceBadge } from "./PresenceBadge";

interface BrandHeaderProps {
  subtitle: string;
  statusLabel?: string;
  onCopyId?: () => void;
}

export function BrandHeader({
  subtitle,
  statusLabel = "LAN Ativo",
  onCopyId,
}: BrandHeaderProps) {
  return (
    <header className="brand-header">
      <div className="brand-title">
        <svg
          width="28"
          height="28"
          viewBox="0 0 32 32"
          fill="none"
          aria-hidden="true"
        >
          <rect x="2" y="2" width="28" height="28" rx="8" fill="#13131C" stroke="#D4AF37" strokeWidth="2" />
          <path d="M10 10V22H22" stroke="#7C3AED" strokeWidth="3" strokeLinecap="round" strokeLinejoin="round" />
          <circle cx="21" cy="11" r="3" fill="#D4AF37" />
        </svg>
        <div>
          <div className="brand-name">LiAura Messenger</div>
          <button
            type="button"
            onClick={onCopyId}
            title="Copiar identificador"
            style={{
              background: "transparent",
              border: "none",
              padding: 0,
              cursor: onCopyId ? "pointer" : "default",
              textAlign: "left",
            }}
          >
            <div className="brand-subtitle">{subtitle}</div>
          </button>
        </div>
      </div>
      <PresenceBadge status="online" label={statusLabel} />
    </header>
  );
}
