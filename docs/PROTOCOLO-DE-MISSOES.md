# Protocolo Permanente de Execução de Missões

Este documento define as regras obrigatórias para condução, auditoria e aprovação de todas as missões do **LiAura Messenger**.

## Papéis

- **Aura (Coordenação):** Revisão, auditoria técnica, validação de critérios de aprovação e autorização formal (`GO` / `NO-GO`) para avanço.
- **Gemini / Antigravity (Execução):** Planejamento técnico, implementação, testes verificáveis, documentação e registro em Git local.

## Regras Inegociáveis

1. **Sequencialidade:** Nenhuma missão pode ser iniciada sem autorização explícita da Aura após a conclusão da missão anterior.
2. **Independência:** O projeto reside exclusivamente em `/home/cesar/Projetos/LiAura-Messenger`, sem interferir em outros projetos no Ubuntu ou na mineração/blockchain LiAura.
3. **Licenciamento Comercial:** Utilizar apenas tecnologias gratuitas com licenças permissivas ou compatíveis com comercialização (ex.: MIT, Apache-2.0, BSD-2/3-Clause, ISC, MPL-2.0 quando aplicável). Proibido código proprietário de terceiros ou cópia de ativos do MSN.
4. **Honestidade Técnica:** Nunca apresentar funcionalidades simuladas (mocks/stubs) como funcionalidades reais.
5. **Numeração de Correções:** Correções ou ajustes pós-missão recebem sufixo alfabético (`007A`, `007B`), preservando a numeração original das 30 missões.

## Estrutura Obrigatória de Cada Missão

Toda missão concluída deve gerar um relatório em `docs/missoes/MISSAO-XXX.md` contendo:

1. **Escopo definido**
2. **Evidências verificáveis** (saídas de comandos, builds, logs, capturas quando aplicável)
3. **Testes realizados** (com escopo exato e resultado observado)
4. **Arquivos alterados / criados**
5. **Commit Git local** (hash e mensagem)
6. **Pendências identificadas**
7. **Resultado (`GO` ou `NO-GO`)** — proposto pelo executor e homologado pela Aura.

Nenhuma missão é considerada aprovada apenas pela existência de código.
