# Manual do Usuário — LiAura Messenger

## 1. Instalação
- **Linux (Ubuntu/Debian):** Instale o pacote `.deb` com `sudo apt install ./LiAura\ Messenger_1.0.0-rc.1_amd64.deb`.
- **Windows (10/11):** Execute o instalador `.exe` (NSIS) ou `.msi`.

## 2. Primeiro Acesso e Perfil
- Ao abrir o aplicativo, sua identidade criptográfica **Ed25519** é gerada localmente.
- Edite seu **Nome de Exibição**, **Frase Pessoal** e **Status** (*Online*, *Ocupado*, *Ausente*, *Invisível*) diretamente no cabeçalho da janela principal.
- Compartilhe seu **Código de Convite LiAura** clicando no identificador no topo.

## 3. Contatos, Conversas e Arquivos na LAN
- Computadores na mesma rede aparecem automaticamente em **Descobertos na Rede Local (LAN)** via mDNS.
- Caso a rede bloqueie mDNS, clique em **+ IP** e informe `IP:Porta`.
- Clique em qualquer contato para abrir uma janela de conversa independente com emoticons, aviso de atenção (*Nudge*) e transferência direta de arquivos com verificação **SHA-256**.
