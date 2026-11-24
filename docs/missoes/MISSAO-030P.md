# Missão Complementar 030P — Avatar HD (512x512), Transferência Fatiada P2P (até 100 MB) e Limpar Histórico

## Objetivo
- **Avatar HD (`512×512 px`, `quality = 0.90`) + Ampliação da Própria Foto**: `MainWindow.tsx` e `SecondaryWindow.tsx` permitem ampliar a própria foto no `AvatarLightboxModal`, separando o upload no badge `📷` (`Alterar foto`).
- **Transferência P2P Fatiada em Blocos (até 100 MB)**: `WireEnvelope` estendido com `file_offer`, `file_chunk` (blocos de 128 KB em Base64) e `file_complete`, streaming em disco com validação SHA-256, barra de progresso em tempo real (`file-transfer-progress`) e botão `Abrir Arquivo` (`open_downloaded_file`).
- **Limpar Histórico**: comandos `clear_conversation_history` e `clear_all_history` no SQLite e botões na `SecondaryWindow.tsx` e `MainWindow.tsx`.
