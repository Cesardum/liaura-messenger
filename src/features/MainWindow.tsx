import { useEffect, useMemo, useState, type FormEvent } from "react";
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
  addManualPeer,
  fetchDiscoveredPeers,
  fetchLocalNodeInfo,
  fetchLocalProfile,
  openSecondaryWindow,
  saveLocalProfile,
  saveUiPreferences,
  subscribePeerDiscovered,
  subscribePeerExpired,
  type DiscoveredPeer,
  type LocalNodeInfo,
} from "../services/tauriBridge";

export function MainWindow() {
  const [nodeInfo, setNodeInfo] = useState<LocalNodeInfo | null>(null);
  const [peers, setPeers] = useState<DiscoveredPeer[]>([]);
  const [displayName, setDisplayName] = useState("Usuário LiAura");
  const [personalMessage, setPersonalMessage] = useState("");
  const [presence, setPresence] = useState<PresenceStatus>("online");
  const [searchQuery, setSearchQuery] = useState("");
  const [showManualPanel, setShowManualPanel] = useState(false);
  const [manualAddr, setManualAddr] = useState("");
  const [feedback, setFeedback] = useState("");
  const [theme, setTheme] = useState<"dark" | "light">("dark");

  const [lanExpanded, setLanExpanded] = useState(true);
  const [favExpanded, setFavExpanded] = useState(false);
  const [offlineExpanded, setOfflineExpanded] = useState(false);

  useEffect(() => {
    document.documentElement.setAttribute("data-theme", theme);
  }, [theme]);

  useEffect(() => {
    let active = true;
    Promise.all([fetchLocalNodeInfo(), fetchDiscoveredPeers(), fetchLocalProfile()])
      .then(([localNode, initialPeers, profile]) => {
        if (!active) return;
        setNodeInfo(localNode);
        setPeers(initialPeers);
        setDisplayName(profile.display_name);
        setPersonalMessage(profile.personal_message);
        setPresence((profile.status as PresenceStatus) || "online");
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

    return () => {
      active = false;
      unlisteners.forEach((fn) => fn());
    };
  }, []);

  const persistProfile = async (
    nextName = displayName,
    nextMsg = personalMessage,
    nextStatus = presence
  ) => {
    try {
      await saveLocalProfile(nextName, nextMsg, nextStatus);
    } catch {
      // Silencioso em ambiente sem Tauri (ex.: testes unitários)
    }
  };

  const filteredPeers = useMemo(() => {
    const q = searchQuery.trim().toLowerCase();
    if (!q) return peers;
    return peers.filter(
      (p) =>
        p.peer_id.toLowerCase().includes(q) ||
        p.short_peer_id.toLowerCase().includes(q) ||
        p.addresses.some((a) => a.toLowerCase().includes(q))
    );
  }, [peers, searchQuery]);

  const handleCopyId = () => {
    if (!nodeInfo?.peer_id) return;
    void navigator.clipboard?.writeText(nodeInfo.peer_id);
    setFeedback("PeerId copiado.");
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
      {/* Zona 1: Cabeçalho MSN */}
      <BrandHeader
        subtitle={
          nodeInfo
            ? `Nó ${nodeInfo.short_peer_id} • TCP ${nodeInfo.listening_port ?? "..."}`
            : "Iniciando nó LAN..."
        }
        statusLabel={nodeInfo?.status ?? "Iniciando"}
        onCopyId={handleCopyId}
      />

      <GlassCard accent>
        <div style={{ display: "flex", alignItems: "center", gap: "10px" }}>
          <AvatarFrame initials={displayName || "LA"} size="lg" status={presence} />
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
                  void persistProfile(displayName, personalMessage, next);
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

      {/* Zona 2: Busca & Ações Rápidas */}
      <div style={{ display: "flex", gap: "6px", alignItems: "center" }}>
        <LiAuraInput
          aria-label="Buscar contatos"
          placeholder="Filtrar por nome ou PeerId..."
          value={searchQuery}
          onChange={(e) => setSearchQuery(e.target.value)}
        />
        <LiAuraButton
          variant="secondary"
          size="sm"
          onClick={() => setShowManualPanel((v) => !v)}
          title="Conexão Manual LAN"
        >
          {showManualPanel ? "Fechar" : "+ IP"}
        </LiAuraButton>
      </div>

      {showManualPanel && (
        <GlassCard>
          <div className="card-title">Conexão Manual LAN (IP:Porta)</div>
          <form className="manual-form" onSubmit={(e) => void handleManualConnect(e)}>
            <LiAuraInput
              placeholder="192.168.1.10:4001"
              value={manualAddr}
              onChange={(e) => setManualAddr(e.target.value)}
            />
            <LiAuraButton type="submit" size="sm">
              Conectar
            </LiAuraButton>
          </form>
        </GlassCard>
      )}

      {/* Zona 3: Lista de Contatos em Grupos Expansíveis */}
      <div style={{ flex: 1, minHeight: 0, overflowY: "auto", display: "flex", flexDirection: "column", gap: "8px" }}>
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
                        peer.peer_id.slice(0, 32),
                        `LiAura — ${peer.short_peer_id}`
                      )
                    }
                  >
                    <div style={{ display: "flex", alignItems: "center", gap: "8px", minWidth: 0 }}>
                      <AvatarFrame initials={peer.short_peer_id} size="sm" status="online" />
                      <div style={{ minWidth: 0 }}>
                        <div className="meta-value" style={{ fontSize: "12px" }}>
                          {peer.short_peer_id}
                        </div>
                        <div className="brand-subtitle" style={{ overflow: "hidden", textOverflow: "ellipsis" }}>
                          {peer.addresses[0] ?? peer.source}
                        </div>
                      </div>
                    </div>
                    <span className="window-pill">{peer.source}</span>
                  </li>
                ))}
              </ul>
            )
          )}
        </GlassCard>

        <GlassCard>
          <SectionHeader
            title="Contatos Salvos / Favoritos"
            count={0}
            expanded={favExpanded}
            onToggle={() => setFavExpanded((v) => !v)}
          />
          {favExpanded && (
            <div className="brand-subtitle">Nenhum contato salvo ainda.</div>
          )}
        </GlassCard>

        <GlassCard>
          <SectionHeader
            title="Offline / Desconectados"
            count={0}
            expanded={offlineExpanded}
            onToggle={() => setOfflineExpanded((v) => !v)}
          />
          {offlineExpanded && (
            <div className="brand-subtitle">Nenhum contato offline registrado.</div>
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
          fontSize: "10px",
          color: "var(--text-secondary)",
          paddingTop: "2px",
        }}
      >
        <span>{peers.length} ativo(s) • Modo LAN P2P • Noise</span>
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
      </footer>
    </main>
  );
}
