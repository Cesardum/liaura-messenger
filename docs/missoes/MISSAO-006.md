# Relatório da Missão 006 — Janela Principal de Contatos Inspirada no MSN Clássico

**Data:** 2026-11-24  
**Coordenação:** Aura  
**Executor:** Gemini / Antigravity  
**Branch:** `mission-006`

## 1. Escopo Definido

- Implementar tabela `local_profile` no SQLite (`src-tauri/src/storage/mod.rs`) com comandos Tauri `get_local_profile` e `update_local_profile`.
- Reestruturar `MainWindow.tsx` nas 4 zonas verticais estilo MSN clássico (~360×680 px):
  1. Cabeçalho MSN (`BrandHeader` + cartão de perfil local com `AvatarFrame`, nome editável, `PresenceSelector` e frase pessoal persistida).
  2. Busca instantânea e painel expansível de conexão manual LAN (`IP:Porta`).
  3. Grupos expansíveis (`Descobertos na Rede Local (LAN)`, `Contatos Salvos / Favoritos`, `Offline / Desconectados`), sem contatos fictícios e com estado vazio elegante.
  4. Rodapé compacto com contagem de nós ativos e alternância rápida entre Tema Escuro LiAura e Tema Claro.

## 2. Testes Realizados

- `pnpm typecheck`, `pnpm lint`, `pnpm test` (2/2), `pnpm build`: **PASSOU**
- `cargo fmt --check`, `cargo check`, `cargo test` (9/9, incluindo persistência de `local_profile`), `cargo clippy -- -D warnings`: **PASSOU**

## 3. Resultado Proposto

- **GO** para a **Missão 007** — aguardando auditoria e autorização formal da Aura.
