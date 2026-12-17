import { useEffect, useRef, useState, type FormEvent, type KeyboardEvent } from "react";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import {
  AvatarFrame,
  GlassCard,
  LiAuraButton,
  PresenceBadge,
} from "../components";
import { AvatarLightboxModal } from "../components/AvatarLightboxModal";
import { ConfirmDialogModal } from "../components/ConfirmDialogModal";
import { LIAURA_EMOTICONS, parseEmoticonSegments } from "../services/emoticons";
import { playLiAuraSound } from "../services/soundEngine";
import {
  clearConversationHistory,
  quitApp,
  fetchDiscoveredPeers,
  openDownloadedFile,
  pickFileDialog,
  sendP2pFilePath,
  subscribeFileTransferProgress,
  type FileTransferProgress,
  fetchLocalProfile,
  fetchP2pMessages,
  listContacts,
  sendP2pMessage,
  sendP2pNudge,
  subscribeContactsUpdated,
  subscribeMessageDelivered,
  subscribeMessageReceived,
  subscribeNudgeReceived,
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
  const [localAvatar, setLocalAvatar] = useState<string | null>(null);
  const [remoteName, setRemoteName] = useState(`Contato (${targetPeerId.slice(0, 8)})`);
  const [remoteAvatar, setRemoteAvatar] = useState<string | null>(null);
  const [draft, setDraft] = useState("");
  const [statusText, setStatusText] = useState("Conectado");
  const [showEmoticons, setShowEmoticons] = useState(false);
  const [shaking, setShaking] = useState(false);
  const [lightboxOpen, setLightboxOpen] = useState(false);
  const [localLightboxOpen, setLocalLightboxOpen] = useState(false);
  const [confirmClearChat, setConfirmClearChat] = useState(false);
  const [transfers, setTransfers] = useState<Record<string, FileTransferProgress>>({});

  useEffect(() => {
    let unlistenDrop: (() => void) | undefined;
    void getCurrentWebview()
      .onDragDropEvent((event) => {
        if (event.payload.type === "drop" && event.payload.paths.length > 0) {
          const firstPath = event.payload.paths[0];
          void sendP2pFilePath(targetPeerId, firstPath)
            .then(() => setStatusText("Enviando arquivo..."))
            .catch((err) => setStatusText(`Erro ao enviar arquivo: ${String(err)}`));
        }
      })
      .then((fn) => {
        unlistenDrop = fn;
      })
      .catch(() => {});
    return () => {
      if (unlistenDrop) unlistenDrop();
    };
  }, [targetPeerId]);

  useEffect(() => {
    let unlisten: (() => void) | undefined;
    void subscribeFileTransferProgress((prog) => {
      if (prog.peer_id !== targetPeerId) return;
      setTransfers((prev) => ({ ...prev, [prog.transfer_id]: prog }));
    }).then((fn) => {
      unlisten = fn;
    });
    return () => {
      if (unlisten) unlisten();
    };
  }, [targetPeerId]);
  const bottomRef = useRef<HTMLDivElement | null>(null);

  useEffect(() => {
    let active = true;
    Promise.all([
      fetchP2pMessages(targetPeerId),
      fetchLocalProfile(),
      fetchDiscoveredPeers(),
      listContacts(),
    ])
      .then(([list, profile, peers, contacts]) => {
        if (!active) return;
        setMessages(list);
        setLocalName(profile.display_name || "Você");
        setLocalAvatar(profile.avatar_data_url ?? null);
        const contact = contacts.find((c) => c.peer_id === targetPeerId);
        const peer = peers.find((p) => p.peer_id === targetPeerId);
        const name = contact?.display_name || peer?.display_name;
        const avatar = contact?.avatar_data_url || peer?.avatar_data_url || null;
        if (name) setRemoteName(name);
        if (avatar) setRemoteAvatar(avatar);
      })
      .catch(() => {});

    const unlisteners: Array<() => void> = [];
    subscribeMessageReceived((msg) => {
      if (!active || msg.peer_id !== targetPeerId) return;
      setMessages((prev) => [...prev, msg]);
      playLiAuraSound("new_message", "online", false);
    }).then((fn) => unlisteners.push(fn));

    subscribeMessageDelivered((ack) => {
      if (!active) return;
      setMessages((prev) =>
        prev.map((m) => (m.message_id === ack.message_id ? { ...m, delivered: true } : m))
      );
    }).then((fn) => unlisteners.push(fn));

    subscribeNudgeReceived((peerId) => {
      if (!active || peerId !== targetPeerId) return;
      setShaking(true);
      playLiAuraSound("nudge", "online", false);
      setTimeout(() => setShaking(false), 500);
    }).then((fn) => unlisteners.push(fn));

    subscribeContactsUpdated(() => {
      if (!active) return;
      void listContacts().then((contacts) => {
        if (!active) return;
        const c = contacts.find((x) => x.peer_id === targetPeerId);
        if (c?.display_name) setRemoteName(c.display_name);
        if (c?.avatar_data_url) setRemoteAvatar(c.avatar_data_url);
      });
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
    setShowEmoticons(false);
    try {
      const ack = await sendP2pMessage(targetPeerId, text);
      setStatusText(ack.accepted ? "Entregue" : `Rejeitada: ${ack.reason ?? ""}`);
      const updated = await fetchP2pMessages(targetPeerId);
      setMessages(updated);
    } catch (err) {
      setStatusText(`Erro: ${String(err)}`);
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

  const triggerNudge = () => {
    setStatusText("Você acabou de chamar a atenção do contato.");
    void sendP2pNudge(targetPeerId).catch((err) => setStatusText(`Erro nudge: ${String(err)}`));
  };

  return (
    <main className={`app-shell ${shaking ? "nudge-active" : ""}`}>
      {/* Cabeçalho MSN Clássico */}
      <header className="brand-header">
        <div className="brand-title">
          <div
            role="button"
            tabIndex={0}
            title="Clique para ampliar a foto"
            style={{ cursor: "pointer", display: "inline-flex" }}
            onClick={() => setLightboxOpen(true)}
            onKeyDown={(e) => {
              if (e.key === "Enter" || e.key === " ") setLightboxOpen(true);
            }}
          >
            <AvatarFrame
              initials={remoteName}
              size="md"
              status="online"
              avatarUrl={remoteAvatar}
            />
          </div>
          <div>
            <div className="brand-name">{remoteName}</div>
            <div className="brand-subtitle">{statusText}</div>
          </div>
        </div>
        <div style={{ display: "flex", alignItems: "center", gap: "6px" }}>
          <LiAuraButton
            variant="ghost"
            size="sm"
            title="Limpar histórico desta conversa"
            onClick={() => setConfirmClearChat(true)}
          >
            🗑️ Limpar Conversa
          </LiAuraButton>
          <PresenceBadge status="online" label="Online" />
        </div>
      </header>

      {/* Área de Mensagens */}
      <GlassCard style={{ flex: 1, minHeight: 0 }}>
        {Object.values(transfers).length > 0 && (
          <div style={{ display: "flex", flexDirection: "column", gap: "6px", marginBottom: "8px" }}>
            {Object.values(transfers).map((t) => (
              <div
                key={t.transfer_id}
                style={{
                  padding: "8px 10px",
                  borderRadius: "8px",
                  background: "rgba(124, 58, 237, 0.14)",
                  border: "1px solid rgba(124, 58, 237, 0.3)",
                  fontSize: "12px",
                }}
              >
                <div style={{ display: "flex", justifyContent: "space-between", alignItems: "center", gap: "8px" }}>
                  <span style={{ fontWeight: 600 }}>📎 {t.file_name}</span>
                  <span>
                    {t.status === "completed"
                      ? "100% • Concluído"
                      : t.status === "error"
                        ? "Erro"
                        : `${t.progress_percent}%`}
                  </span>
                </div>
                <div
                  style={{
                    height: "5px",
                    borderRadius: "999px",
                    background: "rgba(255,255,255,0.12)",
                    marginTop: "6px",
                    overflow: "hidden",
                  }}
                >
                  <div
                    style={{
                      width: `${t.progress_percent}%`,
                      height: "100%",
                      background: t.status === "error" ? "#ef4444" : "#22c55e",
                      transition: "width 150ms ease",
                    }}
                  />
                </div>
                {t.status === "completed" && t.file_path && (
                  <div style={{ marginTop: "6px" }}>
                    <LiAuraButton
                      variant="secondary"
                      size="sm"
                      onClick={() => void openDownloadedFile(t.file_path!)}
                    >
                      Abrir Arquivo
                    </LiAuraButton>
                  </div>
                )}
              </div>
            ))}
          </div>
        )}
        <ul className="peer-list" style={{ flex: 1, paddingRight: "4px" }}>
          {messages.length === 0 ? (
            <li className="brand-subtitle" style={{ padding: "12px 0", textAlign: "center" }}>
              Diga olá para iniciar a conversa!
            </li>
          ) : (
            messages.map((m) => (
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
                  {m.direction === "out" ? localName : "Contato"} • {formatTime(m.timestamp_ms)}
                </div>
                <div style={{ fontSize: "13px", color: "var(--text-primary)", whiteSpace: "pre-wrap" }}>
                  {parseEmoticonSegments(m.content).map((seg, i) =>
                    seg.type === "emoticon" ? (
                      <span key={i} title={seg.value.label}>
                        {seg.value.symbol}
                      </span>
                    ) : (
                      <span key={i}>{seg.value}</span>
                    )
                  )}
                </div>
                {m.direction === "out" && (
                  <div
                    style={{
                      fontSize: "10px",
                      color: m.read_at_ms ? "var(--gold-accent)" : "var(--text-secondary)",
                    }}
                  >
                    {m.read_at_ms ? "✓✓ Lida" : m.delivered ? "✓✓ Entregue" : "✓ Enviada"}
                  </div>
                )}
              </li>
            ))
          )}
          <div ref={bottomRef} />
        </ul>
      </GlassCard>

      {/* Barra de Ferramentas MSN */}
      {showEmoticons && (
        <GlassCard>
          <div style={{ display: "flex", flexWrap: "wrap", gap: "6px" }}>
            {LIAURA_EMOTICONS.map((em) => (
              <button
                key={em.code}
                type="button"
                title={`${em.label} (${em.code})`}
                onClick={() => setDraft((d) => `${d}${d ? " " : ""}${em.code} `)}
                style={{
                  background: "var(--bg-elevated)",
                  border: "1px solid var(--border-soft)",
                  borderRadius: "6px",
                  padding: "4px 6px",
                  cursor: "pointer",
                  fontSize: "15px",
                }}
              >
                {em.symbol}
              </button>
            ))}
          </div>
        </GlassCard>
      )}

      {/* Área de Composição com Avatar Lateral */}
      <GlassCard accent>
        <div style={{ display: "flex", gap: "6px", marginBottom: "2px" }}>
          <LiAuraButton
            variant="secondary"
            size="sm"
            onClick={() => {
              void pickFileDialog()
                .then((selectedPath) => {
                  if (!selectedPath) return;
                  return sendP2pFilePath(targetPeerId, selectedPath).then(() =>
                    setStatusText("Enviando arquivo...")
                  );
                })
                .catch((err) => setStatusText(`Erro ao enviar arquivo: ${String(err)}`));
            }}
          >
            📎 Arquivo
          </LiAuraButton>
          <LiAuraButton variant="ghost" size="sm" onClick={() => setShowEmoticons((v) => !v)}>
            😊 Emoticons
          </LiAuraButton>
          <LiAuraButton variant="ghost" size="sm" onClick={triggerNudge}>
            ⚡ Chamar Atenção
          </LiAuraButton>
        </div>
        <form onSubmit={handleSubmit} style={{ display: "flex", gap: "8px", alignItems: "flex-end" }}>
          <textarea
            aria-label="Mensagem"
            className="liaura-input"
            rows={2}
            placeholder="Digite sua mensagem..."
            value={draft}
            onChange={(e) => setDraft(e.target.value)}
            onKeyDown={handleKeyDown}
            style={{ resize: "none", fontFamily: "inherit", flex: 1 }}
          />
          <div style={{ display: "flex", flexDirection: "column", alignItems: "center", gap: "6px" }}>
            <div
              role="button"
              tabIndex={0}
              title="Clique para ampliar a foto"
              style={{ cursor: "pointer", display: "inline-flex" }}
              onClick={() => setLocalLightboxOpen(true)}
              onKeyDown={(e) => {
                if (e.key === "Enter" || e.key === " ") setLocalLightboxOpen(true);
              }}
            >
              <AvatarFrame initials={localName} size="md" status="online" avatarUrl={localAvatar} />
            </div>
            <div style={{ display: "flex", gap: "4px" }}>
              <LiAuraButton type="submit" size="sm">
                Enviar
              </LiAuraButton>
              <LiAuraButton
                type="button"
                variant="secondary"
                size="sm"
                title="Sair do aplicativo"
                aria-label="Sair do aplicativo"
                onClick={() => void quitApp().catch(() => setStatusText("Não foi possível sair do aplicativo."))}
              >
                Sair
              </LiAuraButton>
            </div>
          </div>
        </form>
      </GlassCard>
      <AvatarLightboxModal
        data={
          lightboxOpen
            ? {
                displayName: remoteName,
                personalMessage: statusText,
                avatarUrl: remoteAvatar ?? undefined,
                status: "online",
              }
            : localLightboxOpen
              ? {
                  displayName: localName,
                  personalMessage: "Você",
                  avatarUrl: localAvatar ?? undefined,
                  status: "online",
                }
              : null
        }
        onClose={() => {
          setLightboxOpen(false);
          setLocalLightboxOpen(false);
        }}
      />
      <ConfirmDialogModal
        open={confirmClearChat}
        title="Limpar histórico da conversa?"
        description={`Todas as mensagens com ${remoteName} serão removidas desta janela.`}
        confirmLabel="Limpar conversa"
        onCancel={() => setConfirmClearChat(false)}
        onConfirm={() => {
          setConfirmClearChat(false);
          void clearConversationHistory(targetPeerId)
            .then(() => {
              setMessages([]);
              setStatusText("Histórico da conversa limpo.");
            })
            .catch((err) => setStatusText(`Erro ao limpar: ${String(err)}`));
        }}
      />
    </main>
  );
}
