# Missão Complementar 030O — Lightbox de Avatar, Nitidez 160x160 e Avatar nos Contatos Salvos

## Objetivo
- Tornar o avatar do contato clicável em **Contatos Salvos / Favoritos** (`MainWindow.tsx`) e no cabeçalho da `SecondaryWindow.tsx`, abrindo um modal/lightbox (`220×220 px` com borda temática de status, `display_name` e `personal_message`, fechando com clique fora, botão `×` ou `Esc`).
- Ajustar a compressão de upload de avatar para `160×160 px` JPEG (`quality = 0.78`).
- Garantir exibição reativa de `avatar_data_url` nos cards de **Contatos Salvos / Favoritos**.

## Arquivos Alterados
- `src/components/AvatarLightboxModal.tsx`: componente reutilizável de lightbox de avatar.
- `src/features/MainWindow.tsx`: compressão `160×160` (`0.78`), avatar clicável nos contatos salvos e integração com `AvatarLightboxModal`.
- `src/features/SecondaryWindow.tsx`: avatar clicável no cabeçalho e integração com `AvatarLightboxModal`.
