import { useState } from "react";
import { activateLicenseKey, getStoredLicense } from "../services/licenseService";

interface LicenseModalProps {
  open: boolean;
  reason?: string;
  onClose: () => void;
  onActivated: () => void;
}

export function LicenseModal({ open, reason, onClose, onActivated }: LicenseModalProps) {
  const [keyInput, setKeyInput] = useState("");
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState("");
  const current = getStoredLicense();

  if (!open) return null;

  async function handleActivate() {
    setLoading(true);
    setError("");
    const res = await activateLicenseKey(keyInput);
    setLoading(false);
    if (!res.ok) {
      setError(res.error || "Falha ao ativar licença.");
      return;
    }
    onActivated();
    onClose();
  }

  return (
    <div style={{
      position: "fixed", inset: 0, background: "rgba(0,0,0,0.65)",
      display: "flex", alignItems: "center", justifyContent: "center", zIndex: 9999
    }}>
      <div style={{
        background: "#111827", color: "#f8fafc", border: "1px solid #334155",
        borderRadius: 12, padding: 24, width: "100%", maxWidth: 420
      }}>
        <h3 style={{ margin: 0, fontSize: 18, fontWeight: 700 }}>LiAura Messenger Pro</h3>
        {reason && <p style={{ color: "#fbbf24", fontSize: 13, marginTop: 8 }}>{reason}</p>}
        <p style={{ color: "#94a3b8", fontSize: 13, marginTop: 8 }}>
          {current
            ? `Licença ativa (${current.plan}) válida até ${new Date(current.expiresAt).toLocaleDateString("pt-BR")}.`
            : "Plano Free: máximo de 3 contatos; grupos, arquivos e notas de voz bloqueados."}
        </p>

        <input
          type="text"
          value={keyInput}
          onChange={(e) => setKeyInput(e.target.value)}
          placeholder="LIA-XXXX-XXXX-XXXX"
          style={{
            width: "100%", marginTop: 12, padding: "10px 12px", borderRadius: 8,
            border: "1px solid #475569", background: "#0f172a", color: "#fff",
            fontFamily: "monospace", fontSize: 14, boxSizing: "border-box"
          }}
        />
        {error && <p style={{ color: "#f87171", fontSize: 12, marginTop: 6 }}>{error}</p>}

        <div style={{ display: "flex", gap: 8, marginTop: 16 }}>
          <button
            type="button"
            disabled={loading || !keyInput.trim()}
            onClick={handleActivate}
            style={{
              flex: 1, padding: "10px 12px", borderRadius: 8, border: "none",
              background: "#10b981", color: "#022c22", fontWeight: 700, cursor: "pointer"
            }}
          >
            {loading ? "Verificando..." : "Ativar Licença"}
          </button>
          <a
            href="https://liaura.serviupedidos.com.br"
            target="_blank"
            rel="noreferrer"
            style={{
              flex: 1, padding: "10px 12px", borderRadius: 8, textAlign: "center",
              background: "#0284c7", color: "#fff", fontWeight: 600, textDecoration: "none", fontSize: 13
            }}
          >
            Adquirir Licença Pro (Pix + LIA)
          </a>
        </div>

        <button
          type="button"
          onClick={onClose}
          style={{
            width: "100%", marginTop: 10, padding: "8px", borderRadius: 8,
            border: "1px solid #334155", background: "transparent", color: "#94a3b8", cursor: "pointer"
          }}
        >
          Fechar
        </button>
      </div>
    </div>
  );
}
