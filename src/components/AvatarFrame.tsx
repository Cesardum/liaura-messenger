import { useState } from "react";
import { PRESENCE_META, type PresenceStatus } from "./PresenceBadge";

interface AvatarFrameProps {
  initials: string;
  size?: "sm" | "md" | "lg";
  status?: PresenceStatus;
  avatarUrl?: string | null;
  onClick?: () => void;
  title?: string;
}

const SIZES = {
  sm: { box: 32, font: 11, radius: 9 },
  md: { box: 40, font: 14, radius: 10 },
  lg: { box: 48, font: 16, radius: 12 },
};

export function AvatarFrame({
  initials,
  size = "md",
  status = "online",
  avatarUrl,
  onClick,
  title,
}: AvatarFrameProps) {
  const [hovered, setHovered] = useState(false);
  const dim = SIZES[size];
  const ringColor = PRESENCE_META[status].color;

  return (
    <div
      role={onClick ? "button" : undefined}
      tabIndex={onClick ? 0 : undefined}
      title={title}
      onClick={onClick}
      onKeyDown={(e) => {
        if (onClick && (e.key === "Enter" || e.key === " ")) {
          e.preventDefault();
          onClick();
        }
      }}
      onMouseEnter={() => setHovered(true)}
      onMouseLeave={() => setHovered(false)}
      style={{
        position: "relative",
        width: dim.box,
        height: dim.box,
        minWidth: dim.box,
        borderRadius: dim.radius,
        background: "linear-gradient(135deg, var(--purple-primary), #4c1d95)",
        border: `2px solid ${ringColor}`,
        boxShadow: "0 0 0 1px var(--border-subtle)",
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        fontWeight: 700,
        color: "var(--gold-accent)",
        fontSize: dim.font,
        overflow: "hidden",
        cursor: onClick ? "pointer" : "default",
      }}
    >
      {avatarUrl ? (
        <img
          src={avatarUrl}
          alt={initials}
          style={{ width: "100%", height: "100%", objectFit: "cover" }}
        />
      ) : (
        initials.slice(0, 2).toUpperCase()
      )}
      {onClick && hovered && (
        <span
          style={{
            position: "absolute",
            inset: 0,
            background: "rgba(11, 11, 16, 0.65)",
            display: "flex",
            alignItems: "center",
            justifyContent: "center",
            fontSize: "14px",
          }}
        >
          📷
        </span>
      )}
    </div>
  );
}
