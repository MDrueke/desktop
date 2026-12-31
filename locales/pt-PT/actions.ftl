# A row's right-click menu in the message list.

actions-menu-mark-read = Marcar como lida
actions-menu-mark-unread = Marcar como não lida
actions-menu-star = Marcar com estrela
actions-menu-unstar = Remover estrela
actions-menu-mark-done = Marcar como concluído
actions-menu-move-to-inbox = Mover para a caixa de entrada
actions-menu-move-to-trash = Mover para o lixo
actions-menu-delete-forever = Eliminar definitivamente
actions-menu-report-spam = Denunciar spam
actions-menu-open-in-gmail = Abrir no Gmail
actions-menu-find-from = E-mails de { $address }
actions-menu-find-with = Todos os e-mails com { $address }
actions-menu-find-subject = E-mails com este assunto

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = A carregar o { $service } pela primeira vez…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = A carregar o correio pela primeira vez…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } conversa
       *[other] { $n } conversas
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Reiniciar
actions-menu-update = Atualizar
actions-menu-updating = A atualizar para o Nimbra { $version }…
actions-menu-checking = A verificar o Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Ignorar
actions-notice-in-palette-a11y = { $action } também está na paleta de comandos, { $key }.
actions-menu-undo = Desfazer
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Enviada

# The composer's From menu.
actions-menu-edit-addresses = Editar endereços…

# The label picker.
actions-menu-search = Pesquisar
actions-menu-no-matches = Sem resultados
actions-menu-labels-need-account = As etiquetas precisam de uma conta ligada.
actions-menu-one-account = Escolha conversas de uma só conta.
actions-menu-no-labels = Ainda não há etiquetas.
actions-menu-no-tags = Ainda não há marcadores.
actions-menu-create-new = Criar nova…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Caixa de entrada
actions-menu-spam = Spam
actions-menu-nowhere = Ainda não há para onde mover isto.

actions-menu-copy = Copiar
actions-menu-open-link = Abrir ligação
actions-menu-copy-link = Copiar ligação
actions-menu-save-image = Guardar imagem como…
actions-menu-copy-image = Copiar imagem
actions-menu-open-image = Abrir imagem
actions-menu-copy-nimbra-link = Copiar ligação do Nimbra
actions-link-copied = Ligação copiada
actions-address-copied = Endereço copiado

# The composer's signature menu.
actions-menu-no-signature = Sem assinatura
actions-menu-edit-signatures = Editar assinaturas…
actions-menu-reset-signature = Repor a assinatura guardada
# A signature saved without a name.
actions-menu-untitled-signature = Sem título

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Editar…
actions-menu-new-folder-inside = Nova pasta dentro…
actions-menu-delete-folder = Eliminar pasta…
actions-menu-new-label-inside = Nova etiqueta dentro…
actions-menu-delete-label = Eliminar etiqueta…
actions-menu-delete-tag = Eliminar marcador…
actions-menu-move-up = Mover para cima
actions-menu-move-down = Mover para baixo
actions-menu-mute-notifications = Silenciar notificações
actions-menu-unmute-notifications = Reativar notificações

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Mostrar na barra lateral
actions-menu-show-mailbox = Mostrar { $name }
actions-menu-show-all-hidden = Mostrar todas
actions-menu-sidebar-settings = Definições da barra lateral…
actions-menu-hide-from-sidebar = Ocultar da barra lateral
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Repor ordem das categorias da caixa de entrada
        [labels] Repor ordem das etiquetas
        [folders] Repor ordem das pastas
       *[other] Repor ordem das caixas
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Esvaziar spam…
       *[trash] Esvaziar lixo…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Vista de leitura
actions-menu-original = Vista original
actions-menu-forward-attachment = Reencaminhar como anexo
actions-menu-print-conversation = Imprimir conversa
actions-menu-print = Imprimir
actions-menu-save-all-attachments = Guardar todos os anexos
actions-menu-avatar-color = Cor do avatar
actions-menu-always-show-in = Mostrar sempre em…
actions-menu-category-automatic = Automático
actions-menu-category-put = { $name } aparecerá sempre em { $category }
actions-menu-category-put-automatic = { $name } voltou à classificação automática
actions-menu-filter-like-this = Filtrar mensagens como esta
actions-menu-block-name = Bloquear { $name }
actions-menu-unblock-name = Desbloquear { $name }
actions-menu-delete-message = Eliminar esta mensagem
actions-menu-restore-message = Restaurar esta mensagem
actions-menu-mark-unread-from-here = Marcar como não lida a partir daqui
actions-menu-translate = Traduzir
actions-menu-remind-if-no-reply = Lembrar se não houver resposta

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = A esvaziar o { $name }…
actions-empty-already = O { $name } já estava vazio.
actions-emptied =
    { $n ->
        [one] { $n } mensagem eliminada definitivamente do { $name }.
       *[other] { $n } mensagens eliminadas definitivamente do { $name }.
    }
# Shown with the error that stopped it.
actions-empty-failed = O { $name } não foi esvaziado
# { $email } is another account's address.
actions-empty-other-account = Para esvaziar o { $name } de { $email }, abra essa conta e esvazie-o lá uma vez.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Spam
actions-bin-trash = Lixo

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] { $n } conversa eliminada definitivamente.
       *[other] { $n } conversas eliminadas definitivamente.
    }
# { $email } is another account's address.
actions-delete-other-account = Para eliminar definitivamente de { $email }, abra essa conta e elimine lá uma vez.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = { $n } descartadas
actions-removed-many-trash = { $n } movidas para o lixo
actions-removed-many-inbox = { $n } movidas para a caixa de entrada
actions-removed-many-spam = { $n } denunciadas como spam
actions-removed-many-restored = { $n } restauradas
actions-removed-many-done = { $n } marcadas como concluídas

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Rascunho descartado
actions-removed-trash = Movida para o lixo
actions-removed-inbox = Movida para a caixa de entrada
actions-removed-spam = Denunciada como spam
actions-removed-restored = Restaurada
actions-removed-done = Marcada como concluída

# The times offered when snoozing.
actions-snooze-later-today = Mais logo
actions-snooze-in-three-hours = Daqui a três horas
actions-snooze-tomorrow-morning = Amanhã de manhã
actions-snooze-this-weekend = Este fim de semana
actions-snooze-next-week = Próxima semana
actions-snooze-no-reply-three-days = Lembrar se não houver resposta em 3 dias
actions-snooze-no-reply-week = Lembrar se não houver resposta numa semana

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Volta a aparecer { $when } se ninguém responder
actions-snoozed-until = Adiada até { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] Não foi possível alterar “{ $subject }”, que voltou à lista: { $error }
       *[no] Não foi possível alterar “{ $subject }”: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Ainda sem resposta
actions-woke-back = De volta do adiamento
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Esta conta não está ligada de momento.
actions-not-in-mailbox = Esta conversa já não está na caixa aberta.

# Marking done what may be done already.
actions-marked-done = Marcada como concluída.
actions-done-already =
    { $n ->
        [one] Esta conversa já está concluída.
       *[other] Estas conversas já estão concluídas.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Nenhuma
actions-swipe-done = Concluído
actions-swipe-snooze = Adiar
actions-swipe-trash = Lixo
actions-swipe-read = Lida
actions-swipe-star = Estrela

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Entrada
actions-swipe-button-inbox-tip = Mover para a caixa de entrada
actions-swipe-button-done = Concluído
actions-swipe-button-done-tip = Marcar como concluído
actions-swipe-button-snooze = Adiar
actions-swipe-button-snooze-tip = Adiar
actions-swipe-button-delete = Eliminar
actions-swipe-button-delete-tip = Eliminar definitivamente
actions-swipe-button-trash = Lixo
actions-swipe-button-trash-tip = Mover para o lixo
actions-swipe-button-read = Lida
actions-swipe-button-read-tip = Marcar como lida
actions-swipe-button-unread = Não lida
actions-swipe-button-unread-tip = Marcar como não lida
actions-swipe-button-star = Estrela
actions-swipe-button-star-tip = Marcar com estrela
actions-swipe-button-unstar = Sem estrela
actions-swipe-button-unstar-tip = Remover estrela
actions-message-deleted = Mensagem movida para o lixo
actions-menu-send-now = Enviar agora

actions-menu-view-source = Ver código-fonte
actions-menu-appearance = Aspeto

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Ações da conversa
actions-menu-mailbox-a11y = Ações da caixa de correio
actions-menu-account-a11y = Ações da conta
actions-menu-label-a11y = Ações da etiqueta
actions-menu-image-a11y = Ações da imagem
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Mês anterior
actions-snooze-next-month-a11y = Mês seguinte
