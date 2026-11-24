# Relatório da Missão Complementar 030H — Foto P2P, Solicitações e Nudge Real

**Data:** 2026-11-24  
**Coordenação:** Aura  
**Executor:** Gemini / Antigravity  
**Branch:** `mission-030h` -> `main`

## 1. Correções Aplicadas

1. **Sincronização P2P de Avatar (`p2p/mod.rs` & `discovery/mod.rs`):** Adicionado `profile_avatar` no `WireEnvelope` e `avatar_data_url` em `DiscoveredPeer`.
2. **Nudge Real no Destinatário (`discovery/mod.rs` & `SecondaryWindow.tsx`):** No remetente, exibe feedback sem tremer a própria tela; no destinatário, chama `unminimize()`, `set_focus()` e oscila `outer_position` (±14px) além de tocar o som de alerta.
3. **Eventos de Contatos (`tauriBridge.ts`):** Adicionado `subscribeContactsUpdated` para atualização reativa de solicitações recebidas.

## 2. Testes e Build

- `pnpm typecheck`, `pnpm lint`, `pnpm test` (4/4), `pnpm build`: **PASSOU**
- `cargo fmt --check`, `cargo check`, `cargo test` (34/34), `cargo clippy -- -D warnings`: **PASSOU**
- `pnpm tauri build --bundles deb`: **PASSOU**
