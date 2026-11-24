# Relatório da Missão 009 — Perfis e Identidades Criptográficas Permanentes

**Data:** 2026-11-24  
**Coordenação:** Aura  
**Executor:** Gemini / Antigravity  
**Branch:** `mission-009`

## 1. Escopo Definido

- Persistência do `Keypair` Ed25519 em `identity.key` fora do repositório (`app_data_dir`, com suporte a `LIAURA_IDENTITY_SEED` para testes multi-instância).
- Geração e parsing do **Código de Convite LiAura** (`liaura://invite/<peer_id>?fp=<sha256_prefix>`) em `src-tauri/src/identity/mod.rs`.
- Extensão de `LocalProfile` com `avatar_data_url` (limite de 128 KB validado), `email` opcional e `email_verified = false` explícito no modo offline.
- Comando Tauri `get_invite_code`.

## 2. Testes Realizados

- `pnpm typecheck`, `pnpm lint`, `pnpm test` (2/2), `pnpm build`: **PASSOU**
- `cargo fmt --check`, `cargo check`, `cargo test` (12/12, incluindo `persists_peer_id_across_reloads`, `builds_and_parses_invite_code`, `rejects_oversized_avatar`), `cargo clippy -- -D warnings`: **PASSOU**

## 3. Resultado

- **GO** — Missão 009 validada para prosseguir à Missão 010.
