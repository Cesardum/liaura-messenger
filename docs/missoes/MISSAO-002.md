# Relatório da Missão 002 — Fundação Executável do Aplicativo Desktop

**Data:** 2026-11-24  
**Coordenação:** Aura  
**Executor:** Gemini / Antigravity  
**Branch:** `mission-002`

## 1. Escopo Definido

- Preparar toolchain Rust (`rustup`, `rustc`, `cargo`, `clippy`, `rustfmt`) e bibliotecas Linux do Tauri 2.
- Criar estrutura modular (`src/`, `src-tauri/`, `tests/`).
- Construir janela principal compacta (`360 × 680`, título `LiAura Messenger`, identidade preliminar preto/roxo/dourado).
- Implementar gerenciamento de múltiplas janelas independentes (`open_secondary_window` com sanitização de ID e prevenção de duplicação).
- Inicializar banco SQLite local (`rusqlite` bundled) no `app_data_dir`.
- Configurar segurança Tauri 2 (CSP restrita e capabilities mínimas).

## 2. Dependências Instaladas e Versões

- **Rust stable:** `rustc 1.100.0`, `cargo 1.100.0` (instalado localmente via `rustup` em `~/.cargo/bin`).
- **Sistema Linux (autorizadas via `sudo apt-get install`):**
  - `webkit2gtk-4.1`: `2.52.6`
  - `gtk+-3.0`: `3.24.41`
  - `ayatana-appindicator3-0.1`: `0.5.90`
  - `librsvg-2.0`: `2.58.0`
  - `libxdo-dev`
- **Frontend (`pnpm`):**
  - `react` `19.3.1`, `react-dom` `19.3.1`, `@tauri-apps/api` `2.12.5`
  - `@tauri-apps/cli` `2.12.6`, `vite` `6.4.6`, `typescript` `5.9.3`, `vitest` `3.2.7`, `eslint` `9.39.5`

## 3. Comandos Executados e Resultados Reais dos Testes

| Verificação | Comando | Resultado |
| :--- | :--- | :--- |
| TypeScript | `pnpm typecheck` (`tsc --noEmit`) | **PASSOU** (0 erros) |
| ESLint | `pnpm lint` (`eslint src tests`) | **PASSOU** (0 erros/warnings) |
| Testes Unitários Frontend | `pnpm test` (`vitest run`) | **PASSOU** (1/1 teste em `tests/tauriBridge.test.ts`) |
| Build Frontend | `pnpm build` | **PASSOU** (`dist/` gerado em 1.46s) |
| Formatação Rust | `cargo fmt --check` | **PASSOU** |
| Compilação Rust | `cargo check` | **PASSOU** |
| Testes Unitários Rust | `cargo test` | **PASSOU** (2/2: `storage::tests::initializes_sqlite_schema_in_temp_dir`, `window_manager::tests::rejects_invalid_window_ids`) |
| Linter Rust | `cargo clippy -- -D warnings` | **PASSOU** (0 warnings) |
| Build Desktop Linux | `pnpm tauri build --no-bundle` | **PASSOU** (release em 1m 34s) |
| Execução Real | `liaura-messenger` no display `wayland-0` / `:0` | **PASSOU** (processo ativo sem erros no log; encerrado após medição) |

## 4. Caminho do Executável e Consumo Inicial

- **Executável Release:** `/home/cesar/Projetos/LiAura-Messenger/src-tauri/target/release/liaura-messenger`
- **Consumo medido em execução:**
  - Processo principal (`liaura-messenger`): `RSS = 186.6 MB`, `CPU = 5.6%` (logo após abertura).
  - Processo WebView (`WebKitWebProcess`): `RSS = 236.2 MB`, `CPU = 15.6%` (logo após abertura).

## 5. Limitações Conhecidas e Pendências

- **Evidências Visuais Automáticas:** A ferramenta MCP `desktop_screenshot` falhou com erro de protocolo (`invalid character 'P' looking for beginning of value`) e não há utilitários CLI de captura (`grim`, `scrot`, `gnome-screenshot`) instalados no sistema. Nenhuma imagem artificial foi gerada; a validação visual interativa da janela secundária pode ser complementada manualmente no desktop.
- **Pendências para Windows:** Compilação nativa no Windows (WebView2 + `.msi`/`.exe` NSIS) ainda não executada; prevista para a Fase 7 (Missão 027).

## 6. Resultado Proposto

- **GO** para a **Missão 003** (aguardando auditoria e autorização formal da Aura).
