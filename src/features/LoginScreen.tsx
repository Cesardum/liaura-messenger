import { useEffect, useState, type FormEvent } from "react";
import { AvatarFrame, BrandHeader, GlassCard, LiAuraButton, LiAuraInput } from "../components";
import {
  listLocalAccounts,
  loginLocalAccount,
  registerLocalAccount,
  type LocalAccountSummary,
} from "../services/tauriBridge";

interface LoginScreenProps {
  onAuthenticated: (account: LocalAccountSummary) => void;
}

export function LoginScreen({ onAuthenticated }: LoginScreenProps) {
  const [mode, setMode] = useState<"login" | "register">("login");
  const [accounts, setAccounts] = useState<LocalAccountSummary[]>([]);
  const [username, setUsername] = useState("");
  const [displayName, setDisplayName] = useState("");
  const [password, setPassword] = useState("");
  const [confirmPassword, setConfirmPassword] = useState("");
  const [rememberLast, setRememberLast] = useState(true);
  const [error, setError] = useState("");

  useEffect(() => {
    listLocalAccounts()
      .then((list) => {
        setAccounts(list);
        const last = localStorage.getItem("liaura_last_username");
        if (last && list.some((a) => a.username === last)) {
          setUsername(last);
        } else if (list.length > 0) {
          setUsername(list[0].username);
        } else {
          setMode("register");
        }
      })
      .catch(() => {});
  }, []);

  const handleLogin = async (e: FormEvent) => {
    e.preventDefault();
    setError("");
    try {
      const acc = await loginLocalAccount(username, password);
      if (rememberLast) {
        localStorage.setItem("liaura_last_username", acc.username);
      } else {
        localStorage.removeItem("liaura_last_username");
      }
      onAuthenticated(acc);
    } catch (err) {
      setError(String(err));
    }
  };

  const handleRegister = async (e: FormEvent) => {
    e.preventDefault();
    setError("");
    if (password !== confirmPassword) {
      setError("As senhas não conferem.");
      return;
    }
    try {
      const acc = await registerLocalAccount(username, displayName, password);
      if (rememberLast) {
        localStorage.setItem("liaura_last_username", acc.username);
      }
      onAuthenticated(acc);
    } catch (err) {
      setError(String(err));
    }
  };

  return (
    <main className="app-shell">
      <BrandHeader subtitle="Contas Locais Offline • Argon2id" statusLabel="Seguro" />

      <div style={{ display: "flex", gap: "6px" }}>
        <LiAuraButton
          variant={mode === "login" ? "primary" : "secondary"}
          size="sm"
          style={{ flex: 1 }}
          onClick={() => {
            setMode("login");
            setError("");
          }}
        >
          Entrar
        </LiAuraButton>
        <LiAuraButton
          variant={mode === "register" ? "primary" : "secondary"}
          size="sm"
          style={{ flex: 1 }}
          onClick={() => {
            setMode("register");
            setError("");
          }}
        >
          Criar Nova Conta
        </LiAuraButton>
      </div>

      {mode === "login" ? (
        <GlassCard accent>
          <div className="card-title">Contas Cadastradas neste PC</div>
          {accounts.length > 0 && (
            <div style={{ display: "flex", flexDirection: "column", gap: "6px" }}>
              {accounts.map((acc) => (
                <button
                  key={acc.account_id}
                  type="button"
                  className="peer-item"
                  onClick={() => setUsername(acc.username)}
                  style={{
                    borderColor:
                      username === acc.username ? "var(--gold-accent)" : "var(--border-soft)",
                  }}
                >
                  <div style={{ display: "flex", alignItems: "center", gap: "8px" }}>
                    <AvatarFrame
                      initials={acc.display_name}
                      size="sm"
                      avatarUrl={acc.avatar_data_url}
                    />
                    <div style={{ textAlign: "left" }}>
                      <div className="meta-value" style={{ fontSize: "12px" }}>
                        {acc.display_name}
                      </div>
                      <div className="brand-subtitle">@{acc.username}</div>
                    </div>
                  </div>
                </button>
              ))}
            </div>
          )}

          <form
            onSubmit={(e) => void handleLogin(e)}
            style={{ display: "flex", flexDirection: "column", gap: "8px", marginTop: "4px" }}
          >
            <LiAuraInput
              placeholder="Usuário"
              value={username}
              onChange={(e) => setUsername(e.target.value)}
            />
            <LiAuraInput
              type="password"
              placeholder="Senha"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
            />
            <label
              style={{
                display: "flex",
                alignItems: "center",
                gap: "6px",
                fontSize: "11px",
                color: "var(--text-secondary)",
              }}
            >
              <input
                type="checkbox"
                checked={rememberLast}
                onChange={(e) => setRememberLast(e.target.checked)}
              />
              Lembrar última conta selecionada
            </label>
            <LiAuraButton type="submit">Entrar</LiAuraButton>
          </form>
        </GlassCard>
      ) : (
        <GlassCard accent>
          <div className="card-title">Criar Nova Conta Local</div>
          <form
            onSubmit={(e) => void handleRegister(e)}
            style={{ display: "flex", flexDirection: "column", gap: "8px" }}
          >
            <LiAuraInput
              placeholder="Usuário (ex: ana.manha)"
              value={username}
              onChange={(e) => setUsername(e.target.value)}
            />
            <LiAuraInput
              placeholder="Nome de exibição (ex: Ana)"
              value={displayName}
              onChange={(e) => setDisplayName(e.target.value)}
            />
            <LiAuraInput
              type="password"
              placeholder="Senha (mín. 4 caracteres)"
              value={password}
              onChange={(e) => setPassword(e.target.value)}
            />
            <LiAuraInput
              type="password"
              placeholder="Confirmar senha"
              value={confirmPassword}
              onChange={(e) => setConfirmPassword(e.target.value)}
            />
            <LiAuraButton type="submit">Criar e Entrar</LiAuraButton>
          </form>
        </GlassCard>
      )}

      {error && (
        <div style={{ fontSize: "11px", color: "#fca5a5", padding: "0 4px" }}>{error}</div>
      )}

      <footer className="footer-note">
        Cada conta possui identidade Ed25519 e histórico SQLite isolados.
      </footer>
    </main>
  );
}
