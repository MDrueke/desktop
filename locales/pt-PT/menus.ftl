# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Acerca do Nimbra
menu-app-check-for-updates = Procurar atualizações…
menu-app-settings = Definições…
menu-app-hide-nimbra = Ocultar Nimbra
menu-app-hide-others = Ocultar outras
menu-app-show-all = Mostrar tudo
menu-app-quit-nimbra = Sair do Nimbra

menu-file = Ficheiro
menu-file-new-message = Nova mensagem
menu-file-check-for-mail = Verificar correio
menu-file-print-conversation = Imprimir conversa…
menu-file-print-this-message = Imprimir esta mensagem…
menu-file-close-window = Fechar janela

menu-edit = Edição
menu-edit-cut = Cortar
menu-edit-copy = Copiar
menu-edit-paste = Colar
menu-edit-select-all = Selecionar tudo
menu-edit-find-mail = Procurar correio
menu-edit-command-palette = Paleta de comandos…

menu-view = Visualização
menu-view-show-or-hide-sidebar = Mostrar ou ocultar barra lateral
menu-view-show-or-hide-list = Mostrar ou ocultar lista
menu-view-original-formatting-or-reader = Formatação original ou leitor
menu-view-default-text-size = Tamanho de texto predefinido
menu-view-bigger-text = Texto maior
menu-view-smaller-text = Texto menor
menu-view-actual-size = Tamanho real
menu-view-zoom-in = Ampliar
menu-view-zoom-out = Reduzir

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Aspeto
menu-appearance-system = Sistema
menu-appearance-light = Claro
menu-appearance-dark = Escuro
menu-appearance-switch-light-and-dark = Alternar entre claro e escuro

menu-message = Mensagem
menu-message-reply = Responder
menu-message-reply-all = Responder a todos
menu-message-forward = Reencaminhar
menu-message-forward-as-attachment = Reencaminhar como anexo
menu-message-mark-done = Marcar como concluído
menu-message-mark-read-or-unread = Marcar como lida ou não lida
menu-message-star = Marcar com estrela
menu-message-snooze = Adiar…
menu-message-move-to = Mover para…
menu-message-move-to-trash = Mover para o lixo
menu-message-report-spam = Denunciar spam
menu-message-undo = Desfazer

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Janela
menu-window-minimize = Minimizar
menu-window-close-window = Fechar janela

menu-window-button-minimize = Minimizar
menu-window-button-maximize = Maximizar
menu-window-button-restore = Restaurar

menu-help = Ajuda
menu-help-report-a-problem = Comunicar um problema…
menu-help-keyboard-shortcuts = Atalhos de teclado
menu-help-release-notes = Notas de versão
menu-help-diagnostics = Diagnóstico…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Nova mensagem
menu-dock-inbox = Caixa de entrada
menu-dock-starred = Com estrela
menu-dock-snoozed = Adiados
menu-dock-drafts = Rascunhos
menu-dock-sent = Enviados

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Escreva um comando, uma caixa de correio ou palavras a pesquisar
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Pasta ou etiqueta
        [one] Pasta ou etiqueta
       *[other] Pasta ou etiqueta para { $n } conversas
    }
palette-move-to = Mover para…
palette-hide-images = Ocultar imagens na vista de leitura
palette-show-images = Mostrar imagens na vista de leitura
palette-snooze = Adiar…
palette-all-inboxes = Todas as caixas de entrada
# Beside an account's row, dimmed.
palette-account = Conta
# The last row while typing; $words is what was typed.
palette-search-mail = Pesquisar “{ $words }” no correio
palette-inbox = Caixa de entrada
palette-spam = Spam
palette-new-folder = Nova pasta…
palette-new-label = Nova etiqueta…
# Group headings, shown in capitals.
palette-head-conversation = Esta conversa
palette-head-commands = Comandos
palette-head-go-to = Ir para
palette-head-mail = Correio
palette-head-recent = Recentes
palette-head-move-to = Mover para
palette-head-everywhere = Em todo o lado
# The badge before the field in Move to.
palette-move-to-badge = Mover para
palette-nowhere = Ainda não há para onde mover isto.
palette-no-matches = Sem correspondências
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Mover
palette-enter-open = Abrir
palette-enter-search = Pesquisar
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
palette-across-moving = A mover para { $folder } em { $account }…
palette-across-moved = Movida para { $folder } em { $account }. Anular só traz de volta o original.
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
        [one] Copiada para { $folder } em { $account }. Entretanto algo mudou, por isso o original não foi movido.
       *[other] Copiadas para { $folder } em { $account }. Entretanto { $n } mudaram, por isso os seus originais não foram movidos.
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = Movida para { $folder } em { $account }. O original está no lixo.
palette-across-failed = Não foi movida para { $account }, o original não mudou: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = Algumas das suas mensagens já estão em { $account }.
palette-across-not-connected = { $account } não está ligada.
palette-across-copy-badge = Copiar para
palette-across-copy-placeholder =
    { $n ->
        [0] Pasta noutra conta para uma cópia
        [one] Pasta noutra conta para uma cópia
       *[other] Pasta noutra conta para copiar { $n } conversas
    }
palette-across-enter-copy = Copiar
palette-across-copying = A copiar para { $folder } em { $account }…
palette-across-copy-done = Copiada para { $folder } em { $account }. O original fica onde está.
palette-across-copy-failed = Não foi copiada para { $account }: { $why }
palette-across-into-placeholder = Pasta em { $account }
palette-across-menu-account = Para { $account }…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = Esta conversa tem um rascunho por enviar. Envie-o ou elimine-o primeiro, ou copie a conversa.
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = Esta conversa não tem nenhuma mensagem para mover ou copiar.
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
        [one] Uma está em { $account }, as restantes ficam como estavam: { $why }
       *[other] { $n } estão em { $account }, as restantes ficam como estavam: { $why }
    }
