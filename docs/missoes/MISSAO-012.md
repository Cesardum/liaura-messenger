# Relatório da Missão 012 — Mensagens Privadas, Recibos de Entrega e Leitura

**Data:** 2026-11-24  
**Coordenação:** Aura  
**Executor:** Gemini / Antigravity  
**Branch:** `mission-012`

## 1. Escopo Definido

- Estender `p2p_messages` no SQLite (`src-tauri/src/storage/mod.rs`) com `read_at_ms` e função `mark_p2p_messages_read`.
- Expor comando Tauri `mark_messages_read` emitindo `p2p://messages-read`.
- Atualizar `SecondaryWindow.tsx` para exibir estados `✓ Enviada`, `✓✓ Entregue via Noise` e `✓✓ Lida` (em dourado LiAura).

## 2. Testes Realizados

- `pnpm typecheck`, `pnpm lint`, `pnpm test` (2/2), `pnpm build`: **PASSOU**
- `cargo fmt --check`, `cargo check`, `cargo test` (13/13, incluindo transição `delivered` -> `read`), `cargo clippy -- -D warnings`: **PASSOU**

## 3. Resultado Proposto

- **GO** para a **Missão 013** — aguardando auditoria e autorização formal da Aura.
