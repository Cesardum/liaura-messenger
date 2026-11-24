# Relatório da Missão Complementar 030K — Propagação de Avatar e Limpeza LAN

**Data:** 2026-11-24  
**Coordenação:** Aura  
**Executor:** Gemini / Antigravity  
**Branch:** `mission-030k` -> `main`

## 1. Correções Aplicadas

1. **Propagação Completa de `profile_avatar` (`discovery/mod.rs`, `lib.rs`, `storage/mod.rs`):** Envio de `avatar_data_url` nos envelopes `profile` e `friend_request`, com `COALESCE(excluded.avatar_data_url, contacts.avatar_data_url)` no SQLite.
2. **Ocultação de Duplicados LAN (`MainWindow.tsx`):** Pares já presentes em `contacts` são filtrados da lista **Descobertos na Rede Local (LAN)**.

## 2. Testes e Build

- `pnpm typecheck`, `pnpm lint`, `pnpm test` (4/4), `pnpm build`: **PASSOU**
- `cargo fmt --check`, `cargo check`, `cargo test` (34/34), `cargo clippy -- -D warnings`: **PASSOU**
- `pnpm tauri build --bundles deb`: **PASSOU**
