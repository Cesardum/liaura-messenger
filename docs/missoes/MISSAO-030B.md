# Relatório da Missão Complementar 030B — Correção Visual e UX da Janela Principal

**Data:** 2026-11-24  
**Coordenação:** Aura  
**Executor:** Gemini / Antigravity  
**Branch:** `mission-030b` -> `main`

## 1. Correções Aplicadas

1. **Contraste do Seletor de Status (`PresenceSelector.tsx`):** Substituído `<select>` nativo por dropdown customizado em React (`#12121A`, borda `#D4AF37`, texto `#F8FAFC`, bolinha de status, fechamento por clique externo ou `Esc`).
2. **Upload de Foto de Perfil (`AvatarFrame.tsx` & `MainWindow.tsx`):** Avatar clicável com ícone de câmera no hover, seletor de imagem (`png/jpeg/webp`), redimensionamento para `160×160 px` via `<canvas>` e persistência imediata em `update_local_profile`.
3. **Painel de Convite e Adição de Contatos (`MainWindow.tsx`):** Botões visíveis `Meu Convite` (copia `get_invite_code` com feedback `"Convite copiado!"`) e `+ Adicionar` (painel com campo para Código de Convite LiAura e fallback `IP:Porta`).

## 2. Testes e Build

- `pnpm typecheck`, `pnpm lint`, `pnpm test` (4/4), `pnpm build`: **PASSOU**
- `cargo fmt --check`, `cargo check`, `cargo test` (33/33), `cargo clippy -- -D warnings`: **PASSOU**
- `pnpm tauri build --bundles deb`: **PASSOU**
