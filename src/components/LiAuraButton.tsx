import type { ButtonHTMLAttributes, ReactNode } from "react";

interface LiAuraButtonProps extends ButtonHTMLAttributes<HTMLButtonElement> {
  variant?: "primary" | "secondary" | "ghost" | "danger";
  size?: "sm" | "md";
  children: ReactNode;
}

export function LiAuraButton({
  variant = "primary",
  size = "md",
  className = "",
  children,
  ...rest
}: LiAuraButtonProps) {
  return (
    <button
      type={rest.type ?? "button"}
      className={`liaura-btn liaura-btn--${variant} liaura-btn--${size} ${className}`.trim()}
      {...rest}
    >
      {children}
    </button>
  );
}
