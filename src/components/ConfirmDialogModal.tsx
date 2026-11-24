import { useEffect } from "react";
import { LiAuraButton } from "./LiAuraButton";

export interface ConfirmDialogProps {
  open: boolean;
  title: string;
  description: string;
  confirmLabel?: string;
  cancelLabel?: string;
  onConfirm: () => void;
  onCancel: () => void;
}

export function ConfirmDialogModal({
  open,
  title,
  description,
  confirmLabel = "Confirmar",
  cancelLabel = "Cancelar",
  onConfirm,
  onCancel,
}: ConfirmDialogProps) {
  useEffect(() => {
    if (!open) return;
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === "Escape") onCancel();
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, [open, onCancel]);

  if (!open) return null;

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label={title}
      onClick={onCancel}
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
          background: "var(--glass-bg, rgba(30, 32, 48, 0.96))",
          border: "1px solid rgba(139, 92, 246, 0.45)",
          borderRadius: "14px",
          padding: "20px",
          maxWidth: "320px",
          width: "100%",
          textAlign: "center",
          boxShadow: "0 18px 44px rgba(0, 0, 0, 0.45)",
        }}
      >
        <div style={{ fontSize: "15px", fontWeight: 700, marginBottom: "8px" }}>{title}</div>
        <div style={{ fontSize: "12px", opacity: 0.85, marginBottom: "18px", lineHeight: 1.45 }}>
          {description}
        </div>
        <div style={{ display: "flex", justifyContent: "center", gap: "10px" }}>
          <LiAuraButton variant="secondary" size="sm" onClick={onCancel}>
            {cancelLabel}
          </LiAuraButton>
          <LiAuraButton variant="primary" size="sm" onClick={onConfirm}>
            {confirmLabel}
          </LiAuraButton>
        </div>
      </div>
    </div>
  );
}
