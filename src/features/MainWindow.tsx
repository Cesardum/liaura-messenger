import { useEffect, useState, type FormEvent } from "react";
import { StatusBadge } from "../components/StatusBadge";
import {
  addManualPeer,
  fetchAppStatus,
  fetchDiscoveredPeers,
  fetchLocalNodeInfo,
  openSecondaryWindow,
  subscribePeerDiscovered,
  subscribePeerExpired,
  subscribeWindowRegistry,
  type AppStatus,
  type DiscoveredPeer,
  type LocalNodeInfo,
} from "../services/tauriBridge";

export function MainWindow() {
  const [status, setStatus] = useState<AppStatus | null>(null);
  const [nodeInfo, setNodeInfo] = useState<LocalNodeInfo | null>(null);
  const [peers, setPeers] = useState<DiscoveredPeer[]>([]);
  const [manualAddr, setManualAddr] = useState("");
  const [feedback, setFeedback] = useState<string>("");

  useEffect(() => {
    let active = true;

    Promise.all([fetchAppStatus(), fetchLocalNodeInfo(), fetchDiscoveredPeers()])
      .then(([appData, localNode, initialPeers]) => {
        if (!active) return;
        setStatus(appData);
        setNodeInfo(localNode);
        setPeers(initialPeers);
      })
      .catch((err) => {
        if (!active) return;
        setFeedback(`Erro ao consultar núcleo: ${String(err)}`);
      });

    const unlisteners: Array<() => void> = [];

    subscribeWindowRegistry(() => {}).then((fn) => unlisteners.push(fn));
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

  const handleOpenSecondary = async () => {
    try {
      const res = await openSecondaryWindow(
        "prova_tecnica",
        "LiAura Messenger — Janela Secundária"
      );
      setFeedback(
        res.created
          ? `Janela ${res.label} aberta.`
          : `Janela ${res.label} focada.`
      );
    } catch (err) {
      setFeedback(`Falha ao abrir janela: ${String(err)}`);
    }
  };

  return (
    <main className="app-shell">
      <header className="brand-header">
        <div className="brand-title">
          <div className="brand-avatar">LA</div>
          <div>
            <div className="brand-name">LiAura Messenger</div>
            <div className="brand-subtitle">
              {nodeInfo ? `Nó: ${nodeInfo.short_peer_id}` : "Iniciando nó LAN..."}
            </div>
          </div>
        </div>
        <StatusBadge label={nodeInfo?.status ?? "Iniciando"} />
      </header>

      <section className="card">
        <div className="card-title">Nó Local (mDNS / Noise)</div>
        <div className="meta-row">
          <span>Porta TCP</span>
          <span className="meta-value">
            {nodeInfo?.listening_port ? String(nodeInfo.listening_port) : "Aguardando..."}
          </span>
        </div>
        <div className="meta-row">
          <span>SQLite</span>
          <span className="meta-value">
            {status ? `v${status.sqlite_schema_version}` : "..."}
          </span>
        </div>
      </section>

      <section className="card" style={{ flex: 1, minHeight: 0 }}>
        <div className="card-title">Computadores na LAN ({peers.length})</div>
        {peers.length === 0 ? (
          <div className="brand-subtitle">
            Nenhum outro nó LiAura detectado na rede local ainda.
          </div>
        ) : (
          <ul className="peer-list">
            {peers.map((peer) => (
              <li key={peer.peer_id} className="peer-item">
                <div>
                  <div className="meta-value" style={{ fontSize: "12px" }}>
                    {peer.short_peer_id}
                  </div>
                  <div className="brand-subtitle">
                    {peer.addresses[0] ?? "Endereço pendente"}
                  </div>
                </div>
                <button
                  type="button"
                  className="btn-secondary"
                  onClick={() =>
                    void openSecondaryWindow(
                      peer.peer_id.slice(0, 32),
                      `LiAura — ${peer.short_peer_id}`
                    )
                  }
                >
                  Conversar
                </button>
              </li>
            ))}
          </ul>
        )}
      </section>

      <section className="card">
        <div className="card-title">Conexão Manual (Fallback LAN)</div>
        <form className="manual-form" onSubmit={(e) => void handleManualConnect(e)}>
          <input
            type="text"
            className="text-input"
            placeholder="IP:Porta (ex: 192.168.1.10:4001)"
            value={manualAddr}
            onChange={(e) => setManualAddr(e.target.value)}
          />
          <button type="submit" className="btn-primary">
            Conectar
          </button>
        </form>
        <button type="button" className="btn-secondary" onClick={handleOpenSecondary}>
          Abrir Janela Secundária
        </button>
        {feedback && <div className="brand-subtitle">{feedback}</div>}
      </section>

      <footer className="footer-note">
        Tauri 2 + libp2p (mDNS/Noise) • 100% Offline
      </footer>
    </main>
  );
}
