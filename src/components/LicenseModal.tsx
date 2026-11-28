import { useState } from "react";
import { invoke } from "@tauri-apps/api/core";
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
  const [success, setSuccess] = useState("");
  const current = getStoredLicense();

  if (!open) return null;

  async function handleActivate() {
    if (!keyInput.trim()) {
      setError("Digite uma chave válida no formato LIA-XXXX-XXXX-XXXX.");
      return;
    }
    setLoading(true);
    setError("");
    setSuccess("");
    const res = await activateLicenseKey(keyInput);
    setLoading(false);
    if (!res.ok) {
      setError(res.error || "Falha ao ativar licença.");
      return;
    }
    setSuccess("Licença Pro ativada com sucesso!");
    onActivated();
    setTimeout(() => onClose(), 1000);
  }

  function handleOpenPurchase() {
    invoke("open_external_url", { url: "https://liaura.serviupedidos.com.br" }).catch(() => {
      window.open("https://liaura.serviupedidos.com.br", "_blank", "noopener,noreferrer");
    });
  }

  return (
    <div style={{
      position: "fixed", inset: 0, background: "rgba(0,0,0,0.65)",
      display: "flex", alignItems: "center", justifyContent: "center", zIndex: 9999
    }}>
      <div style={{
        background: "#111827", color: "#f8fafc", border: "1px solid #334155",
        borderRadius: 12, padding: 24, width: "100%", maxWidth: 440
      }}>
        <h3 style={{ margin: 0, fontSize: 18, fontWeight: 700 }}>LiAura Messenger Pro</h3>
        {reason && <p style={{ color: "#fbbf24", fontSize: 13, marginTop: 8 }}>{reason}</p>}

        <div style={{
          marginTop: 12, padding: 12, borderRadius: 8,
          background: "#0f172a", border: "1px solid #1e293b", fontSize: 12, lineHeight: 1.5
        }}>
          <div><strong>Plano Free (Grátis):</strong> Chat P2P criptografado com até 3 contatos.</div>
          <div style={{ marginTop: 4 }}>
            <strong>Plano Pro:</strong> Contatos ilimitados, grupos, envio de arquivos e notas de voz
            <div style={{ color: "#38bdf8", marginTop: 2 }}>
              Mensal: R$ 39,90 + 15 LIA | Anual: R$ 149,90 + 50 LIA via liaura.serviupedidos.com.br
            </div>
          </div>
          {current && (
            <div style={{ color: "#34d399", marginTop: 6 }}>
              Licença ativa ({current.plan}) válida até {new Date(current.expiresAt).toLocaleDateString("pt-BR")}.
            </div>
          )}
        </div>

        <input
          type="text"
          value={keyInput}
          onChange={(e) => { setKeyInput(e.target.value); setError(""); }}
          placeholder="LIA-XXXX-XXXX-XXXX"
          style={{
            width: "100%", marginTop: 12, padding: "10px 12px", borderRadius: 8,
            border: "1px solid #475569", background: "#0f172a", color: "#fff",
            fontFamily: "monospace", fontSize: 14, boxSizing: "border-box"
          }}
        />
        {error && <p style={{ color: "#f87171", fontSize: 12, marginTop: 6 }}>{error}</p>}
        {success && <p style={{ color: "#34d399", fontSize: 12, marginTop: 6, fontWeight: 600 }}>{success}</p>}

        <div style={{ display: "flex", gap: 8, marginTop: 16 }}>
          <button
            type="button"
            disabled={loading}
            onClick={handleActivate}
            style={{
              flex: 1, padding: "10px 12px", borderRadius: 8, border: "none",
              background: "#10b981", color: "#022c22", fontWeight: 700, cursor: "pointer"
            }}
          >
            {loading ? "Validando chave..." : "Ativar Licença"}
          </button>
          <button
            type="button"
            onClick={handleOpenPurchase}
            style={{
              flex: 1, padding: "10px 12px", borderRadius: 8, border: "none",
              background: "#0284c7", color: "#fff", fontWeight: 600, cursor: "pointer", fontSize: 13
            }}
          >
            Adquirir Licença Pro (Pix + LIA)
          </button>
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
