# Relatório da Missão Complementar 030I — Persistência de Avatar e Card de Solicitações

**Data:** 2026-11-24  
**Coordenação:** Aura  
**Executor:** Gemini / Antigravity  
**Branch:** `mission-030i` -> `main`

## 1. Correções Aplicadas

1. **Persistência Real da Foto (`storage/mod.rs`):** Adicionada coluna `avatar_data_url` na tabela `local_profile` com migração idempotente (`ALTER TABLE`) e leitura/gravação real em `get_local_profile` / `update_local_profile`.
2. **Compressão e Limite P2P (`p2p/mod.rs` & `MainWindow.tsx`):** `MAX_PAYLOAD_BYTES` ampliado para `512 KB` e avatar comprimido em JPEG (`128×128 px`, `quality = 0.78`).
3. **Card de Solicitações Recebidas (`MainWindow.tsx`):** Seção **Solicitações Recebidas** no topo da lista com botões **Aceitar** e **Recusar** conectados a `respondFriendRequest` e `subscribeContactsUpdated`.

## 2. Testes e Build

- `pnpm typecheck`, `pnpm lint`, `pnpm test` (4/4), `pnpm build`: **PASSOU**
- `cargo fmt --check`, `cargo check`, `cargo test` (34/34), `cargo clippy -- -D warnings`: **PASSOU**
- `pnpm tauri build --bundles deb`: **PASSOU**
