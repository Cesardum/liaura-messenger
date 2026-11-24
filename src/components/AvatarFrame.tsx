import { PRESENCE_META, type PresenceStatus } from "./PresenceBadge";

interface AvatarFrameProps {
  initials: string;
  size?: "sm" | "md" | "lg";
  status?: PresenceStatus;
}

const SIZES = {
  sm: { box: 32, font: 11, radius: 9 },
  md: { box: 40, font: 14, radius: 10 },
  lg: { box: 48, font: 16, radius: 12 },
};

export function AvatarFrame({ initials, size = "md", status = "online" }: AvatarFrameProps) {
  const dim = SIZES[size];
  const ringColor = PRESENCE_META[status].color;

  return (
    <div
      style={{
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
      }}
    >
      {initials.slice(0, 2).toUpperCase()}
    </div>
  );
}
