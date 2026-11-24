# Guia de Implantação Empresarial — LiAura Messenger

## 1. Modos de Operação
- **Modo LAN Puro (`lan_peer`):** Padrão, zero servidor, descoberta mDNS + P2P Noise.
- **Modo Empresarial (`managed_server`):** Opcional, utiliza o servidor self-hosted na intranet para diretório corporativo (`/api/v1/org/directory`), registro por token (`/api/v1/org/register-node`) e políticas RBAC.

## 2. Políticas de Segurança e Backup
- Administradores (`role = admin`) podem restringir extensões perigosas (`.exe`, `.bat`, `.cmd`, `.ps1`, `.vbs`), limitar tamanho de arquivos e isolar a rede contra pares externos.
- Backups consistentes (`.liaurabak` + manifesto SHA-256) podem ser exportados sem expor a chave privada `identity.key`.
