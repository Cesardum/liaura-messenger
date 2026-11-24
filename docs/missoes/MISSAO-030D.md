# Relatório da Missão Complementar 030D — Identidade P2P por Conta e Ações LAN

**Data:** 2026-11-24  
**Coordenação:** Aura  
**Executor:** Gemini / Antigravity  
**Branch:** `mission-030d` -> `main`

## 1. Correções Aplicadas

1. **Identidade P2P Isolada por Conta (`src-tauri/src/lib.rs` & `discovery/mod.rs`):**
   - Removida a inicialização global do `Swarm` no `setup`; substituída por `SessionState { discovery: Mutex<Option<DiscoveryState>> }`.
   - `login_local_account` e `register_local_account` iniciam o `Swarm` exclusivamente com `<base_dir>/accounts/<account_id>/identity.key` e `liaura.db`, garantindo `PeerId` único por conta.
   - `logout_local_account` envia `DiscoveryCommand::Shutdown` encerrando o `Swarm` anterior.
2. **Ações Diretas na Lista LAN (`MainWindow.tsx`):**
   - Adicionados botões **`+ Adicionar`** (`sendFriendRequest`) e **`Mensagem`** (`openSecondaryWindow`) em cada card de **Descobertos na Rede Local (LAN)**.

## 2. Testes e Build

- `pnpm typecheck`, `pnpm lint`, `pnpm test` (4/4), `pnpm build`: **PASSOU**
- `cargo fmt --check`, `cargo check`, `cargo test` (34/34, incluindo isolamento de `PeerId` entre duas contas), `cargo clippy -- -D warnings`: **PASSOU**
- `pnpm tauri build --bundles deb`: **PASSOU**
