# Relatório da Missão Complementar 030E — Correção PeerId P2P e Redesign MSN

**Data:** 2026-11-24  
**Coordenação:** Aura  
**Executor:** Gemini / Antigravity  
**Branch:** `mission-030e` -> `main`

## 1. Correções Aplicadas

1. **Bug `PeerId de destino inválido`:** Removido o truncamento `.slice(0, 32)` em `MainWindow.tsx` ao abrir `SecondaryWindow` e ampliado o limite de `sanitize_window_id` em `window_manager/mod.rs` para `128` caracteres, garantindo o roteamento com o `PeerId` completo.
2. **Redesign Estilo MSN Moderno:** Removido jargão técnico da tela principal e do cabeçalho do chat; adicionada barra de ferramentas interativa com os 16 emoticons autorais, botão **Chamar Atenção** (tremor + som) e avatar do usuário local ao lado da caixa de mensagem.

## 2. Testes e Build

- `pnpm typecheck`, `pnpm lint`, `pnpm test` (4/4), `pnpm build`: **PASSOU**
- `cargo fmt --check`, `cargo check`, `cargo test` (34/34), `cargo clippy -- -D warnings`: **PASSOU**
- `pnpm tauri build --bundles deb`: **PASSOU**
