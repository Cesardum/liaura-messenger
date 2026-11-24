import { useEffect, useState, type FormEvent } from "react";
import { StatusBadge } from "../components/StatusBadge";
import {
  closeCurrentWindow,
  fetchP2pMessages,
  sendP2pMessage,
  subscribeMessageDelivered,
  subscribeMessageReceived,
  type StoredMessage,
} from "../services/tauriBridge";

interface SecondaryWindowProps {
  windowLabel: string;
}

export function SecondaryWindow({ windowLabel }: SecondaryWindowProps) {
  const targetPeerId = windowLabel.replace(/^chat-/, "");
  const [messages, setMessages] = useState<StoredMessage[]>([]);
  const [draft, setDraft] = useState("");
  const [statusText, setStatusText] = useState("");

  useEffect(() => {
    let active = true;
    fetchP2pMessages(targetPeerId)
      .then((list) => {
        if (active) setMessages(list);
      })
      .catch(() => {});

    const unlisteners: Array<() => void> = [];
    subscribeMessageReceived((msg) => {
      if (!active || msg.peer_id !== targetPeerId) return;
      setMessages((prev) => [...prev, msg]);
    }).then((fn) => unlisteners.push(fn));

    subscribeMessageDelivered((ack) => {
      if (!active) return;
      setMessages((prev) =>
        prev.map((m) => (m.message_id === ack.message_id ? { ...m, delivered: true } : m))
      );
    }).then((fn) => unlisteners.push(fn));

    return () => {
      active = false;
      unlisteners.forEach((fn) => fn());
    };
  }, [targetPeerId]);

  const handleSend = async (e: FormEvent) => {
    e.preventDefault();
    if (!draft.trim()) return;
    const text = draft.trim();
    setDraft("");
    try {
      const ack = await sendP2pMessage(targetPeerId, text);
      setStatusText(ack.accepted ? "Entregue (ACK Noise)" : `Rejeitada: ${ack.reason ?? ""}`);
      const updated = await fetchP2pMessages(targetPeerId);
      setMessages(updated);
    } catch (err) {
      setStatusText(`Falha no envio: ${String(err)}`);
    }
  };

  return (
    <main className="app-shell">
      <header className="brand-header">
        <div className="brand-title">
          <div className="brand-avatar">LA</div>
          <div>
            <div className="brand-name">Conversa P2P</div>
            <div className="brand-subtitle">Par: {targetPeerId.slice(0, 16)}...</div>
          </div>
        </div>
        <StatusBadge label="Noise P2P" />
      </header>

      <section className="card" style={{ flex: 1, minHeight: 0 }}>
        <div className="card-title">Mensagens ({messages.length})</div>
        <ul className="peer-list" style={{ flex: 1 }}>
          {messages.map((m) => (
            <li key={m.message_id} className="peer-item">
              <div>
                <div className="meta-value" style={{ fontSize: "12px" }}>
                  {m.direction === "out" ? "Você" : "Par"}: {m.content}
                </div>
                <div className="brand-subtitle">
                  {m.direction === "out"
                    ? m.delivered
                      ? "✓ Entregue (ACK)"
                      : "Enviando..."
                    : "Recebida"}
                </div>
              </div>
            </li>
          ))}
        </ul>
        <form className="manual-form" onSubmit={(e) => void handleSend(e)}>
          <input
            type="text"
            className="text-input"
            placeholder="Digite sua mensagem P2P..."
            value={draft}
            onChange={(e) => setDraft(e.target.value)}
          />
          <button type="submit" className="btn-primary">
            Enviar
          </button>
        </form>
        {statusText && <div className="brand-subtitle">{statusText}</div>}
        <button
          type="button"
          className="btn-secondary"
          onClick={() => void closeCurrentWindow()}
        >
          Fechar janela
        </button>
      </section>
    </main>
  );
}
