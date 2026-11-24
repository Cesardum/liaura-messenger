import { useEffect, useRef, useState } from "react";
import { PRESENCE_META, type PresenceStatus } from "./PresenceBadge";

interface PresenceSelectorProps {
  value: PresenceStatus;
  onChange: (next: PresenceStatus) => void;
}

const SELECTABLE: PresenceStatus[] = ["online", "busy", "away", "invisible"];

export function PresenceSelector({ value, onChange }: PresenceSelectorProps) {
  const [open, setOpen] = useState(false);
  const containerRef = useRef<HTMLDivElement | null>(null);
  const current = PRESENCE_META[value] ?? PRESENCE_META.online;

  useEffect(() => {
    if (!open) return;
    const handleOutside = (e: MouseEvent) => {
      if (containerRef.current && !containerRef.current.contains(e.target as Node)) {
        setOpen(false);
      }
    };
    const handleEsc = (e: KeyboardEvent) => {
      if (e.key === "Escape") setOpen(false);
    };
    document.addEventListener("mousedown", handleOutside);
    document.addEventListener("keydown", handleEsc);
    return () => {
      document.removeEventListener("mousedown", handleOutside);
      document.removeEventListener("keydown", handleEsc);
    };
  }, [open]);

  return (
    <div ref={containerRef} style={{ position: "relative" }}>
      <button
        type="button"
        aria-label="Disponibilidade"
        aria-expanded={open}
        onClick={() => setOpen((v) => !v)}
        style={{
          display: "inline-flex",
          alignItems: "center",
          gap: "6px",
          background: "#12121A",
          color: "#F8FAFC",
          border: "1px solid #D4AF37",
          borderRadius: "7px",
          padding: "3px 8px",
          fontSize: "11px",
          fontWeight: 600,
          cursor: "pointer",
          whiteSpace: "nowrap",
        }}
      >
        <span
          style={{
            width: "7px",
            height: "7px",
            borderRadius: "50%",
            background: current.color,
          }}
        />
        <span>{current.label}</span>
        <span style={{ fontSize: "9px", color: "#D4AF37" }}>▾</span>
      </button>

      {open && (
        <div
          role="listbox"
          style={{
            position: "absolute",
            top: "calc(100% + 4px)",
            right: 0,
            zIndex: 9999,
            minWidth: "120px",
            background: "#12121A",
            border: "1px solid #D4AF37",
            borderRadius: "8px",
            padding: "4px",
            boxShadow: "0 8px 24px rgba(0, 0, 0, 0.55)",
            display: "flex",
            flexDirection: "column",
            gap: "2px",
          }}
        >
          {SELECTABLE.map((st) => {
            const meta = PRESENCE_META[st];
            const active = st === value;
            return (
              <button
                key={st}
                type="button"
                role="option"
                aria-selected={active}
                onClick={() => {
                  onChange(st);
                  setOpen(false);
                }}
                style={{
                  display: "flex",
                  alignItems: "center",
                  gap: "7px",
                  width: "100%",
                  background: active ? "rgba(124, 58, 237, 0.25)" : "transparent",
                  color: "#F8FAFC",
                  border: "none",
                  borderRadius: "6px",
                  padding: "5px 8px",
                  fontSize: "11px",
                  textAlign: "left",
                  cursor: "pointer",
                }}
              >
                <span
                  style={{
                    width: "7px",
                    height: "7px",
                    borderRadius: "50%",
                    background: meta.color,
                  }}
                />
                <span>{meta.label}</span>
              </button>
            );
          })}
        </div>
      )}
    </div>
  );
}
