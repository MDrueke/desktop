# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Todas as { $n } selecionadas
# Some threads are picked; { $n } is how many.
list-selected =
    { $n ->
        [one] { $n } selecionada
       *[other] { $n } selecionadas
    }
list-select-all = Selecionar tudo
list-clear-selection = Limpar seleção
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Foi selecionada a primeira conversa ({ $count }).
       *[other] Foram selecionadas as primeiras { $count } conversas.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } conversa selecionada
       *[other] { $n } conversas selecionadas
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Marcar como concluído
list-move-to-inbox = Mover para a caixa de entrada
list-read-or-unread = Lida ou não lida
list-star = Marcar com estrela
list-label = Etiquetar
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Recebido
list-move-to = Mover para
list-snooze = Adiar
list-spam = Spam
list-trash = Lixo
list-select = Selecionar
list-deselect = Desmarcar
list-saving-to-drafts = A guardar em Rascunhos
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Guardado localmente, a aguardar sincronização
list-scheduled-to-send = Envio agendado
list-remind-if-no-reply = Lembrar se não houver resposta em 3 dias

## Pull to refresh

list-pull-to-refresh = Puxe para atualizar
list-release-to-refresh = Solte para atualizar
list-checking-for-mail = A verificar correio…
# Shown when a refresh has finished.
list-pull-done = Feito

## The list's header

# Filter: every thread.
list-filter-all = Todas
# Filter: unread threads only.
list-filter-unread = Não lidas
list-filter-needs-reply = Por responder
list-compose = Escrever
list-new-message = Nova mensagem

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Nada por ler em { $mailbox }
list-empty-unread-line = O que já leu continua aqui.
list-empty-search-title = Sem resultados
# { $query } is what was searched for.
list-empty-search-line = Nada corresponde a “{ $query }”.
list-search-for = Resultados para “{ $query }”
list-create-filter = Criar filtro
list-search-count =
    { $n ->
        [one] { $count } resultado
       *[other] { $count } resultados
    }
list-search-about =
    { $n ->
        [one] Cerca de { $count } resultado
       *[other] Cerca de { $count } resultados
    }
list-empty-unlisted-title = Ainda não está tudo aqui
list-empty-unlisted-line = Não foi possível verificar o resto. Recarregue para tentar novamente.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Nada em { $mailbox }
list-empty-snoozed-line = Prima H numa conversa para a guardar para mais tarde.
new-senders-show-all = Mostrar tudo ({ $n })
list-empty-screener-title = Ninguém está à espera
list-empty-screener-line = Os e-mails de quem não conhece esperam aqui pela sua resposta.
list-empty-scheduled-line = As mensagens a enviar mais tarde esperam aqui até partirem.
list-empty-reminders-line = Prima H e escolha “Lembrar se não houver resposta” para receber um aviso quando ninguém responder.
list-empty-line = As conversas aparecem aqui.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Nenhuma conversa por ler.
        [one] { $count } conversa por ler.
       *[other] { $count } conversas por ler.
    }
list-idle-drafts-line = As mensagens que começou esperam aqui até as enviar.
# Beside the J and K keys: they move through the list.
list-idle-move = Navegar
# Beside the Return key: it opens the conversation.
list-idle-open = Abrir

## Inbox Zero

list-inbox-zero = Inbox Zero.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Prima
list-undo-after = para desfazer
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Agendados
list-mailbox-trash = Lixo
list-mailbox-spam = Spam
list-mailbox-inbox = Caixa de entrada
list-mailbox-drafts = Rascunhos
list-mailbox-sent = Enviados
list-mailbox-done = Concluídos

## The list's sections

list-section-senders = NOVOS REMETENTES
list-section-starred = COM ESTRELA
list-section-rest = TUDO O RESTO

## Dragging threads

list-drag-other-account = Essas conversas pertencem a outra conta, e esta não as pode receber.
list-drag-already-in-inbox = Já está na caixa de entrada.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Eu

## Screen readers

list-filters-a11y = Filtro
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Não lida
list-row-starred-a11y = Com estrela
list-row-draft = Rascunho
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } e mais { $n }
       *[other] { $sender } e mais { $n }
    }
list-row-snoozed-a11y = Adiada até { $when }
list-row-reminder-a11y = Volta { $when } se ninguém responder
list-row-messages-a11y =
    { $n ->
        [one] { $n } mensagem
       *[other] { $n } mensagens
    }
list-row-group-a11y = Grupo
list-group-count-more-a11y = { $n } ou mais
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Voltar à Caixa de entrada
list-group-done-title =
    { $n ->
        [one] Marcar { $n } conversa como concluída?
       *[other] Marcar { $n } conversas como concluídas?
    }
list-group-trash-title =
    { $n ->
        [one] Mover { $n } conversa para o lixo?
       *[other] Mover { $n } conversas para o lixo?
    }
list-group-ask-starred =
    { $n ->
        [one] { $n } delas tem estrela.
       *[other] { $n } delas têm estrela.
    }
list-group-ask-older = As conversas mais antigas com este remetente ficam.
list-row-invite-a11y = Convite
list-row-attachments-a11y = Anexos
list-row-note-a11y = Nota: { $note }
list-loading-a11y = A carregar correio
list-loading-more-a11y = A carregar mais conversas

list-duplicate-also-in = Também em { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Todos os ficheiros
files-kind-image = Imagens
files-kind-pdf = PDF
files-kind-document = Documentos
files-kind-sheet = Folhas de cálculo
files-kind-slides = Apresentações
files-kind-video = Vídeos
files-kind-audio = Áudio
files-kind-archive = Ficheiros ZIP
files-kind-invite = Convites
files-kind-code = Código
files-kind-other = Outros ficheiros
files-anyone = Qualquer pessoa
files-you = Eu
files-find = Procurar um ficheiro
files-kinds-a11y = Tipo de ficheiro
files-senders-a11y = Enviado por
files-since = Ficheiros desde { $date }
files-everything = Todos os ficheiros
files-kept = Ficheiros do correio guardado de cada conta
files-keep-more = Guardar correio mais antigo
files-downloading = O correio mais antigo ainda está a ser descarregado.
files-empty = Ainda sem ficheiros
files-empty-line = Ficheiros que enviou e recebeu.
files-empty-match = Nenhum ficheiro corresponde
files-show-all = Mostrar todos os ficheiros
files-save-all = Guardar todos
files-clear = Limpar
files-picked = { $n ->
    [one] 1 ficheiro escolhido
   *[other] { $n } ficheiros escolhidos
}
files-saved = { $n ->
    [one] 1 ficheiro guardado em { $folder }.
   *[other] { $n } ficheiros guardados em { $folder }.
}
