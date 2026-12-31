# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Las { $n } seleccionadas
# Some threads are picked; { $n } is how many.
list-selected = { $n } seleccionadas
list-select-all = Seleccionar todo
list-clear-selection = Borrar selección
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Se seleccionó la primera conversación ({ $count }).
       *[other] Se seleccionaron las primeras { $count } conversaciones.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } conversación seleccionada
       *[other] { $n } conversaciones seleccionadas
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Marcar como hecho
list-move-to-inbox = Mover a Recibidos
list-read-or-unread = Leído o no leído
list-star = Destacar
list-label = Etiquetar
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Recibido
list-move-to = Mover a
list-snooze = Posponer
list-spam = Spam
list-trash = Papelera
list-select = Seleccionar
list-deselect = Deseleccionar
list-saving-to-drafts = Guardando en Borradores
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Guardado localmente, esperando para sincronizar
list-scheduled-to-send = Envío programado
list-remind-if-no-reply = Recordarme si no hay respuesta en 3 días

## Pull to refresh

list-pull-to-refresh = Desliza para actualizar
list-release-to-refresh = Suelta para actualizar
list-checking-for-mail = Comprobando correo…
# Shown when a refresh has finished.
list-pull-done = Listo

## The list's header

# Filter: every thread.
list-filter-all = Todos
# Filter: unread threads only.
list-filter-unread = No leídos
list-filter-needs-reply = Por responder
list-compose = Redactar
list-new-message = Nuevo mensaje

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Nada sin leer en { $mailbox }
list-empty-unread-line = Lo que ya leíste sigue aquí.
list-empty-search-title = Sin resultados
# { $query } is what was searched for.
list-empty-search-line = Nada coincide con «{ $query }».
list-search-for = Resultados para “{ $query }”
list-create-filter = Crear filtro
list-search-count =
    { $n ->
        [one] { $count } resultado
       *[other] { $count } resultados
    }
list-search-about =
    { $n ->
        [one] Unos { $count } resultado
       *[other] Unos { $count } resultados
    }
list-empty-unlisted-title = Aún no está todo
list-empty-unlisted-line = No se pudo comprobar el resto. Vuelve a cargar para intentarlo de nuevo.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Nada en { $mailbox }
list-empty-snoozed-line = Pulsa H en una conversación para apartarla hasta más tarde.
new-senders-show-all = Mostrar todo ({ $n })
list-empty-screener-title = Nadie está esperando
list-empty-screener-line = El correo de personas que no conoces espera aquí tu respuesta.
list-empty-scheduled-line = Los mensajes que envíes más tarde esperan aquí hasta que salgan.
list-empty-reminders-line = Pulsa H y elige «Recordarme si no hay respuesta» para que te avisemos cuando nadie conteste.
list-empty-line = Las conversaciones aparecerán aquí.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Nada sin leer.
        [one] { $count } conversación sin leer.
       *[other] { $count } conversaciones sin leer.
    }
list-idle-drafts-line = Los mensajes que empezaste esperan aquí hasta que los envíes.
# Beside the J and K keys: they move through the list.
list-idle-move = Navegar
# Beside the Return key: it opens the conversation.
list-idle-open = Abrir

## Inbox Zero

list-inbox-zero = Inbox Zero.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Pulsa
list-undo-after = para deshacer
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Programados
list-mailbox-trash = Papelera
list-mailbox-spam = Spam
list-mailbox-inbox = Recibidos
list-mailbox-drafts = Borradores
list-mailbox-sent = Enviados
list-mailbox-done = Hechos

## The list's sections

list-section-senders = REMITENTES NUEVOS
list-section-starred = DESTACADOS
list-section-rest = TODO LO DEMÁS

## Dragging threads

list-drag-other-account = Esas conversaciones pertenecen a otra cuenta, y esta no puede recibirlas.
list-drag-already-in-inbox = Ya está en Recibidos.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Yo

## Screen readers

list-filters-a11y = Filtro
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = No leída
list-row-starred-a11y = Destacada
list-row-draft = Borrador
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } y { $n } más
       *[other] { $sender } y { $n } más
    }
list-row-snoozed-a11y = Pospuesta hasta { $when }
list-row-reminder-a11y = Vuelve { $when } si nadie responde
list-row-messages-a11y =
    { $n ->
        [one] { $n } mensaje
       *[other] { $n } mensajes
    }
list-row-group-a11y = Grupo
list-group-count-more-a11y = { $n } o más
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Volver a Recibidos
list-group-done-title =
    { $n ->
        [one] ¿Marcar { $n } conversación como hecha?
       *[other] ¿Marcar { $n } conversaciones como hechas?
    }
list-group-trash-title =
    { $n ->
        [one] ¿Mover { $n } conversación a la papelera?
       *[other] ¿Mover { $n } conversaciones a la papelera?
    }
list-group-ask-starred =
    { $n ->
        [one] { $n } de ellas está destacada.
       *[other] { $n } de ellas están destacadas.
    }
list-group-ask-older = Las conversaciones más antiguas con este remitente se quedan.
list-row-invite-a11y = Invitación
list-row-attachments-a11y = Adjuntos
list-row-note-a11y = Nota: { $note }
list-loading-a11y = Cargando correo
list-loading-more-a11y = Cargando más conversaciones

list-duplicate-also-in = También en { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Todos los archivos
files-kind-image = Imágenes
files-kind-pdf = PDF
files-kind-document = Documentos
files-kind-sheet = Hojas de cálculo
files-kind-slides = Presentaciones
files-kind-video = Vídeos
files-kind-audio = Audio
files-kind-archive = Archivos ZIP
files-kind-invite = Invitaciones
files-kind-code = Código
files-kind-other = Otros archivos
files-anyone = Cualquiera
files-you = Yo
files-find = Buscar un archivo
files-kinds-a11y = Tipo de archivo
files-senders-a11y = Enviado por
files-since = Archivos desde { $date }
files-everything = Todos los archivos
files-kept = Archivos del correo guardado de cada cuenta
files-keep-more = Guardar correo más antiguo
files-downloading = El correo más antiguo aún se está descargando.
files-empty = Aún no hay archivos
files-empty-line = Archivos que has enviado y recibido.
files-empty-match = Ningún archivo coincide
files-show-all = Mostrar todos los archivos
files-save-all = Guardar todos
files-clear = Borrar
files-picked = { $n ->
    [one] 1 archivo elegido
   *[other] { $n } archivos elegidos
}
files-saved = { $n ->
    [one] Se guardó 1 archivo en { $folder }.
   *[other] Se guardaron { $n } archivos en { $folder }.
}
