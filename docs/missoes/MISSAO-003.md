# Relatório da Missão 003 — Descoberta Automática na Rede Local (mDNS + Fallback Manual)

**Data:** 2026-11-24  
**Coordenação:** Aura  
**Executor:** Gemini / Antigravity  
**Branch:** `mission-003`

## 1. Escopo Definido

- Implementar motor `rust-libp2p` (`0.55.0`) com transporte TCP, multiplexação Yamux, criptografia/autenticação mútua Noise e comportamento `mdns::tokio::Behaviour`.
- Suportar porta TCP dinâmica (`/ip4/0.0.0.0/tcp/0`) ou configurável via `LIAURA_P2P_PORT`.
- Implementar fallback manual por `IP:PORTA` (ou `Multiaddr`) com validação estrita em `parse_manual_address`.
- Expor comandos Tauri (`get_local_node_info`, `get_discovered_peers`, `add_manual_peer`) e eventos em tempo real (`lan://peer-discovered`, `lan://peer-expired`).
- Atualizar a janela principal compacta para exibir o nó local, pares descobertos na LAN e formulário de conexão manual.

## 2. Testes Realizados e Resultados

| Verificação | Comando | Resultado |
| :--- | :--- | :--- |
| TypeScript | `pnpm typecheck` | **PASSOU** |
| ESLint | `pnpm lint` | **PASSOU** |
| Testes Frontend | `pnpm test` | **PASSOU** (1/1) |
| Build Frontend | `pnpm build` | **PASSOU** |
| Formatação Rust | `cargo fmt --check` | **PASSOU** |
| Compilação Rust | `cargo check` | **PASSOU** |
| Testes Unitários Rust | `cargo test` | **PASSOU** (5/5: `discovery::tests::*`, `storage::tests::*`, `window_manager::tests::*`) |
| Linter Rust | `cargo clippy -- -D warnings` | **PASSOU** (0 warnings) |
| Build Desktop Linux | `pnpm tauri build --no-bundle` | **PASSOU** |

## 3. Evidência do Teste Real com Duas Instâncias Simultâneas

Executadas duas instâncias do binário `/home/cesar/Projetos/LiAura-Messenger/src-tauri/target/release/liaura-messenger` nas portas `41001` e `41002`:

- **Instância A** (`12D3KooWSZ49XLS6cq6Tp7aTDKUfyoxDPaCkWztFjaK1R4Loktis`, TCP `41001`) detectou via mDNS:
  `12D3KooWHMp24RQoD9rwuW7vFJrLF8Gt4XYb7t6fZurx2gMtDXc9` em `/ip4/10.0.0.107/tcp/41002` (e interfaces locais).
- **Instância B** (`12D3KooWHMp24RQoD9rwuW7vFJrLF8Gt4XYb7t6fZurx2gMtDXc9`, TCP `41002`) detectou via mDNS:
  `12D3KooWSZ49XLS6cq6Tp7aTDKUfyoxDPaCkWztFjaK1R4Loktis` em `/ip4/10.0.0.107/tcp/41001`.
- Ambas as instâncias foram encerradas após o teste.

## 4. Resultado Proposto

- **GO** para a **Missão 004** (aguardando auditoria e autorização formal da Aura).
