import type { CSSProperties, ReactNode } from "react";

interface GlassCardProps {
  accent?: boolean;
  style?: CSSProperties;
  children: ReactNode;
}

export function GlassCard({ accent = false, style, children }: GlassCardProps) {
  return (
    <section
      className={`glass-card ${accent ? "glass-card--accent" : ""}`.trim()}
      style={style}
    >
      {children}
    </section>
  );
}
