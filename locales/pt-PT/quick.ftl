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
        [one] { $accounts } não tem a etiqueta “{ $tag }”
       *[other] { $accounts } não têm a etiqueta “{ $tag }”
    }
quick-not-connected =
    { $count ->
        [one] { $accounts } não está ligada
       *[other] { $accounts } não estão ligadas
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] as pastas de { $accounts } ainda não são conhecidas, abra a conta uma vez
       *[other] as pastas de { $accounts } ainda não são conhecidas, abra cada conta uma vez
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = em Rascunhos, Spam ou Lixo
# Reminders are kept with the mail on this computer.
quick-no-reminders = não é possível abrir o e-mail guardado neste { -device }, pelo que nada as traria de volta
# Several account names.
quick-two = { $one } e { $two }
quick-more = { $one }, { $two } e mais { $n }

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Nova
quick-edit = Editar
quick-delete = Eliminar
quick-delete-question = Eliminar “{ $name }”?
# The page's title.
quick-title-new = Nova ação rápida
quick-title-edit = Editar ação rápida
quick-name = Nome
# An example of a name.
quick-name-placeholder = Newsletters
quick-key = Tecla
quick-key-detail = Atua na conversa aberta ou nas selecionadas.
quick-key-clear = Remover a tecla
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } já é usada por: { $names }. Ao guardar, passa para esta ação.
# The heading over the steps below.
quick-steps = Passos
quick-step-read = Lida ou não lida
quick-step-star = Estrela
quick-step-add-tags = Adicionar etiquetas
quick-step-remove-tags = Remover etiquetas
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Lembrar
quick-no-reminder = Sem lembrete
quick-remind-detail = Sai da caixa de entrada e volta nessa altura.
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
quick-choose-tag = Escolher uma etiqueta…
quick-no-tags = Ainda não há etiquetas
quick-all-tags = Não há outras etiquetas
# The ✕ on a tag in the list.
quick-tag-off = Retirar “{ $tag }” da lista
quick-then-stay = Deixar onde está
quick-then-archive = Arquivar
quick-then-move = Mover
quick-folder = Pasta
quick-folder-detail = Encontrada pelo nome na conta de cada conversa.
quick-choose-folder = Escolher pasta…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Em nenhuma conta neste momento: { $names }
quick-save = Guardar
quick-needs = É preciso um nome e pelo menos um passo.
# Its steps in a line, under its name.
quick-sum-add = Adicionar { $tags }
quick-sum-remove = Remover { $tags }
quick-sum-move = Mover para { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Mais em Definições › Atalhos
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Editar ações rápidas…

quick-step-copy = Copiar também para
quick-copy-detail = Uma segunda cópia, para onde quer que a conversa vá.
quick-no-copy = Sem cópia
quick-sum-copy = Copiar para { $folder }
quick-one-folder = em { $accounts } um e-mail só pode estar numa pasta, por isso uma cópia movê-lo-ia
quick-step-save = Guardar anexos em
quick-save-detail = Antes de tudo; Anular deixa lá os ficheiros.
quick-save-off = Não guardar
quick-save-gone = Não está neste computador agora: { $folder }
quick-sum-save = Guardar anexos em { $folder }
quick-saving = { $name }: a guardar anexos…
quick-saved = Ficheiros guardados em { $folder }: { $n }. Anular deixa-os lá.
quick-saved-before = Os anexos já estão em { $folder }.
quick-no-files = Sem anexos para guardar.
quick-saved-only = A lista mudou entretanto, por isso os outros passos não foram feitos.
quick-no-save-folder = não é possível aceder à pasta “{ $folder }”
quick-not-saved = não foi possível guardar “{ $file }” ({ $error })
quick-not-read = não foi possível ler os anexos ({ $error })
quick-locked = encriptado, e não pode ser aberto aqui
