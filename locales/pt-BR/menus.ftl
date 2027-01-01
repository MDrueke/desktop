# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Sobre o Nimbra
menu-app-check-for-updates = Buscar Atualizações…
menu-app-settings = Ajustes…
menu-app-hide-nimbra = Ocultar Nimbra
menu-app-hide-others = Ocultar Outros
menu-app-show-all = Mostrar Tudo
menu-app-quit-nimbra = Encerrar Nimbra

menu-file = Arquivo
menu-file-new-message = Nova Mensagem
menu-file-check-for-mail = Verificar E-mails
menu-file-print-conversation = Imprimir Conversa…
menu-file-print-this-message = Imprimir Esta Mensagem…
menu-file-close-window = Fechar Janela

menu-edit = Editar
menu-edit-cut = Recortar
menu-edit-copy = Copiar
menu-edit-paste = Colar
menu-edit-select-all = Selecionar Tudo
menu-edit-find-mail = Buscar E-mails
menu-edit-command-palette = Paleta de Comandos…

menu-view = Visualizar
menu-view-show-or-hide-sidebar = Mostrar ou Ocultar Barra Lateral
menu-view-show-or-hide-list = Mostrar ou Ocultar Lista
menu-view-original-formatting-or-reader = Formatação Original ou Leitor
menu-view-default-text-size = Tamanho de Texto Padrão
menu-view-bigger-text = Texto Maior
menu-view-smaller-text = Texto Menor
menu-view-actual-size = Tamanho Real
menu-view-zoom-in = Ampliar
menu-view-zoom-out = Reduzir

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Aparência
menu-appearance-system = Sistema
menu-appearance-light = Claro
menu-appearance-dark = Escuro
menu-appearance-switch-light-and-dark = Alternar Claro e Escuro

menu-message = Mensagem
menu-message-reply = Responder
menu-message-reply-all = Responder a Todos
menu-message-forward = Encaminhar
menu-message-forward-as-attachment = Encaminhar como Anexo
menu-message-mark-done = Concluir
menu-message-mark-read-or-unread = Marcar como Lida ou Não Lida
menu-message-star = Estrela
menu-message-snooze = Adiar…
menu-message-move-to = Mover Para…
menu-message-move-to-trash = Mover para a Lixeira
menu-message-report-spam = Denunciar spam
menu-message-undo = Desfazer

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Janela
menu-window-minimize = Minimizar
menu-window-close-window = Fechar Janela

menu-window-button-minimize = Minimizar
menu-window-button-maximize = Maximizar
menu-window-button-restore = Restaurar

menu-help = Ajuda
menu-help-report-a-problem = Relatar um Problema…
menu-help-keyboard-shortcuts = Atalhos de Teclado
menu-help-release-notes = Notas de Versão
menu-help-diagnostics = Diagnóstico…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Nova Mensagem
menu-dock-inbox = Caixa de Entrada
menu-dock-starred = Com Estrela
menu-dock-snoozed = Adiados
menu-dock-drafts = Rascunhos
menu-dock-sent = Enviados

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Digite um comando, uma caixa ou palavras para buscar
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Pasta ou marcador
        [one] Pasta ou marcador
       *[other] Pasta ou marcador para { $n } conversas
    }
palette-move-to = Mover para…
palette-hide-images = Ocultar imagens no modo leitura
palette-show-images = Mostrar imagens no modo leitura
palette-snooze = Adiar…
palette-all-inboxes = Todas as caixas de entrada
# Beside an account's row, dimmed.
palette-account = Conta
# The last row while typing; $words is what was typed.
palette-search-mail = Buscar “{ $words }” nos e-mails
palette-inbox = Caixa de Entrada
palette-spam = Spam
palette-new-folder = Nova pasta…
palette-new-label = Novo marcador…
# Group headings, shown in capitals.
palette-head-conversation = Esta conversa
palette-head-commands = Comandos
palette-head-go-to = Ir para
palette-head-mail = E-mails
palette-head-recent = Recentes
palette-head-move-to = Mover para
palette-head-everywhere = Em todo lugar
# The badge before the field in Move to.
palette-move-to-badge = Mover para
palette-nowhere = Ainda não há para onde mover isto.
palette-no-matches = Nenhuma correspondência
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Mover
palette-enter-open = Abrir
palette-enter-search = Buscar
palette-enter-run = Executar
palette-hint-navigate = Navegar
palette-hint-commands = Comandos
palette-hint-close = Fechar
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = Alterar atalho
palette-hint-remove = Remover atalho

menu-message-view-source = Ver código-fonte
palette-view-source = Ver código-fonte
palette-copy-source = Copiar código-fonte

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = Paleta de comandos
palette-results-a11y = Resultados
palette-count-a11y =
    { $n ->
        [one] { $n } correspondência
       *[other] { $n } correspondências
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = Movendo para { $folder } em { $account }…
palette-across-moved = Movida para { $folder } em { $account }. Desfazer traz de volta só o original.
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
        [one] Copiada para { $folder } em { $account }. Algo mudou nesse meio-tempo, então o original não foi movido.
       *[other] Copiadas para { $folder } em { $account }. { $n } mudaram nesse meio-tempo, então os originais delas não foram movidos.
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = Movida para { $folder } em { $account }. O original está na Lixeira.
palette-across-failed = Não foi movida para { $account }, o original não mudou: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = Algumas das mensagens dela já estão em { $account }.
palette-across-not-connected = { $account } não está conectada.
palette-across-copy-badge = Copiar para
palette-across-copy-placeholder =
    { $n ->
        [0] Pasta em outra conta para uma cópia
        [one] Pasta em outra conta para uma cópia
       *[other] Pasta em outra conta para copiar { $n } conversas
    }
palette-across-enter-copy = Copiar
palette-across-copying = Copiando para { $folder } em { $account }…
palette-across-copy-done = Copiada para { $folder } em { $account }. O original fica onde está.
palette-across-copy-failed = Não foi copiada para { $account }: { $why }
palette-across-into-placeholder = Pasta em { $account }
palette-across-menu-account = Para { $account }…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = Esta conversa tem um rascunho não enviado. Envie ou descarte-o primeiro, ou copie a conversa.
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = Esta conversa não tem nenhuma mensagem para mover ou copiar.
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
        [one] Uma está em { $account }, as outras continuam como estavam: { $why }
       *[other] { $n } estão em { $account }, as outras continuam como estavam: { $why }
    }
