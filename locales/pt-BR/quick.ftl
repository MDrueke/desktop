## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } conversa
       *[other] { $n } conversas
    }
# Everything was as the action would set it.
quick-nothing = { $name }: nada a alterar.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } ficou como estava: { $why }.
       *[other] { $n } ficaram como estavam: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
        [one] { $accounts } não tem a pasta “{ $folder }”
       *[other] { $accounts } não têm a pasta “{ $folder }”
    }
quick-no-tag =
    { $count ->
        [one] { $accounts } não tem o marcador “{ $tag }”
       *[other] { $accounts } não têm o marcador “{ $tag }”
    }
quick-not-connected =
    { $count ->
        [one] { $accounts } não está conectada
       *[other] { $accounts } não estão conectadas
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] as pastas de { $accounts } ainda não são conhecidas, abra a conta uma vez
       *[other] as pastas de { $accounts } ainda não são conhecidas, abra cada conta uma vez
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = em Rascunhos, Spam ou Lixeira
# Reminders are kept with the mail on this computer.
quick-no-reminders = não é possível abrir os e-mails guardados neste { -device }, então nada as traria de volta
# Several account names.
quick-two = { $one } e { $two }
quick-more = { $one }, { $two } e mais { $n }

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Nova
quick-edit = Editar
quick-delete = Excluir
quick-delete-question = Excluir “{ $name }”?
# The page's title.
quick-title-new = Nova ação rápida
quick-title-edit = Editar ação rápida
quick-name = Nome
# An example of a name.
quick-name-placeholder = Newsletters
quick-key = Tecla
quick-key-detail = Age na conversa aberta ou nas selecionadas.
quick-key-clear = Remover a tecla
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } já é usada por: { $names }. Ao salvar, ela passa para esta ação.
# The heading over the steps below.
quick-steps = Etapas
quick-step-read = Lida ou não lida
quick-step-star = Estrela
quick-step-add-tags = Adicionar marcadores
quick-step-remove-tags = Remover marcadores
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Lembrar
quick-no-reminder = Sem lembrete
quick-remind-detail = Ela sai da caixa de entrada e volta nesse momento.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Adiar: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Depois
# A step's options; the first leaves the conversation as it is.
quick-as-is = Deixar como está
quick-mark-read = Marcar como lida
quick-mark-unread = Marcar como não lida
quick-star-on = Marcar com estrela
quick-star-off = Remover estrela
quick-choose-tag = Escolher um marcador…
quick-no-tags = Ainda não há marcadores
quick-all-tags = Não há outros marcadores
# The ✕ on a tag in the list.
quick-tag-off = Tirar “{ $tag }” da lista
quick-then-stay = Deixar onde está
quick-then-archive = Arquivar
quick-then-move = Mover
quick-folder = Pasta
quick-folder-detail = Encontrada pelo nome na conta de cada conversa.
quick-choose-folder = Escolher pasta…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Em nenhuma conta no momento: { $names }
quick-save = Salvar
quick-needs = É preciso um nome e pelo menos uma etapa.
# Its steps in a line, under its name.
quick-sum-add = Adicionar { $tags }
quick-sum-remove = Remover { $tags }
quick-sum-move = Mover para { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Mais em Ajustes › Atalhos
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Editar ações rápidas…

quick-step-copy = Copiar também para
quick-copy-detail = Uma segunda cópia, para onde quer que a conversa vá.
quick-no-copy = Sem cópia
quick-sum-copy = Copiar para { $folder }
quick-one-folder = em { $accounts } um e-mail só pode ficar em uma pasta, então uma cópia o moveria
quick-step-save = Salvar anexos em
quick-save-detail = Antes de tudo; Desfazer deixa os arquivos lá.
quick-save-off = Não salvar
quick-save-gone = Não está neste computador agora: { $folder }
quick-sum-save = Salvar anexos em { $folder }
quick-saving = { $name }: salvando anexos…
quick-saved = Arquivos salvos em { $folder }: { $n }. Desfazer os deixa lá.
quick-saved-before = Os anexos já estão em { $folder }.
quick-no-files = Nenhum anexo para salvar.
quick-saved-only = A lista mudou enquanto isso, então as outras etapas não foram feitas.
quick-no-save-folder = não é possível acessar a pasta “{ $folder }”
quick-not-saved = não foi possível salvar “{ $file }” ({ $error })
quick-not-read = não foi possível ler os anexos ({ $error })
quick-locked = criptografado, e não pode ser aberto aqui
