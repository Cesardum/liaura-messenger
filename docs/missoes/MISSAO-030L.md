# Relatório da Missão Complementar 030L — Alinhamento de Avatar e Broadcast

**Data:** 2026-11-24  
**Coordenação:** Aura  
**Executor:** Gemini / Antigravity  
**Branch:** `mission-030l` -> `main`

## 1. Correções Aplicadas

1. **Persistência de Avatar em `contacts` (`storage/mod.rs` & `discovery/mod.rs`):** Adicionada `update_contact_avatar` e chamada automática ao receber `kind = "profile"` com `profile_avatar`, emitindo `contacts://updated`.
2. **Sincronização na `SecondaryWindow.tsx`:** Adicionada escuta de `subscribeContactsUpdated` para atualizar `remoteName` e `remoteAvatar` em tempo real no cabeçalho do chat.

## 2. Testes e Build

- `pnpm typecheck`, `pnpm lint`, `pnpm test` (4/4), `pnpm build`: **PASSOU**
- `cargo fmt --check`, `cargo check`, `cargo test` (34/34), `cargo clippy -- -D warnings`: **PASSOU**
- `pnpm tauri build --bundles deb`: **PASSOU**
