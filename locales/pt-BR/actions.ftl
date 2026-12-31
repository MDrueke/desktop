# A row's right-click menu in the message list.

actions-menu-mark-read = Marcar como lida
actions-menu-mark-unread = Marcar como não lida
actions-menu-star = Marcar com estrela
actions-menu-unstar = Remover estrela
actions-menu-mark-done = Concluir
actions-menu-move-to-inbox = Mover para a Caixa de Entrada
actions-menu-move-to-trash = Mover para a Lixeira
actions-menu-delete-forever = Excluir permanentemente
actions-menu-report-spam = Denunciar spam
actions-menu-open-in-gmail = Abrir no Gmail
actions-menu-find-from = E-mails de { $address }
actions-menu-find-with = Todos os e-mails com { $address }
actions-menu-find-subject = E-mails com este assunto

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Carregando o { $service } pela primeira vez…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Carregando seus e-mails pela primeira vez…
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
actions-menu-updating = Atualizando para o Nimbra { $version }…
actions-menu-checking = Verificando o Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Fechar
actions-notice-in-palette-a11y = { $action } também está na paleta de comandos, { $key }.
actions-menu-undo = Desfazer
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Enviada

# The composer's From menu.
actions-menu-edit-addresses = Editar endereços…

# The label picker.
actions-menu-search = Buscar
actions-menu-no-matches = Nenhum resultado
actions-menu-labels-need-account = Os marcadores precisam de uma conta conectada.
actions-menu-one-account = Escolha conversas de uma só conta.
actions-menu-no-labels = Você ainda não tem marcadores.
actions-menu-no-tags = Você ainda não tem etiquetas.
actions-menu-create-new = Criar novo…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Caixa de Entrada
actions-menu-spam = Spam
actions-menu-nowhere = Ainda não há para onde mover isto.

actions-menu-copy = Copiar
actions-menu-open-link = Abrir link
actions-menu-copy-link = Copiar link
actions-menu-save-image = Salvar imagem como…
actions-menu-copy-image = Copiar imagem
actions-menu-open-image = Abrir imagem
actions-menu-copy-nimbra-link = Copiar link do Nimbra
actions-link-copied = Link copiado
actions-address-copied = Endereço copiado

# The composer's signature menu.
actions-menu-no-signature = Sem assinatura
actions-menu-edit-signatures = Editar assinaturas…
actions-menu-reset-signature = Restaurar a assinatura salva
# A signature saved without a name.
actions-menu-untitled-signature = Sem título

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Editar…
actions-menu-new-folder-inside = Nova pasta dentro…
actions-menu-delete-folder = Excluir pasta…
actions-menu-new-label-inside = Novo marcador dentro…
actions-menu-delete-label = Excluir marcador…
actions-menu-delete-tag = Excluir etiqueta…
actions-menu-move-up = Mover para cima
actions-menu-move-down = Mover para baixo
actions-menu-mute-notifications = Silenciar notificações
actions-menu-unmute-notifications = Reativar notificações

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Mostrar na barra lateral
actions-menu-show-mailbox = Mostrar { $name }
actions-menu-show-all-hidden = Mostrar todas
actions-menu-sidebar-settings = Ajustes da barra lateral…
actions-menu-hide-from-sidebar = Ocultar da barra lateral
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Redefinir ordem das categorias da caixa de entrada
        [labels] Redefinir ordem dos marcadores
        [folders] Redefinir ordem das pastas
       *[other] Redefinir ordem das caixas
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Esvaziar Spam…
       *[trash] Esvaziar Lixeira…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Modo leitura
actions-menu-original = Visualização original
actions-menu-forward-attachment = Encaminhar como anexo
actions-menu-print-conversation = Imprimir conversa
actions-menu-print = Imprimir
actions-menu-save-all-attachments = Salvar todos os anexos
actions-menu-avatar-color = Cor do avatar
actions-menu-always-show-in = Sempre mostrar em…
actions-menu-category-automatic = Automático
actions-menu-category-put = { $name } sempre aparecerá em { $category }
actions-menu-category-put-automatic = { $name } voltou à classificação automática
actions-menu-filter-like-this = Filtrar mensagens como esta
actions-menu-block-name = Bloquear { $name }
actions-menu-unblock-name = Desbloquear { $name }
actions-menu-delete-message = Excluir esta mensagem
actions-menu-restore-message = Restaurar esta mensagem
actions-menu-mark-unread-from-here = Marcar como não lida a partir daqui
actions-menu-translate = Traduzir
actions-menu-remind-if-no-reply = Lembrar se não houver resposta

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Esvaziando: { $name }…
actions-empty-already = { $name }: já estava vazio.
actions-emptied =
    { $n ->
        [one] { $n } mensagem excluída permanentemente de { $name }.
       *[other] { $n } mensagens excluídas permanentemente de { $name }.
    }
# Shown with the error that stopped it.
actions-empty-failed = { $name } não foi esvaziado
# { $email } is another account's address.
actions-empty-other-account = Para esvaziar { $name } em { $email }, abra essa conta e esvazie lá uma vez.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Spam
actions-bin-trash = Lixeira

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] { $n } conversa excluída permanentemente.
       *[other] { $n } conversas excluídas permanentemente.
    }
# { $email } is another account's address.
actions-delete-other-account = Para excluir permanentemente de { $email }, abra essa conta e exclua lá uma vez.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = { $n } descartadas
actions-removed-many-trash = { $n } movidas para a Lixeira
actions-removed-many-inbox = { $n } movidas para a Caixa de Entrada
actions-removed-many-spam = { $n } denunciadas como spam
actions-removed-many-restored = { $n } restauradas
actions-removed-many-done = { $n } concluídas

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Rascunho descartado
actions-removed-trash = Movida para a Lixeira
actions-removed-inbox = Movida para a Caixa de Entrada
actions-removed-spam = Denunciada como spam
actions-removed-restored = Restaurada
actions-removed-done = Concluída

# The times offered when snoozing.
actions-snooze-later-today = Mais tarde hoje
actions-snooze-in-three-hours = Daqui a três horas
actions-snooze-tomorrow-morning = Amanhã de manhã
actions-snooze-this-weekend = Neste fim de semana
actions-snooze-next-week = Semana que vem
actions-snooze-no-reply-three-days = Lembrar se não houver resposta em 3 dias
actions-snooze-no-reply-week = Lembrar se não houver resposta em uma semana

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Vou trazer de volta { $when } se ninguém responder
actions-snoozed-until = Adiada até { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] Não foi possível alterar “{ $subject }”, que voltou para a lista: { $error }
       *[no] Não foi possível alterar “{ $subject }”: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Ainda sem resposta
actions-woke-back = De volta do adiamento
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Esta conta não está conectada agora.
actions-not-in-mailbox = Esta conversa não está mais na caixa aberta.

# Marking done what may be done already.
actions-marked-done = Concluída.
actions-done-already =
    { $n ->
        [one] Esta conversa já está concluída.
       *[other] Estas conversas já estão concluídas.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Nenhuma
actions-swipe-done = Concluir
actions-swipe-snooze = Adiar
actions-swipe-trash = Lixeira
actions-swipe-read = Lida
actions-swipe-star = Estrela

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Entrada
actions-swipe-button-inbox-tip = Mover para a Caixa de Entrada
actions-swipe-button-done = Concluir
actions-swipe-button-done-tip = Concluir
actions-swipe-button-snooze = Adiar
actions-swipe-button-snooze-tip = Adiar
actions-swipe-button-delete = Excluir
actions-swipe-button-delete-tip = Excluir para sempre
actions-swipe-button-trash = Lixeira
actions-swipe-button-trash-tip = Mover para a Lixeira
actions-swipe-button-read = Lida
actions-swipe-button-read-tip = Marcar como lida
actions-swipe-button-unread = Não lida
actions-swipe-button-unread-tip = Marcar como não lida
actions-swipe-button-star = Estrela
actions-swipe-button-star-tip = Marcar com estrela
actions-swipe-button-unstar = Sem estrela
actions-swipe-button-unstar-tip = Remover estrela
actions-message-deleted = Mensagem movida para a Lixeira
actions-menu-send-now = Enviar agora

actions-menu-view-source = Ver código-fonte
actions-menu-appearance = Aparência

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Ações da conversa
actions-menu-mailbox-a11y = Ações da caixa de correio
actions-menu-account-a11y = Ações da conta
actions-menu-label-a11y = Ações do marcador
actions-menu-image-a11y = Ações da imagem
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Mês anterior
actions-snooze-next-month-a11y = Próximo mês
