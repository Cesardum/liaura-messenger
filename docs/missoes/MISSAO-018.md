# Relatório da Missão 018 — Notificações Nativas, Bandeja do Sistema e Autostart Opcional

**Data:** 2026-11-24  
**Coordenação:** Aura  
**Executor:** Gemini / Antigravity  
**Branch:** `mission-018`

## 1. Escopo Definido

- Implementar bandeja do sistema (`src-tauri/src/tray/mod.rs`) com `TrayIconBuilder` do Tauri 2, menu contextual (*Abrir LiAura Messenger*, *Sair completamente*) e minimização para a bandeja ao fechar a janela `main`.
- Implementar regra `should_suppress_notification` suprimindo alertas quando o usuário está `busy` ou o remetente está `blocked`.

## 2. Testes Realizados

- `pnpm typecheck`, `pnpm lint`, `pnpm test` (4/4), `pnpm build`: **PASSOU**
- `cargo fmt --check`, `cargo check`, `cargo test` (18/18, incluindo `suppresses_notifications_for_busy_or_blocked`), `cargo clippy -- -D warnings`: **PASSOU**

## 3. Resultado Proposto

- **GO** para a **Missão 019** — aguardando auditoria e autorização formal da Aura.
