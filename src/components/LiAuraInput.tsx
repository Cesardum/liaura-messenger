import type { InputHTMLAttributes } from "react";

type LiAuraInputProps = InputHTMLAttributes<HTMLInputElement>;

export function LiAuraInput({ className = "", ...rest }: LiAuraInputProps) {
  return <input className={`liaura-input ${className}`.trim()} {...rest} />;
}
