import { useEffect, useRef, useState, type FormEvent, type KeyboardEvent } from "react";
import {
  AvatarFrame,
  GlassCard,
  LiAuraButton,
  PresenceBadge,
} from "../components";
import {
  closeCurrentWindow,
  fetchLocalProfile,
  fetchP2pMessages,
  sendP2pMessage,
  subscribeMessageDelivered,
  subscribeMessageReceived,
  type StoredMessage,
} from "../services/tauriBridge";

interface SecondaryWindowProps {
  windowLabel: string;
}

const MAX_BYTES = 16384;

function formatTime(ms: number): string {
  if (!ms) return "";
  const d = new Date(ms);
  return d.toLocaleTimeString("pt-BR", { hour: "2-digit", minute: "2-digit" });
}

export function SecondaryWindow({ windowLabel }: SecondaryWindowProps) {
  const targetPeerId = windowLabel.replace(/^chat-/, "");
  const [messages, setMessages] = useState<StoredMessage[]>([]);
  const [localName, setLocalName] = useState("Você");
  const [draft, setDraft] = useState("");
  const [statusText, setStatusText] = useState("Canal criptografado Noise ativo");
  const [hiddenBeforeMs, setHiddenBeforeMs] = useState(0);
  const bottomRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    let active = true;
    Promise.all([fetchP2pMessages(targetPeerId), fetchLocalProfile()])
      .then(([list, profile]) => {
        if (!active) return;
        setMessages(list);
        setLocalName(profile.display_name || "Você");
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

  useEffect(() => {
    bottomRef.current?.scrollIntoView({ behavior: "smooth" });
  }, [messages.length]);

  const submitMessage = async () => {
    const text = draft.trim();
    if (!text || text.length > MAX_BYTES) return;
    setDraft("");
    try {
      const ack = await sendP2pMessage(targetPeerId, text);
      setStatusText(
        ack.accepted
          ? "✓✓ Entregue via Noise"
          : `Rejeitada: ${ack.reason ?? "Erro desconhecido"}`
      );
      const updated = await fetchP2pMessages(targetPeerId);
      setMessages(updated);
    } catch (err) {
      setStatusText(`Par inacessível: ${String(err)}`);
    }
  };

  const handleSubmit = (e: FormEvent) => {
    e.preventDefault();
    void submitMessage();
  };

  const handleKeyDown = (e: KeyboardEvent<HTMLTextAreaElement>) => {
    if (e.key === "Enter" && !e.shiftKey) {
      e.preventDefault();
      void submitMessage();
    }
  };

  const visibleMessages = messages.filter((m) => m.timestamp_ms >= hiddenBeforeMs);

  return (
    <main className="app-shell">
      {/* Cabeçalho MSN Clássico Modernizado */}
      <header className="brand-header">
        <div className="brand-title">
          <AvatarFrame initials={targetPeerId} size="md" status="online" />
          <div>
            <div className="brand-name">Conversa P2P</div>
            <div className="brand-subtitle">Par: {targetPeerId.slice(0, 18)}...</div>
          </div>
        </div>
        <div style={{ display: "flex", alignItems: "center", gap: "6px" }}>
          <PresenceBadge status="online" label="Noise" />
          <LiAuraButton
            variant="ghost"
            size="sm"
            title="Copiar PeerId"
            onClick={() => {
              void navigator.clipboard?.writeText(targetPeerId);
              setStatusText("PeerId copiado.");
            }}
          >
            Copiar
          </LiAuraButton>
          <LiAuraButton
            variant="ghost"
            size="sm"
            title="Limpar visualização local"
            onClick={() => setHiddenBeforeMs(Date.now())}
          >
            Limpar
          </LiAuraButton>
        </div>
      </header>

      {/* Área de Histórico de Mensagens */}
      <GlassCard style={{ flex: 1, minHeight: 0 }}>
        <div className="card-title">Histórico ({visibleMessages.length})</div>
        <ul className="peer-list" style={{ flex: 1, paddingRight: "4px" }}>
          {visibleMessages.length === 0 ? (
            <li className="brand-subtitle" style={{ padding: "8px 0" }}>
              Nenhuma mensagem nesta visualização. Envie uma mensagem P2P abaixo.
            </li>
          ) : (
            visibleMessages.map((m) => (
              <li
                key={m.message_id}
                className="peer-item"
                style={{
                  flexDirection: "column",
                  alignItems: m.direction === "out" ? "flex-end" : "flex-start",
                  cursor: "default",
                }}
              >
                <div style={{ fontSize: "11px", color: "var(--gold-accent)", fontWeight: 600 }}>
                  {m.direction === "out" ? localName : targetPeerId.slice(0, 10)} •{" "}
                  {formatTime(m.timestamp_ms)}
                </div>
                <div style={{ fontSize: "12px", color: "var(--text-primary)", whiteSpace: "pre-wrap" }}>
                  {m.content}
                </div>
                {m.direction === "out" && (
                  <div
                    style={{
                      fontSize: "10px",
                      color: m.read_at_ms ? "var(--gold-accent)" : "var(--text-secondary)",
                    }}
                  >
                    {m.read_at_ms
                      ? "✓✓ Lida"
                      : m.delivered
                        ? "✓✓ Entregue via Noise"
                        : "✓ Enviada"}
                  </div>
                )}
              </li>
            ))
          )}
          <div ref={bottomRef} />
        </ul>
      </GlassCard>

      {/* Área de Composição */}
      <GlassCard accent>
        <form onSubmit={handleSubmit} style={{ display: "flex", flexDirection: "column", gap: "8px" }}>
          <div style={{ display: "flex", gap: "8px", alignItems: "flex-start" }}>
            <AvatarFrame initials={localName} size="sm" status="online" />
            <textarea
              aria-label="Mensagem P2P"
              className="liaura-input"
              rows={2}
              placeholder="Digite sua mensagem (Enter envia, Shift+Enter quebra linha)..."
              value={draft}
              onChange={(e) => setDraft(e.target.value)}
              onKeyDown={handleKeyDown}
              style={{ resize: "none", fontFamily: "inherit" }}
            />
          </div>
          <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between" }}>
            <span className="brand-subtitle">
              {draft.length}/{MAX_BYTES} • {statusText}
            </span>
            <div style={{ display: "flex", gap: "6px" }}>
              <LiAuraButton variant="secondary" size="sm" onClick={() => void closeCurrentWindow()}>
                Fechar
              </LiAuraButton>
              <LiAuraButton type="submit" size="sm">
                Enviar
              </LiAuraButton>
            </div>
          </div>
        </form>
      </GlassCard>
    </main>
  );
}
