# Guia de Compilação e Assinatura — Windows (10/11)

> **Status:** Configurado e pronto para build nativo em Windows (ainda não compilado nem testado em hardware Windows).

## 1. Pré-requisitos no Windows
- **Rust (MSVC):** `rustup-init.exe` com target `x86_64-pc-windows-msvc`.
- **Visual Studio Build Tools 2022:** Carga de trabalho *Desktop development with C++* + Windows 10/11 SDK.
- **Node.js 22 LTS** e **pnpm 12+**.
- **WebView2:** Já nativo no Windows 11; no Windows 10 o instalador NSIS/MSI usa `downloadBootstrapper` configurado em `src-tauri/tauri.conf.json`.

## 2. Comandos de Build
```powershell
pnpm install
pnpm tauri build --bundles nsis,msi
```
Artefatos esperados:
- `src-tauri/target/release/bundle/nsis/LiAura Messenger_1.0.0-rc.1_x64-setup.exe`
- `src-tauri/target/release/bundle/msi/LiAura Messenger_1.0.0-rc.1_x64_en-US.msi`

## 3. Assinatura Digital (Authenticode)
Para evitar bloqueios do Windows Defender SmartScreen em distribuição comercial, assinar os binários e instaladores com certificado EV/OV via `signtool.exe` (SHA-256 + timestamp RFC 3161).
