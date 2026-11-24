import { StatusBadge } from "../components/StatusBadge";
import { closeCurrentWindow } from "../services/tauriBridge";

interface SecondaryWindowProps {
  windowLabel: string;
}

export function SecondaryWindow({ windowLabel }: SecondaryWindowProps) {
  return (
    <main className="app-shell">
      <header className="brand-header">
        <div className="brand-title">
          <div className="brand-avatar">LA</div>
          <div>
            <div className="brand-name">Janela Independente</div>
            <div className="brand-subtitle">ID: {windowLabel}</div>
          </div>
        </div>
        <StatusBadge label="Isolada" />
      </header>

      <section className="card">
        <div className="card-title">Prova Técnica — Multi-Janela</div>
        <p className="brand-subtitle" style={{ lineHeight: 1.5 }}>
          Esta janela é independente da janela principal (<code>main</code>) e serve como
          fundação técnica para as futuras janelas individuais de conversação.
        </p>
        <button
          type="button"
          className="btn-secondary"
          onClick={() => void closeCurrentWindow()}
        >
          Fechar esta janela
        </button>
      </section>

      <footer className="footer-note">
        Fechar esta janela não encerra o LiAura Messenger.
      </footer>
    </main>
  );
}
