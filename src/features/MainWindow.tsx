import { useEffect, useState } from "react";
import { StatusBadge } from "../components/StatusBadge";
import {
  fetchAppStatus,
  openSecondaryWindow,
  subscribeWindowRegistry,
  type AppStatus,
} from "../services/tauriBridge";

export function MainWindow() {
  const [status, setStatus] = useState<AppStatus | null>(null);
  const [openWindows, setOpenWindows] = useState<string[]>(["main"]);
  const [feedback, setFeedback] = useState<string>("");

  useEffect(() => {
    let active = true;
    fetchAppStatus()
      .then((data) => {
        if (!active) return;
        setStatus(data);
        setOpenWindows(data.open_windows);
      })
      .catch((err) => {
        if (!active) return;
        setFeedback(`Erro ao consultar núcleo: ${String(err)}`);
      });

    let unlisten: (() => void) | undefined;
    subscribeWindowRegistry((windows) => {
      if (active) setOpenWindows(windows);
    }).then((fn) => {
      unlisten = fn;
    });

    return () => {
      active = false;
      if (unlisten) unlisten();
    };
  }, []);

  const handleOpenSecondary = async () => {
    try {
      const res = await openSecondaryWindow(
        "prova_tecnica",
        "LiAura Messenger — Janela Secundária"
      );
      setFeedback(
        res.created
          ? `Janela ${res.label} aberta.`
          : `Janela ${res.label} focada (sem duplicação).`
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
            <div className="brand-subtitle">Fundação Desktop • Missão 002</div>
          </div>
        </div>
        <StatusBadge label="Núcleo Ativo" />
      </header>

      <section className="card">
        <div className="card-title">Estado do Núcleo Nativo</div>
        <div className="meta-row">
          <span>Versão</span>
          <span className="meta-value">{status ? status.version : "Carregando..."}</span>
        </div>
        <div className="meta-row">
          <span>SQLite Schema</span>
          <span className="meta-value">
            {status ? `v${status.sqlite_schema_version}` : "Verificando..."}
          </span>
        </div>
        <div className="meta-row">
          <span>Identificador</span>
          <span className="meta-value">main</span>
        </div>
      </section>

      <section className="card">
        <div className="card-title">Gerenciamento de Janelas</div>
        <div className="window-pill-list">
          {openWindows.map((label) => (
            <span key={label} className="window-pill">
              {label}
            </span>
          ))}
        </div>
        <button type="button" className="btn-primary" onClick={handleOpenSecondary}>
          Abrir Janela Secundária
        </button>
        {feedback && <div className="brand-subtitle">{feedback}</div>}
      </section>

      <footer className="footer-note">
        Arquitetura Tauri 2 + Rust + React • Offline-first
      </footer>
    </main>
  );
}
