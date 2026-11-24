# Relatório da Missão 027 — Empacotamento Linux e Configuração Windows

**Data:** 2026-11-24  
**Coordenação:** Aura  
**Executor:** Gemini / Antigravity  
**Branch:** `mission-027`

## 1. Escopo Definido

- Configurar metadados comerciais (`1.0.0-rc.1`, `br.com.liaura.messenger`, `SocialNetworking`, targets `deb`, `nsis`, `msi`, `downloadBootstrapper` WebView2) em `src-tauri/tauri.conf.json`.
- Criar guia técnico de compilação e assinatura Authenticode para Windows em `docs/BUILD-WINDOWS.md`.
- Gerar pacote `.deb` real no Ubuntu via `pnpm tauri build --bundles deb`.

## 2. Artefato Linux Gerado

- **Arquivo:** `/home/cesar/Projetos/LiAura-Messenger/src-tauri/target/release/bundle/deb/LiAura Messenger_1.0.0-rc.1_amd64.deb` (`5.85 MiB`)
- **SHA-256:** `a2d74a0ae8c38c66d1199fc03cef84ccf771ceca6c386c6f4a920c83a3c724dc`

## 3. Resultado

- **GO** — Missão 027 validada para prosseguir à Missão 028.
