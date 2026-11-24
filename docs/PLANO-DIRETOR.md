# Plano Diretor Oficial — LiAura Messenger (30 Missões)

Este documento estabelece o roteiro completo de 30 missões divididas em 8 fases, com objetivos e critérios objetivos de aprovação (`GO`/`NO-GO`). Correções pós-missão recebem numeração complementar (`007A`, `007B`), preservando a estrutura original.

---

## Fase 1 — Fundação e viabilidade

### Missão 001 — Auditoria técnica, arquitetura, dependências e licenças
- **Objetivo:** Inventariar o ambiente, definir diretório e repositório Git independente, auditar arquitetura candidata, licenças, rede LAN, segurança, compilação Windows/Linux e documentar o plano diretor.
- **Critério de Aprovação:** Repositório Git criado em `/home/cesar/Projetos/LiAura-Messenger`; toda a documentação permanente criada e commitada; auditoria técnica baseada em evidências reais do ambiente; parecer de viabilidade e riscos documentado.

### Missão 002 — Criação do projeto-base Tauri, Rust, React e TypeScript
- **Objetivo:** Instalar toolchain Rust e dependências de sistema Linux para Tauri 2 (com autorização), criar o esqueleto Tauri 2 + React + TypeScript + SQLite local e validar build/execução sem barras de navegador.
- **Critério de Aprovação:** Aplicação desktop abre em janela nativa limpa no Linux, frontend React comunica com backend Rust via `invoke`/eventos, SQLite inicializa e persiste dado de teste, `cargo check` e `npm run build` passam sem erros.

### Missão 003 — Descoberta automática de computadores na rede local
- **Objetivo:** Implementar descoberta mDNS/DNS-SD na LAN com anúncio de presença do nó LiAura e fallback manual por IP:porta.
- **Critério de Aprovação:** Dois dispositivos (ou instâncias em máquinas distintas na mesma LAN) descobrem-se automaticamente em até 5 segundos, exibindo identificador de par e IP/porta; fallback manual funciona quando mDNS está bloqueado.

### Missão 004 — Comunicação P2P criptografada sem internet
- **Objetivo:** Estabelecer transporte P2P com `rust-libp2p` (TCP + Noise + Yamux) entre dois nós na LAN sem acesso à internet.
- **Critério de Aprovação:** Dois computadores distintos na mesma LAN trocam mensagens de texto em tempo real com handshake Noise verificado e zero tráfego externo/internet.

---

## Fase 2 — Identidade visual

### Missão 005 — Identidade visual oficial e componentes gráficos
- **Objetivo:** Implementar sistema de design LiAura (tokens de cor preto/roxo/dourado, tipografia, botões, inputs, avatares, badges de status e componentes base).
- **Critério de Aprovação:** Biblioteca de componentes documentada e renderizada sem aparência genérica; contraste acessível; zero elementos de navegador visíveis.

### Missão 006 — Janela principal de contatos inspirada no MSN
- **Objetivo:** Construir a janela principal compacta com cabeçalho de perfil (foto, nome, frase pessoal, seletor de status), busca e lista de contatos agrupada por grupos e disponibilidade.
- **Critério de Aprovação:** Janela compacta funcional, redimensionável dentro de limites ergonômicos, grupos expansíveis/recolhíveis, atualização reativa de status e frase pessoal.

### Missão 007 — Janelas independentes de conversação
- **Objetivo:** Permitir abrir janelas independentes do sistema operacional para cada conversa, gerenciadas pelo Tauri 2.
- **Critério de Aprovação:** Múltiplas janelas de chat abrem, recebem foco, trocam mensagens independentemente e sincronizam estado com a janela principal sem duplicação ou perda de mensagens.

### Missão 008 — Temas, transparências, animações e personalização
- **Objetivo:** Implementar alternância entre tema escuro (padrão LiAura) e tema claro, transições suaves e opções de personalização visual persistidas em SQLite.
- **Critério de Aprovação:** Troca instantânea de tema aplicada em todas as janelas abertas simultaneamente e persistida após reinício do aplicativo.

---

## Fase 3 — Comunicação e contatos

### Missão 009 — Perfis e identidades criptográficas
- **Objetivo:** Gerar e armazenar par de chaves Ed25519 por usuário, derivar identificador único legível, suportar QR Code/código de convite e e-mail opcional marcado explicitamente como não verificado no modo offline.
- **Critério de Aprovação:** Identidade persiste entre reinícios; chave privada protegida; falsificação de PeerId/assinatura rejeitada pelo protocolo.

### Missão 010 — Solicitações de amizade, aceite e bloqueios
- **Objetivo:** Implementar fluxo completo de adição de contato (código, QR Code ou descoberta LAN), envio/aceite/recusa de solicitação de amizade e bloqueio de usuário.
- **Critério de Aprovação:** Usuário bloqueado não consegue entregar mensagens nem arquivos; solicitações pendentes são persistidas e sincronizadas quando o par reconecta.

### Missão 011 — Status online, ausente, ocupado e invisível
- **Objetivo:** Implementar estados de presença (Online, Ausente automático/manual, Ocupado, Invisível, Offline) propagados aos contatos autorizados.
- **Critério de Aprovação:** Mudança de status reflete em tempo real nos contatos; modo Invisível oculta presença mantendo capacidade de envio quando permitido.

### Missão 012 — Mensagens privadas e confirmações de entrega e leitura
- **Objetivo:** Garantir envio confiável de mensagens privadas com estados: enviando, entregue ao par e lida.
- **Critério de Aprovação:** Confirmações de entrega e leitura atualizam em tempo real entre dois computadores distintos e persistem no SQLite.

### Missão 013 — Conversas em grupo
- **Objetivo:** Suportar criação de salas/grupos de conversa na LAN com múltiplos participantes e lista de membros.
- **Critério de Aprovação:** Mensagens enviadas no grupo chegam a todos os membros conectados, com identificação correta do remetente e ordem consistente.

### Missão 014 — Histórico, pesquisa e fila de mensagens pendentes
- **Objetivo:** Persistir histórico completo no SQLite com busca textual rápida e fila de saída para entrega automática quando o contato ficar online.
- **Critério de Aprovação:** Mensagem enviada para contato offline fica na fila e é entregue automaticamente após reconexão; pesquisa retorna resultados em < 100 ms para 10.000 mensagens.

---

## Fase 4 — Arquivos e experiência MSN

### Missão 015 — Transferência direta de arquivos e documentos
- **Objetivo:** Implementar envio P2P direto de arquivos com aceite/recusa pelo destinatário e seleção de pasta de destino.
- **Critério de Aprovação:** Arquivo transferido entre dois computadores na LAN sem servidor intermediário, preservando nome e conteúdo binário.

### Missão 016 — Progresso, cancelamento, retomada e verificação de integridade
- **Objetivo:** Exibir barra de progresso, taxa de transferência, cancelamento limpo, retomada por chunks e verificação SHA-256.
- **Critério de Aprovação:** Transferência interrompida é retomada sem corrupção; hash SHA-256 final confere 100% com a origem; arquivo corrompido é rejeitado.

### Missão 017 — Emoticons, sons e botão de chamar a atenção
- **Objetivo:** Adicionar pacote próprio de emoticons animados LiAura, efeitos sonoros configuráveis e botão "Chamar atenção" com animação de tremor da janela e som dedicado (com cooldown anti-spam).
- **Critério de Aprovação:** Emoticons renderizam suavemente; botão de chamar atenção treme a janela do destinatário e respeita limite de frequência.

### Missão 018 — Notificações, bandeja do sistema e inicialização automática opcional
- **Objetivo:** Implementar ícone na bandeja do sistema (minimizar/fechar para bandeja), avisos flutuantes de entrada de contatos/mensagens e opção de iniciar com o sistema.
- **Critério de Aprovação:** Aplicativo permanece ativo na bandeja ao fechar janela principal; notificações nativas/toast aparecem ao entrar contato ou chegar mensagem.

### Missão 019 — Mensagens de voz e chamadas de áudio e vídeo pela LAN
- **Objetivo:** Implementar gravação/envio de mensagens de voz e chamadas de áudio/vídeo P2P via WebRTC sobre sinalização libp2p/LAN.
- **Critério de Aprovação:** Chamada de áudio e vídeo estabelecida entre dois computadores na LAN com latência baixa, controles de mudo/câmera e encerramento limpo.

---

## Fase 5 — Recursos empresariais

### Missão 020 — Empresas, grupos e departamentos
- **Objetivo:** Estruturar modelo de dados e interface para organizações, departamentos e diretórios corporativos.
- **Critério de Aprovação:** Contatos organizáveis por empresa/departamento com visualização clara na janela principal.

### Missão 021 — Servidor empresarial opcional
- **Objetivo:** Desenvolver servidor leve opcional (Rust) para ambientes corporativos que desejem diretório centralizado, roteamento entre sub-redes e auditoria interna.
- **Critério de Aprovação:** Modo LAN puro continua funcionando sem servidor; modo Empresarial conecta ao servidor opcional e sincroniza diretório.

### Missão 022 — Administração, usuários, permissões e políticas
- **Objetivo:** Implementar painel administrativo para gestão de usuários, permissões (ex.: bloqueio de transferência de arquivos por grupo) e políticas corporativas.
- **Critério de Aprovação:** Políticas aplicadas pelo administrador bloqueiam ou liberam recursos no cliente em tempo real.

### Missão 023 — Backup, restauração e configuração empresarial
- **Objetivo:** Permitir backup criptografado e restauração de histórico/perfis no cliente e no servidor empresarial.
- **Critério de Aprovação:** Backup restaurado em instalação limpa recupera contatos, chaves e histórico integralmente.

---

## Fase 6 — Segurança e desempenho

### Missão 024 — Auditoria de segurança, autenticação, criptografia e privacidade
- **Objetivo:** Revisar superfície de ataque, armazenamento de chaves, validação de entrada, proteção contra path traversal em arquivos e conformidade de privacidade.
- **Critério de Aprovação:** Zero vulnerabilidades críticas/altas abertas; relatório de auditoria assinado com evidências de mitigação.

### Missão 025 — Desempenho, memória e transferências simultâneas
- **Objetivo:** Otimizar consumo de RAM/CPU em repouso e sob carga, além de múltiplas transferências simultâneas de arquivos grandes.
- **Critério de Aprovação:** Consumo em repouso dentro de meta enxuta (< 150 MB RAM total); múltiplas transferências simultâneas sem travamento da UI.

### Missão 026 — Desconexão, recuperação, estabilidade e compatibilidade de rede
- **Objetivo:** Testar e endurecer reconexão automática após queda de Wi-Fi/cabo, troca de IP, suspensão do sistema e firewalls.
- **Critério de Aprovação:** Cliente recupera conectividade automaticamente após queda de rede sem necessidade de reiniciar o aplicativo.

---

## Fase 7 — Distribuição

### Missão 027 — Instaladores Windows e Linux
- **Objetivo:** Configurar pipeline de build e gerar instaladores nativos (`.msi`/`.exe` NSIS para Windows; `.deb`/`.AppImage` para Linux).
- **Critério de Aprovação:** Instaladores gerados, instalados e testados em máquinas/ambientes limpos Windows e Linux.

### Missão 028 — Atualizações seguras, documentação e manual do usuário
- **Objetivo:** Implementar mecanismo de atualização assinada (Tauri Updater ou equivalente verificável) e finalizar manual do usuário e guia de implantação empresarial.
- **Critério de Aprovação:** Atualização assinada validada; documentação de usuário e TI completa.

---

## Fase 8 — Comercialização

### Missão 029 — Licenciamento comercial, edições pessoal e empresarial e política de preços
- **Objetivo:** Definir modelo de licenciamento (Edição Pessoal vs. Edição Empresarial), mecanismos de ativação offline/online e documentação comercial.
- **Critério de Aprovação:** Regras de edição e licenciamento implementadas sem prejudicar o uso pessoal gratuito/definido e prontas para operação comercial.

### Missão 030 — Auditoria final, homologação, publicação e lançamento comercial
- **Objetivo:** Executar bateria final de homologação ponta a ponta (Linux e Windows), checklist de lançamento e publicação oficial da versão 1.0.
- **Critério de Aprovação:** Todos os critérios de qualidade estética, segurança, estabilidade e licenciamento aprovados pela Aura (`GO` final).
