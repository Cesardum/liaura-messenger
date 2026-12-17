import { useEffect, useMemo, useRef, useState, type ChangeEvent, type FormEvent } from "react";
import {
  AvatarFrame,
  BrandHeader,
  GlassCard,
  LiAuraButton,
  LiAuraInput,
  PresenceSelector,
  SectionHeader,
  type PresenceStatus,
} from "../components";
import {
  AvatarLightboxModal,
  type AvatarLightboxData,
} from "../components/AvatarLightboxModal";
import { ConfirmDialogModal } from "../components/ConfirmDialogModal";
import { LicenseModal } from "../components/LicenseModal";
import {
  getStoredLicense,
  isProActive,
  revalidateLicenseInBackground,
} from "../services/licenseService";
import {
  addManualPeer,
  clearAllHistory,
  fetchDiscoveredPeers,
  fetchInviteCode,
  fetchLocalNodeInfo,
  fetchLocalProfile,
  listContacts,
  openSecondaryWindow,
  quitApp,
  respondFriendRequest,
  saveLocalProfile,
  saveUiPreferences,
  sendFriendRequest,
  subscribeContactsUpdated,
  subscribePeerDiscovered,
  subscribePeerExpired,
  type ContactRecord,
  type DiscoveredPeer,
  type LocalNodeInfo,
} from "../services/tauriBridge";

function resizeImageToDataUrl(file: File): Promise<string> {
  return new Promise((resolve, reject) => {
    const reader = new FileReader();
    reader.onerror = () => reject(new Error("Falha ao ler imagem."));
    reader.onload = () => {
      const img = new Image();
      img.onerror = () => reject(new Error("Imagem inválida."));
      img.onload = () => {
        const canvas = document.createElement("canvas");
        canvas.width = 512;
        canvas.height = 512;
        const ctx = canvas.getContext("2d");
        if (!ctx) {
          reject(new Error("Canvas indisponível."));
          return;
        }
        ctx.drawImage(img, 0, 0, 512, 512);
        resolve(canvas.toDataURL("image/jpeg", 0.9));
      };
      img.src = String(reader.result);
    };
    reader.readAsDataURL(file);
  });
}

export function MainWindow({ onLogout }: { onLogout?: () => void }) {
  const [licenseModalOpen, setLicenseModalOpen] = useState(false);
  const [licenseReason, setLicenseReason] = useState("");
  const [proActive, setProActive] = useState(() => isProActive());
  const storedLicense = getStoredLicense();

  useEffect(() => {
    revalidateLicenseInBackground().then((ok) => setProActive(ok));
  }, []);

  const [nodeInfo, setNodeInfo] = useState<LocalNodeInfo | null>(null);
  const [peers, setPeers] = useState<DiscoveredPeer[]>([]);
  const [contacts, setContacts] = useState<ContactRecord[]>([]);
  const [lightboxData, setLightboxData] = useState<AvatarLightboxData | null>(null);
  const [confirmClearAll, setConfirmClearAll] = useState(false);
  const [displayName, setDisplayName] = useState("Usuário LiAura");
  const [personalMessage, setPersonalMessage] = useState("");
  const [presence, setPresence] = useState<PresenceStatus>("online");
  const [avatarUrl, setAvatarUrl] = useState<string | null>(null);
  const [searchQuery, setSearchQuery] = useState("");
  const [showAddPanel, setShowAddPanel] = useState(false);
  const [inviteInput, setInviteInput] = useState("");
  const [manualAddr, setManualAddr] = useState("");
  const [feedback, setFeedback] = useState("");
  const [theme, setTheme] = useState<"dark" | "light">("dark");

  const [lanExpanded, setLanExpanded] = useState(true);
  const [favExpanded, setFavExpanded] = useState(false);
  const [offlineExpanded, setOfflineExpanded] = useState(false);
  const fileInputRef = useRef<HTMLInputElement | null>(null);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
  }, [theme]);

  useEffect(() => {
    let active = true;
    Promise.all([fetchLocalNodeInfo(), fetchDiscoveredPeers(), fetchLocalProfile(), listContacts()])
      .then(([localNode, initialPeers, profile, initialContacts]) => {
        if (!active) return;
        setNodeInfo(localNode);
        setPeers(initialPeers);
        setContacts(initialContacts);
        setDisplayName(profile.display_name);
        setPersonalMessage(profile.personal_message);
        setPresence((profile.status as PresenceStatus) || "online");
        setAvatarUrl(profile.avatar_data_url ?? null);
      })
      .catch((err) => {
        if (active) setFeedback(`Erro ao iniciar: ${String(err)}`);
      });

    const unlisteners: Array<() => void> = [];
    subscribePeerDiscovered((peer) => {
      if (!active) return;
      setPeers((prev) => {
        const filtered = prev.filter((p) => p.peer_id !== peer.peer_id);
        return [...filtered, peer].sort((a, b) => a.peer_id.localeCompare(b.peer_id));
      });
    }).then((fn) => unlisteners.push(fn));

    subscribePeerExpired((peerId) => {
      if (!active) return;
      setPeers((prev) => prev.filter((p) => p.peer_id !== peerId));
    }).then((fn) => unlisteners.push(fn));

    subscribeContactsUpdated(() => {
      if (!active) return;
      void listContacts().then((c) => {
        if (active) setContacts(c);
      });
    }).then((fn) => unlisteners.push(fn));

    return () => {
      active = false;
      unlisteners.forEach((fn) => fn());
    };
  }, []);

  const persistProfile = async (
    nextName = displayName,
    nextMsg = personalMessage,
    nextStatus = presence,
    nextAvatar = avatarUrl
  ) => {
    try {
      await saveLocalProfile(nextName, nextMsg, nextStatus, nextAvatar, null);
    } catch {
      // Silencioso em ambiente sem Tauri
    }
  };

  const handleAvatarSelected = async (e: ChangeEvent<HTMLInputElement>) => {
    const file = e.target.files?.[0];
    if (!file) return;
    try {
      const resized = await resizeImageToDataUrl(file);
      setAvatarUrl(resized);
      await persistProfile(displayName, personalMessage, presence, resized);
      setFeedback("Foto de perfil atualizada.");
    } catch (err) {
      setFeedback(`Erro ao atualizar foto: ${String(err)}`);
    }
  };

  const filteredPeers = useMemo(() => {
    const contactIds = new Set(contacts.map((c) => c.peer_id));
    const nonContacts = peers.filter((p) => !contactIds.has(p.peer_id));
    const q = searchQuery.trim().toLowerCase();
    if (!q) return nonContacts;
    return nonContacts.filter(
      (p) =>
        p.peer_id.toLowerCase().includes(q) ||
        p.short_peer_id.toLowerCase().includes(q) ||
        p.addresses.some((a) => a.toLowerCase().includes(q))
    );
  }, [peers, contacts, searchQuery]);

  const handleCopyInvite = async () => {
    try {
      const code = await fetchInviteCode();
      await navigator.clipboard?.writeText(code);
      setFeedback("Convite copiado!");
    } catch {
      if (nodeInfo?.peer_id) {
        void navigator.clipboard?.writeText(nodeInfo.peer_id);
        setFeedback("PeerId copiado!");
      }
    }
  };

  const handleInviteSubmit = async (e: FormEvent) => {
    e.preventDefault();
    const raw = inviteInput.trim();
    if (!raw) return;
    const peerPart = raw.startsWith("liaura://invite/")
      ? raw.replace("liaura://invite/", "").split("?")[0]
      : raw;
    try {
      await sendFriendRequest(peerPart, "");
      setFeedback("Solicitação enviada.");
      setInviteInput("");
    } catch (err) {
      setFeedback(`Convite inválido: ${String(err)}`);
    }
  };

  const handleManualConnect = async (e: FormEvent) => {
    e.preventDefault();
    if (!manualAddr.trim()) return;
    try {
      const dialed = await addManualPeer(manualAddr);
      setFeedback(`Discando para ${dialed}...`);
      setManualAddr("");
    } catch (err) {
      setFeedback(`Erro: ${String(err)}`);
    }
  };

  return (
    <main className="app-shell">
      <input
        ref={fileInputRef}
        type="file"
        accept="image/png,image/jpeg,image/webp"
        style={{ display: "none" }}
        onChange={(e) => void handleAvatarSelected(e)}
      />

      {/* Zona 1: Cabeçalho MSN */}
      <BrandHeader
        subtitle={
          nodeInfo
            ? `${displayName} • Conectado na rede local`
            : "Conectando à rede local..."
        }
        statusLabel={nodeInfo ? "LAN" : "Iniciando"}
        onCopyId={() => void handleCopyInvite()}
      />

      <GlassCard accent>
        <div style={{ display: "flex", alignItems: "center", gap: "10px" }}>
          <div style={{ position: "relative", display: "inline-flex" }}>
            <AvatarFrame
              initials={displayName || "LA"}
              size="lg"
              status={presence}
              avatarUrl={avatarUrl}
              title="Clique para ampliar a foto"
              onClick={() =>
                setLightboxData({
                  displayName: displayName || "Você",
                  personalMessage,
                  avatarUrl: avatarUrl ?? undefined,
                  status: presence === "invisible" ? "offline" : presence,
                })
              }
            />
            <button
              type="button"
              title="Alterar foto"
              aria-label="Alterar foto"
              onClick={(e) => {
                e.stopPropagation();
                fileInputRef.current?.click();
              }}
              style={{
                position: "absolute",
                right: "-4px",
                bottom: "-4px",
                width: "22px",
                height: "22px",
                borderRadius: "999px",
                border: "1px solid rgba(255, 255, 255, 0.35)",
                background: "rgba(30, 32, 48, 0.9)",
                color: "#fff",
                fontSize: "11px",
                display: "flex",
                alignItems: "center",
                justifyContent: "center",
                cursor: "pointer",
                padding: 0,
              }}
            >
              📷
            </button>
          </div>
          <div style={{ flex: 1, minWidth: 0, display: "flex", flexDirection: "column", gap: "4px" }}>
            <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", gap: "6px" }}>
              <input
                aria-label="Nome de exibição"
                value={displayName}
                onChange={(e) => setDisplayName(e.target.value)}
                onBlur={() => void persistProfile()}
                style={{
                  background: "transparent",
                  border: "none",
                  color: "var(--text-primary)",
                  fontWeight: 700,
                  fontSize: "13px",
                  width: "100%",
                  outline: "none",
                }}
              />
              <PresenceSelector
                value={presence}
                onChange={(next) => {
                  setPresence(next);
                  void persistProfile(displayName, personalMessage, next, avatarUrl);
                }}
              />
            </div>
            <LiAuraInput
              aria-label="Frase pessoal"
              placeholder="Digite sua frase pessoal..."
              value={personalMessage}
              onChange={(e) => setPersonalMessage(e.target.value)}
              onBlur={() => void persistProfile()}
            />
          </div>
        </div>
      </GlassCard>

      {/* Zona 2: Busca & Convite / Adição */}
      <div style={{ display: "flex", flexDirection: "column", gap: "6px" }}>
        <LiAuraInput
          aria-label="Buscar contatos"
          placeholder="Filtrar por nome ou PeerId..."
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
        />
        <div style={{ display: "flex", gap: "6px" }}>
          <LiAuraButton
            variant="secondary"
            size="sm"
            style={{ flex: 1 }}
            onClick={() => void handleCopyInvite()}
          >
            🔗 Meu Convite
          </LiAuraButton>
          <LiAuraButton
            variant="primary"
            size="sm"
            style={{ flex: 1 }}
            onClick={() => setShowAddPanel((v) => !v)}
          >
            {showAddPanel ? "Fechar" : "+ Adicionar"}
          </LiAuraButton>
        </div>
      </div>

      {showAddPanel && (
        <GlassCard accent>
          <div className="card-title">Adicionar Contato</div>
          <form className="manual-form" onSubmit={(e) => void handleInviteSubmit(e)}>
            <LiAuraInput
              placeholder="Colar liaura://invite/..."
              value={inviteInput}
              onChange={(e) => setInviteInput(e.target.value)}
            />
            <LiAuraButton type="submit" size="sm">
              Enviar
            </LiAuraButton>
          </form>
          <form className="manual-form" onSubmit={(e) => void handleManualConnect(e)}>
            <LiAuraInput
              placeholder="Fallback LAN: IP:Porta"
              value={manualAddr}
              onChange={(e) => setManualAddr(e.target.value)}
            />
            <LiAuraButton type="submit" variant="secondary" size="sm">
              Conectar
            </LiAuraButton>
          </form>
        </GlassCard>
      )}

      {/* Zona 3: Lista de Contatos em Grupos Expansíveis */}
      <div style={{ flex: 1, minHeight: 0, overflowY: "auto", display: "flex", flexDirection: "column", gap: "8px" }}>
        {contacts.some((c) => c.relationship_status === "pending_incoming") && (
          <GlassCard accent>
            <div className="card-title">
              Solicitações Recebidas ({contacts.filter((c) => c.relationship_status === "pending_incoming").length})
            </div>
            <ul className="peer-list">
              {contacts
                .filter((c) => c.relationship_status === "pending_incoming")
                .map((c) => (
                  <li key={c.peer_id} className="peer-item" style={{ cursor: "default" }}>
                    <div style={{ display: "flex", alignItems: "center", gap: "8px" }}>
                      <AvatarFrame initials={c.display_name} size="sm" avatarUrl={c.avatar_data_url} />
                      <div className="meta-value" style={{ fontSize: "12px" }}>{c.display_name}</div>
                    </div>
                    <div style={{ display: "flex", gap: "4px" }}>
                      <LiAuraButton
                        variant="primary"
                        size="sm"
                        onClick={() =>
                          void respondFriendRequest(c.peer_id, true).then(() =>
                            listContacts().then(setContacts)
                          )
                        }
                      >
                        Aceitar
                      </LiAuraButton>
                      <LiAuraButton
                        variant="secondary"
                        size="sm"
                        onClick={() =>
                          void respondFriendRequest(c.peer_id, false).then(() =>
                            listContacts().then(setContacts)
                          )
                        }
                      >
                        Recusar
                      </LiAuraButton>
                    </div>
                  </li>
                ))}
            </ul>
          </GlassCard>
        )}
        <GlassCard>
          <SectionHeader
            title="Descobertos na Rede Local (LAN)"
            count={filteredPeers.length}
            expanded={lanExpanded}
            onToggle={() => setLanExpanded((v) => !v)}
          />
          {lanExpanded && (
            filteredPeers.length === 0 ? (
              <div className="brand-subtitle" style={{ lineHeight: 1.45, padding: "4px 0" }}>
                Radar mDNS ativo escutando a rede local. Nenhum outro nó detectado no momento.
              </div>
            ) : (
              <ul className="peer-list">
                {filteredPeers.map((peer) => (
                  <li
                    key={peer.peer_id}
                    className="peer-item"
                    onClick={() =>
                      void openSecondaryWindow(
                        peer.peer_id,
                        `${peer.display_name || peer.short_peer_id} — LiAura (${displayName})`
                      )
                    }
                  >
                    <div style={{ display: "flex", alignItems: "center", gap: "8px", minWidth: 0 }}>
                      <AvatarFrame
                        initials={peer.display_name || peer.short_peer_id}
                        size="sm"
                        status="online"
                        avatarUrl={peer.avatar_data_url}
                      />
                      <div style={{ minWidth: 0 }}>
                        <div className="meta-value" style={{ fontSize: "12px" }}>
                          {peer.display_name || `Contato (${peer.short_peer_id.slice(0, 6)})`}
                        </div>
                        <div className="brand-subtitle" style={{ fontStyle: "italic" }}>
                          {peer.personal_message || "Disponível na rede local"}
                        </div>
                      </div>
                    </div>
                    <div style={{ display: "flex", gap: "4px" }}>
                      <LiAuraButton
                        variant="secondary"
                        size="sm"
                        onClick={(e) => {
                          e.stopPropagation();
                          void sendFriendRequest(
                            peer.peer_id,
                            peer.display_name || peer.short_peer_id
                          )
                            .then(() => setFeedback("Solicitação enviada!"))
                            .catch((err) => setFeedback(`Erro: ${String(err)}`));
                        }}
                      >
                        + Adicionar
                      </LiAuraButton>
                      <LiAuraButton
                        variant="primary"
                        size="sm"
                        onClick={(e) => {
                          e.stopPropagation();
                          void openSecondaryWindow(
                            peer.peer_id,
                            `${peer.display_name || peer.short_peer_id} — LiAura (${displayName})`
                          );
                        }}
                      >
                        Mensagem
                      </LiAuraButton>
                    </div>
                  </li>
                ))}
              </ul>
            )
          )}
        </GlassCard>

        <GlassCard>
          <SectionHeader
            title="Contatos Salvos / Favoritos"
            count={contacts.filter((c) => c.relationship_status === "accepted").length}
            expanded={favExpanded}
            onToggle={() => setFavExpanded((v) => !v)}
          />
          {favExpanded && (
            contacts.filter((c) => c.relationship_status === "accepted").length === 0 ? (
              <div className="brand-subtitle">Nenhum contato salvo ainda.</div>
            ) : (
              <ul className="peer-list">
                {contacts
                  .filter((c) => c.relationship_status === "accepted")
                  .map((c) => (
                    <li
                      key={c.peer_id}
                      className="peer-item"
                      onClick={() =>
                        void openSecondaryWindow(
                          c.peer_id,
                          `${c.display_name} — LiAura (${displayName})`
                        )
                      }
                    >
                      <div style={{ display: "flex", alignItems: "center", gap: "8px" }}>
                        <div
                          role="button"
                          tabIndex={0}
                          title="Clique para ampliar a foto"
                          style={{ cursor: "pointer", display: "inline-flex" }}
                          onClick={(e) => {
                            e.stopPropagation();
                            setLightboxData({
                              displayName: c.display_name,
                              personalMessage: c.personal_message,
                              avatarUrl: c.avatar_data_url ?? undefined,
                              status: "online",
                            });
                          }}
                          onKeyDown={(e) => {
                            if (e.key === "Enter" || e.key === " ") {
                              e.stopPropagation();
                              setLightboxData({
                                displayName: c.display_name,
                                personalMessage: c.personal_message,
                                avatarUrl: c.avatar_data_url ?? undefined,
                                status: "online",
                              });
                            }
                          }}
                        >
                          <AvatarFrame
                            initials={c.display_name}
                            size="sm"
                            status="online"
                            avatarUrl={c.avatar_data_url}
                          />
                        </div>
                        <div>
                          <div className="meta-value" style={{ fontSize: "12px" }}>
                            {c.display_name}
                          </div>
                          <div className="brand-subtitle" style={{ fontStyle: "italic" }}>
                            {c.personal_message || "Amigo"}
                          </div>
                        </div>
                      </div>
                      <LiAuraButton variant="primary" size="sm">
                        Mensagem
                      </LiAuraButton>
                    </li>
                  ))}
              </ul>
            )
          )}
        </GlassCard>

        <GlassCard>
          <SectionHeader
            title="Offline / Desconectados"
            count={
              contacts.filter(
                (c) =>
                  c.relationship_status === "accepted" &&
                  !peers.some((p) => p.peer_id === c.peer_id)
              ).length
            }
            expanded={offlineExpanded}
            onToggle={() => setOfflineExpanded((v) => !v)}
          />
          {offlineExpanded && (
            (() => {
              const offlineList = contacts.filter(
                (c) =>
                  c.relationship_status === "accepted" &&
                  !peers.some((p) => p.peer_id === c.peer_id)
              );
              return offlineList.length === 0 ? (
                <div className="brand-subtitle">Nenhum contato offline registrado.</div>
              ) : (
                <ul className="peer-list">
                  {offlineList.map((c) => (
                    <li key={c.peer_id} className="peer-item" style={{ opacity: 0.72 }}>
                      <div style={{ display: "flex", alignItems: "center", gap: "8px" }}>
                        <AvatarFrame
                          initials={c.display_name}
                          size="sm"
                          status="offline"
                          avatarUrl={c.avatar_data_url}
                        />
                        <div>
                          <div className="meta-value" style={{ fontSize: "12px" }}>
                            {c.display_name}
                          </div>
                          <div className="brand-subtitle" style={{ fontStyle: "italic" }}>
                            Offline
                          </div>
                        </div>
                      </div>
                    </li>
                  ))}
                </ul>
              );
            })()
          )}
        </GlassCard>
      </div>

      {feedback && <div className="brand-subtitle">{feedback}</div>}

      {/* Zona 4: Rodapé Compacto */}
      <footer
        style={{
          display: "flex",
          alignItems: "center",
          justifyContent: "space-between",
          flexWrap: "wrap",
          gap: "4px",
          fontSize: "10px",
          color: "var(--text-secondary)",
          paddingTop: "2px",
        }}
      >
        <span>{peers.length} ativo(s) • Modo LAN P2P • Noise</span>
        <div style={{ display: "flex", gap: "4px", alignItems: "center", flexWrap: "wrap" }}>
          <LiAuraButton
            variant="ghost"
            size="sm"
            onClick={() => {
              setLicenseReason("");
              setLicenseModalOpen(true);
            }}
          >
            {proActive && storedLicense
              ? `Pro • ${Math.max(1, Math.ceil((storedLicense.expiresAt - Date.now()) / 86400000))} dias`
              : "Plano Free • Ativar Pro"}
          </LiAuraButton>
          {onLogout && (
            <LiAuraButton variant="ghost" size="sm" onClick={onLogout}>
              Trocar Conta
            </LiAuraButton>
          )}
          <LiAuraButton
            variant="ghost"
            size="sm"
            onClick={() => setConfirmClearAll(true)}
          >
            Limpar Histórico
          </LiAuraButton>
          <LiAuraButton
            variant="ghost"
            size="sm"
            onClick={() => {
              const nextTheme = theme === "dark" ? "light" : "dark";
              setTheme(nextTheme);
              void saveUiPreferences({
                theme_mode: nextTheme,
                accent_variant: "royal_purple",
                glass_intensity: "medium",
                compact_mode: false,
                animations_enabled: true,
              }).catch(() => {});
            }}
          >
            {theme === "dark" ? "Tema Claro" : "Tema Escuro"}
          </LiAuraButton>
          <LiAuraButton
            variant="ghost"
            size="sm"
            title="Sair do aplicativo"
            aria-label="Sair do aplicativo"
            onClick={() => void quitApp().catch(() => setFeedback("Não foi possível sair do aplicativo."))}
          >
            Sair
          </LiAuraButton>
        
      <LicenseModal
        open={licenseModalOpen}
        reason={licenseReason}
        onClose={() => setLicenseModalOpen(false)}
        onActivated={() => setProActive(true)}
      />
</div>
      </footer>
      <AvatarLightboxModal data={lightboxData} onClose={() => setLightboxData(null)} />
      <ConfirmDialogModal
        open={confirmClearAll}
        title="Limpar todo o histórico?"
        description="Todas as mensagens salvas desta conta serão removidas permanentemente."
        confirmLabel="Limpar tudo"
        onCancel={() => setConfirmClearAll(false)}
        onConfirm={() => {
          setConfirmClearAll(false);
          void clearAllHistory()
            .then((count) => setFeedback(`Histórico limpo (${count} mensagens removidas).`))
            .catch((err) => setFeedback(`Erro ao limpar histórico: ${String(err)}`));
        }}
      />
    </main>
  );
}
