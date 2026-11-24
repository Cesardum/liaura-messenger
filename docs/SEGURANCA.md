# Segurança, Identidade e Privacidade — LiAura Messenger

## 1. Identidade Criptográfica (Modo LAN)

- Cada instalação gera localmente um par de chaves **Ed25519**.
- O `PeerId` do libp2p e o identificador único do usuário são derivados criptograficamente da chave pública.
- **Armazenamento de Chaves:** Chave privada armazenada localmente com proteção via cofre do sistema operacional (Keyring/DPAPI quando disponível) ou arquivo local com permissões restritas (`0600`) e cifragem por senha mestra opcional.
- **Proteção contra Falsificação:** Todas as conexões P2P exigem handshake **Noise (XX)** autenticando o `PeerId` remoto. Mensagens e solicitações de amizade são verificadas contra a chave pública do par.
- **E-mail Opcional no Modo LAN:** Pode ser informado no perfil apenas como metadado informativo, sendo exibido explicitamente como **"Não verificado (Modo Offline)"**. É proibido simular verificação de e-mail offline.

## 2. Futuro Modo Online (Pós-1.0)

- Cadastro por e-mail com confirmação por **token de uso único e validade limitada**.
- Recuperação segura de conta e proteção contra cadastros automatizados.
- Integração futura planejada com o domínio `liaura.com.br`.

## 3. Transferência Segura de Arquivos

- **Aceite Explícito:** Nenhum arquivo é gravado em disco sem aceite do destinatário (ou regra explícita de confiança configurada).
- **Prevenção de Path Traversal:** Nomes de arquivos recebidos são sanitizados (remoção de `..`, `/`, `\`, caracteres de controle) antes de compor o caminho no diretório de destino.
- **Integridade:** Verificação obrigatória de hash **SHA-256** ao final da transferência; arquivos corrompidos ou adulterados são descartados/marcados como inválidos.
- **Limites e Quotas:** Controle de tamanho máximo configurável e proteção contra exaustão de disco.

## 4. Bloqueio e Controle de Acesso

- Usuários bloqueados têm suas conexões/mensagens rejeitadas na camada de protocolo antes de atingir a interface ou o banco de histórico.
