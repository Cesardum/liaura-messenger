# Arquitetura e Auditoria Técnica — LiAura Messenger

## 1. Inventário do Ambiente Auditado (2026-11-24)

- **Sistema Operacional:** Ubuntu 24.04 LTS (Linux x86_64), 151 GB livres em `/dev/nvme0n1p1`.
- **Ferramentas disponíveis:**
  - `git` 2.43.0
  - `node` v22.23.3 / `npm` 10.9.9 / `pnpm` 12.9.1
  - `python3` 3.12.3
  - `gcc` / `g++` 13.3.0
  - `pkg-config` 1.8.1, `cmake` 3.28.3
  - `openssl` (headers de desenvolvimento presentes)
- **Pendências identificadas para Missão 002 (não instaladas na 001 por política):**
  - `rustc` / `cargo` (instalação via `rustup`).
  - Bibliotecas de sistema Linux para Tauri 2: `libwebkit2gtk-4.1-dev`, `libgtk-3-dev`, `libayatana-appindicator3-dev`, `librsvg2-dev`, `libxdo-dev`.

## 2. Auditoria da Arquitetura Candidata

| Camada | Tecnologia | Parecer | Justificativa Técnica e Licença |
| :--- | :--- | :--- | :--- |
| **Desktop Shell** | **Tauri 2** | **APROVADA** | Binário nativo leve (~10-20 MB), usa WebView do SO (WebView2 no Windows, WebKitGTK no Linux), sem barras de navegador, suporte nativo a múltiplas janelas independentes e bandeja do sistema. Licença **MIT / Apache-2.0**. |
| **UI Frontend** | **React 19 + TypeScript + Vite** | **APROVADA** | Ecossistema maduro, tipagem estrita, excelente para múltiplas janelas e componentes reativos. Licença **MIT**. |
| **Núcleo Nativo** | **Rust** | **APROVADA** | Segurança de memória, alto desempenho para I/O assíncrono (Tokio), criptografia e transferência de arquivos. Licença **MIT / Apache-2.0**. |
| **Rede P2P** | **rust-libp2p** | **APROVADA** | Pilha modular (TCP, Yamux, Noise, mDNS, Request-Response, Gossipsub). Elimina necessidade de servidor central na LAN. Licença **MIT**. |
| **Descoberta LAN** | **mDNS (via libp2p-mdns)** | **APROVADA COM FALLBACK** | Descoberta automática zero-configuração na mesma sub-rede. Exige fallback manual (`IP:porta`) para redes com Client Isolation ou bloqueio UDP 5353. |
| **Criptografia de Transporte** | **Noise Protocol (XX)** | **APROVADA** | Autenticação mútua com chaves Ed25519 e sigilo perfeito futuro (forward secrecy). Padrão no libp2p. |
| **Armazenamento Local** | **SQLite (`rusqlite` / `sqlx`)** | **APROVADA** | Banco embarcado ACID, zero configuração, suporte FTS5 para busca rápida em histórico. Licença **Public Domain / MIT**. |
| **Áudio/Vídeo Futuro** | **WebRTC** | **APROVADA (Fase 4)** | Padrão para mídia em tempo real; sinalização SDP/ICE trafegará diretamente sobre o canal libp2p já autenticado na LAN, sem servidor STUN/TURN externo obrigatório na mesma rede. |

## 3. Desafios de Rede LAN e Mitigações

1. **Firewalls (Windows Defender Firewall / UFW / nftables):**
   - *Risco:* Bloqueio de porta TCP P2P e UDP 5353 (mDNS).
   - *Solução:* Usar porta TCP configurável/dinâmica com solicitação clara de permissão no instalador Windows (NSIS/MSI) e documentação para UFW no Linux; suporte a conexão direta manual por `IP:porta`.
2. **Isolamento de Clientes Wi-Fi (AP/Client Isolation):**
   - *Risco:* Roteadores corporativos ou de convidados bloqueiam tráfego direto entre estações Wi-Fi e multicast mDNS.
   - *Solução:* Detectar falha de descoberta e orientar usuário; no modo Empresarial (Fase 5), o servidor empresarial opcional atua como diretório e relay autorizado.
3. **Múltiplas Interfaces de Rede (VPN, Docker, VirtualBox):**
   - *Risco:* mDNS anunciar IP de interface virtual inacessível na LAN física.
   - *Solução:* Filtrar interfaces virtuais/loopback na camada de anúncio e priorizar interfaces físicas ativas.

## 4. Compilação e Distribuição (Windows e Linux)

- **Linux:** Build nativo no Ubuntu gera `.deb` e `.AppImage`.
- **Windows:** Tauri 2 suporta build nativo no Windows (`.msi` e `.exe` NSIS com WebView2 bootstrapper) ou via CI (GitHub Actions) / cross-compilation controlada. Recomenda-se build nativo Windows para assinatura e testes reais de instalador na Fase 7.

## 5. Modos de Funcionamento

- **Modo LAN (Padrão):** 100% offline/local, P2P direto, sem servidor.
- **Modo Empresarial (Fase 5):** Servidor opcional para diretório, departamentos, políticas e roteamento entre sub-redes.
- **Modo Online (Pós-1.0):** Arquitetura preparada para relay/rendezvous e integração futura com `liaura.com.br`, sem acoplamento no núcleo LAN.
