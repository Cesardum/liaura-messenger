# Missão Complementar 030Q — Acabamento UI/UX, Seletor Nativo, Status Offline Real e Lock de Sessão Única

## Objetivo
- **Eliminar `window.confirm` e `window.prompt`**: substituídos por `<ConfirmDialogModal />` estilizado no tema do LiAura.
- **Seletor Nativo de Arquivos + Drag & Drop**: comando `pick_file_dialog` (`rfd::AsyncFileDialog`) e `getCurrentWebview().onDragDropEvent` na `SecondaryWindow.tsx`.
- **Status `Offline` Real por Padrão**: contatos salvos sem conexão ativa ficam em **Offline / Desconectados** (`status="offline"`), e `SwarmEvent::ConnectionClosed` remove o par e emite `lan://peer-expired` + `contacts://updated`.
- **Lock Exclusivo de Sessão Única**: `storage::acquire_session_lock` / `release_session_lock` usando `<data_dir>/active_session.lock` com verificação de PID ativo.
