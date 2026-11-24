# Relatório da Missão Complementar 030G — Nomes Reais LAN, Amizade P2P e Roteamento Bidirecional

**Data:** 2026-11-24  
**Coordenação:** Aura  
**Executor:** Gemini / Antigravity  
**Branch:** `mission-030g` -> `main`

## 1. Correções Aplicadas

1. **Nomes Reais na Lista LAN (`discovery/mod.rs` & `MainWindow.tsx`):** Envio automático de `kind = "profile"` em `ConnectionEstablished` e atualização imediata de `display_name` e `personal_message` nos cards LAN.
2. **Fluxo Completo de Amizade P2P (`lib.rs` & `discovery/mod.rs`):** `send_friend_request` e `respond_friend_request` propagam `friend_request` e `friend_accept` pela rede P2P e persistem no SQLite.
3. **Roteamento Bidirecional (`discovery/mod.rs`):** `swarm.add_peer_address(peer_id, remote_addr)` registrado em toda conexão estabelecida.

## 2. Testes e Build

- `pnpm typecheck`, `pnpm lint`, `pnpm test` (4/4), `pnpm build`: **PASSOU**
- `cargo fmt --check`, `cargo check`, `cargo test` (34/34), `cargo clippy -- -D warnings`: **PASSOU**
- `pnpm tauri build --bundles deb`: **PASSOU**
