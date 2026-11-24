# Relatório da Missão Complementar 030M — Broadcast de Perfil e Avatar no Chat

**Data:** 2026-11-24  
**Coordenação:** Aura  
**Executor:** Gemini / Antigravity  
**Branch:** `mission-030m` -> `main`

## 1. Correções Aplicadas

1. **Broadcast de Perfil (`discovery/mod.rs` & `lib.rs`):** Adicionado `DiscoveryCommand::BroadcastProfile` disparado em `update_local_profile` para propagar nome e foto para todos os pares conhecidos.
2. **Fallback no Envelope de Chat (`lib.rs` & `discovery/mod.rs`):** `send_p2p_message` anexa `profile_name` e `profile_avatar` no envelope `chat`, atualizando `contacts.avatar_data_url` no destinatário ao receber qualquer mensagem.

## 2. Testes e Build

- `pnpm typecheck`, `pnpm lint`, `pnpm test` (4/4), `pnpm build`: **PASSOU**
- `cargo fmt --check`, `cargo check`, `cargo test` (34/34), `cargo clippy -- -D warnings`: **PASSOU**
- `pnpm tauri build --bundles deb`: **PASSOU**
