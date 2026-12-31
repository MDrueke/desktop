# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Todas as { $n } selecionadas
# Some threads are picked; { $n } is how many.
list-selected = { $n } selecionadas
list-select-all = Selecionar tudo
list-clear-selection = Limpar seleção
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] A primeira conversa foi selecionada.
       *[other] As primeiras { $count } conversas foram selecionadas.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } conversa selecionada
       *[other] { $n } conversas selecionadas
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Concluir
list-move-to-inbox = Mover para a Caixa de Entrada
list-read-or-unread = Lida ou não lida
list-star = Estrela
list-label = Marcador
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Recebido
list-move-to = Mover para
list-snooze = Adiar
list-spam = Spam
list-trash = Lixeira
list-select = Selecionar
list-deselect = Desmarcar
list-saving-to-drafts = Salvando em Rascunhos
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Salvo localmente, aguardando sincronização
list-scheduled-to-send = Programada para envio
list-remind-if-no-reply = Lembrar se não houver resposta em 3 dias

## Pull to refresh

list-pull-to-refresh = Puxe para atualizar
list-release-to-refresh = Solte para atualizar
list-checking-for-mail = Verificando e-mails…
# Shown when a refresh has finished.
list-pull-done = Pronto

## The list's header

# Filter: every thread.
list-filter-all = Todas
# Filter: unread threads only.
list-filter-unread = Não lidas
list-filter-needs-reply = Sem resposta
list-compose = Escrever
list-new-message = Nova mensagem

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Nada não lido em { $mailbox }
list-empty-unread-line = O que você já leu continua aqui.
list-empty-search-title = Nenhum resultado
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
list-empty-unlisted-line = Não foi possível verificar o restante. Recarregue para tentar de novo.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Nada em { $mailbox }
list-empty-snoozed-line = Pressione H em uma conversa para deixá-la para depois.
new-senders-show-all = Mostrar tudo ({ $n })
list-empty-screener-title = Ninguém está esperando
list-empty-screener-line = Os e-mails de quem você não conhece esperam aqui pela sua resposta.
list-empty-scheduled-line = As mensagens que você manda com Enviar mais tarde esperam aqui até sair.
list-empty-reminders-line = Pressione H e escolha “Lembrar se não houver resposta” para ser avisado quando ninguém responder.
list-empty-line = As conversas vão aparecer aqui.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Nenhuma conversa não lida.
        [one] { $count } conversa não lida.
       *[other] { $count } conversas não lidas.
    }
list-idle-drafts-line = As mensagens que você começou esperam aqui até você enviar.
# Beside the J and K keys: they move through the list.
list-idle-move = Navegar
# Beside the Return key: it opens the conversation.
list-idle-open = Abrir

## Inbox Zero

list-inbox-zero = Inbox Zero.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Pressione
list-undo-after = para desfazer
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Programados
list-mailbox-trash = Lixeira
list-mailbox-spam = Spam
list-mailbox-inbox = Caixa de Entrada
list-mailbox-drafts = Rascunhos
list-mailbox-sent = Enviados
list-mailbox-done = Concluídos

## The list's sections

list-section-senders = NOVOS REMETENTES
list-section-starred = COM ESTRELA
list-section-rest = TODO O RESTO

## Dragging threads

list-drag-other-account = Essas conversas pertencem a outra conta, e esta não pode recebê-las.
list-drag-already-in-inbox = Já está na Caixa de Entrada.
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
list-group-back = Voltar para a Caixa de Entrada
list-group-done-title =
    { $n ->
        [one] Concluir { $n } conversa?
       *[other] Concluir { $n } conversas?
    }
list-group-trash-title =
    { $n ->
        [one] Mover { $n } conversa para a Lixeira?
       *[other] Mover { $n } conversas para a Lixeira?
    }
list-group-ask-starred =
    { $n ->
        [one] { $n } delas está com estrela.
       *[other] { $n } delas estão com estrela.
    }
list-group-ask-older = As conversas mais antigas com este remetente permanecem.
list-row-invite-a11y = Convite
list-row-attachments-a11y = Anexos
list-row-note-a11y = Nota: { $note }
list-loading-a11y = Carregando e-mails
list-loading-more-a11y = Carregando mais conversas

list-duplicate-also-in = Também em { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Todos os arquivos
files-kind-image = Imagens
files-kind-pdf = PDFs
files-kind-document = Documentos
files-kind-sheet = Planilhas
files-kind-slides = Apresentações
files-kind-video = Vídeos
files-kind-audio = Áudio
files-kind-archive = Arquivos ZIP
files-kind-invite = Convites
files-kind-code = Código
files-kind-other = Outros arquivos
files-anyone = Qualquer pessoa
files-you = Eu
files-find = Encontrar um arquivo
files-kinds-a11y = Tipo de arquivo
files-senders-a11y = Enviado por
files-since = Arquivos desde { $date }
files-everything = Todos os arquivos
files-kept = Arquivos dos e-mails guardados de cada conta
files-keep-more = Guardar e-mails mais antigos
files-downloading = E-mails mais antigos ainda estão sendo baixados.
files-empty = Nenhum arquivo ainda
files-empty-line = Arquivos que você enviou e recebeu.
files-empty-match = Nenhum arquivo encontrado
files-show-all = Mostrar todos os arquivos
files-save-all = Salvar todos
files-clear = Limpar
files-picked = { $n ->
    [one] 1 arquivo escolhido
   *[other] { $n } arquivos escolhidos
}
files-saved = { $n ->
    [one] 1 arquivo salvo em { $folder }.
   *[other] { $n } arquivos salvos em { $folder }.
}
