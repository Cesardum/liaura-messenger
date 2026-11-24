import { useEffect } from "react";

export interface AvatarLightboxData {
  displayName: string;
  personalMessage?: string;
  avatarUrl?: string;
  status?: "online" | "busy" | "away" | "offline";
}

const STATUS_BORDER: Record<string, string> = {
  online: "#22c55e",
  busy: "#ef4444",
  away: "#f59e0b",
  offline: "#94a3b8",
};

export function AvatarLightboxModal({
  data,
  onClose,
}: {
  data: AvatarLightboxData | null;
  onClose: () => void;
}) {
  useEffect(() => {
    if (!data) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") onClose();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [data, onClose]);

  if (!data) return null;

  const borderColor = STATUS_BORDER[data.status ?? "online"] ?? STATUS_BORDER.online;
  const initials = data.displayName
    .split(" ")
    .filter(Boolean)
    .slice(0, 2)
    .map((w) => w[0]?.toUpperCase() ?? "")
    .join("");

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label={`Foto de ${data.displayName}`}
      onClick={onClose}
      style={{
        position: "fixed",
        inset: 0,
        zIndex: 9999,
        backgroundColor: "rgba(10, 12, 22, 0.72)",
        backdropFilter: "blur(6px)",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        padding: "16px",
      }}
    >
      <div
        onClick={(e) => e.stopPropagation()}
        style={{
          position: "relative",
          background: "var(--glass-bg, rgba(30, 32, 48, 0.95))",
          border: "1px solid var(--glass-border, rgba(255, 255, 255, 0.14))",
          borderRadius: "16px",
          padding: "24px",
          maxWidth: "300px",
          width: "100%",
          textAlign: "center",
          boxShadow: "0 20px 50px rgba(0, 0, 0, 0.45)",
        }}
      >
        <button
          type="button"
          onClick={onClose}
          aria-label="Fechar visualização"
          style={{
            position: "absolute",
            top: "10px",
            right: "10px",
            width: "28px",
            height: "28px",
            borderRadius: "999px",
            border: "none",
            background: "rgba(255, 255, 255, 0.12)",
            color: "inherit",
            fontSize: "16px",
            lineHeight: 1,
            cursor: "pointer",
          }}
        >
          ×
        </button>

        <div
          style={{
            width: "220px",
            height: "220px",
            margin: "0 auto 14px",
            borderRadius: "16px",
            border: `3px solid ${borderColor}`,
            overflow: "hidden",
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            background: "rgba(124, 58, 237, 0.22)",
            fontSize: "52px",
            fontWeight: 700,
          }}
        >
          {data.avatarUrl ? (
            <img
              src={data.avatarUrl}
              alt={data.displayName}
              style={{ width: "100%", height: "100%", objectFit: "cover" }}
            />
          ) : (
            <span>{initials || "?"}</span>
          )}
        </div>

        <div style={{ fontSize: "16px", fontWeight: 700, marginBottom: "4px" }}>
          {data.displayName}
        </div>
        {data.personalMessage && (
          <div style={{ fontSize: "12px", opacity: 0.78, fontStyle: "italic" }}>
            {data.personalMessage}
          </div>
        )}
      </div>
    </div>
  );
}
