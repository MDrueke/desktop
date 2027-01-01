## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } conversación
       *[other] { $n } conversaciones
    }
# Everything was as the action would set it.
quick-nothing = { $name }: nada que cambiar.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } se quedó como estaba: { $why }.
       *[other] { $n } se quedaron como estaban: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
        [one] { $accounts } no tiene la carpeta «{ $folder }»
       *[other] { $accounts } no tienen la carpeta «{ $folder }»
    }
quick-no-tag =
    { $count ->
        [one] { $accounts } no tiene la etiqueta «{ $tag }»
       *[other] { $accounts } no tienen la etiqueta «{ $tag }»
    }
quick-not-connected =
    { $count ->
        [one] { $accounts } no está conectada
       *[other] { $accounts } no están conectadas
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] las carpetas de { $accounts } aún no se conocen, abre la cuenta una vez
       *[other] las carpetas de { $accounts } aún no se conocen, abre cada cuenta una vez
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = en Borradores, Spam o Papelera
# Reminders are kept with the mail on this computer.
quick-no-reminders = el correo guardado en este { -device } no se puede abrir, así que nada las traería de vuelta
# Several account names.
quick-two = { $one } y { $two }
quick-more = { $one }, { $two } y { $n } más

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Nueva
quick-edit = Editar
quick-delete = Eliminar
quick-delete-question = ¿Eliminar «{ $name }»?
# The page's title.
quick-title-new = Nueva acción rápida
quick-title-edit = Editar acción rápida
quick-name = Nombre
# An example of a name.
quick-name-placeholder = Boletines
quick-key = Tecla
quick-key-detail = Actúa sobre la conversación abierta o las seleccionadas.
quick-key-clear = Quitar la tecla
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } ya se usa en: { $names }. Al guardar, pasa a esta acción.
# The heading over the steps below.
quick-steps = Pasos
quick-step-read = Leído o no leído
quick-step-star = Estrella
quick-step-add-tags = Añadir etiquetas
quick-step-remove-tags = Quitar etiquetas
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Recordarme
quick-no-reminder = Sin recordatorio
quick-remind-detail = Sale de la bandeja de entrada y vuelve en ese momento.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Posponer: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Después
# A step's options; the first leaves the conversation as it is.
quick-as-is = Dejar como está
quick-mark-read = Marcar como leído
quick-mark-unread = Marcar como no leído
quick-star-on = Destacar
quick-star-off = Quitar estrella
quick-choose-tag = Elegir una etiqueta…
quick-no-tags = Aún no hay etiquetas
quick-all-tags = No hay más etiquetas
# The ✕ on a tag in the list.
quick-tag-off = Quitar «{ $tag }» de la lista
quick-then-stay = Dejarla donde está
quick-then-archive = Archivar
quick-then-move = Mover
quick-folder = Carpeta
quick-folder-detail = Se busca por su nombre en la cuenta de cada conversación.
quick-choose-folder = Elegir carpeta…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Ahora no está en ninguna cuenta: { $names }
quick-save = Guardar
quick-needs = Necesita un nombre y al menos un paso.
# Its steps in a line, under its name.
quick-sum-add = Añadir { $tags }
quick-sum-remove = Quitar { $tags }
quick-sum-move = Mover a { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Más en Ajustes › Atajos
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Editar acciones rápidas…

quick-step-copy = Copiar también en
quick-copy-detail = Una segunda copia, vaya donde vaya la conversación.
quick-no-copy = Sin copia
quick-sum-copy = Copiar en { $folder }
quick-one-folder = en { $accounts } un correo solo puede estar en una carpeta, así que una copia lo movería
quick-step-save = Guardar los adjuntos en
quick-save-detail = Antes que nada; Deshacer deja los archivos allí.
quick-save-off = No guardar
quick-save-gone = No está en este ordenador ahora: { $folder }
quick-sum-save = Guardar los adjuntos en { $folder }
quick-saving = { $name }: guardando los adjuntos…
quick-saved = Archivos guardados en { $folder }: { $n }. Deshacer los deja allí.
quick-saved-before = Los adjuntos ya están en { $folder }.
quick-no-files = No hay adjuntos que guardar.
quick-saved-only = La lista cambió mientras tanto, así que no se hicieron los demás pasos.
quick-no-save-folder = no se puede acceder a la carpeta «{ $folder }»
quick-not-saved = no se pudo guardar «{ $file }» ({ $error })
quick-not-read = no se pudieron leer los adjuntos ({ $error })
quick-locked = cifrado, y no se puede abrir aquí
