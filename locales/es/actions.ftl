# A row's right-click menu in the message list.

actions-menu-mark-read = Marcar como leído
actions-menu-mark-unread = Marcar como no leído
actions-menu-star = Destacar
actions-menu-unstar = Quitar estrella
actions-menu-mark-done = Marcar como hecho
actions-menu-move-to-inbox = Mover a Recibidos
actions-menu-move-to-trash = Mover a la papelera
actions-menu-delete-forever = Eliminar definitivamente
actions-menu-report-spam = Marcar como spam
actions-menu-open-in-gmail = Abrir en Gmail
actions-menu-find-from = Correo de { $address }
actions-menu-find-with = Todo el correo con { $address }
actions-menu-find-subject = Correo con este asunto

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Cargando { $service } por primera vez…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Cargando tu correo por primera vez…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } conversación
       *[other] { $n } conversaciones
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Reiniciar
actions-menu-update = Actualizar
actions-menu-updating = Actualizando a Nimbra { $version }…
actions-menu-checking = Comprobando Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Cerrar
actions-notice-in-palette-a11y = { $action } también está en la paleta de comandos, { $key }.
actions-menu-undo = Deshacer
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Enviado

# The composer's From menu.
actions-menu-edit-addresses = Editar direcciones…

# The label picker.
actions-menu-search = Buscar
actions-menu-no-matches = Sin resultados
actions-menu-labels-need-account = Las etiquetas requieren una cuenta conectada.
actions-menu-one-account = Elige conversaciones de una sola cuenta.
actions-menu-no-labels = Aún no tienes etiquetas.
actions-menu-no-tags = Aún no tienes marcas.
actions-menu-create-new = Crear nueva…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Recibidos
actions-menu-spam = Spam
actions-menu-nowhere = Aún no hay adónde moverlo.

actions-menu-copy = Copiar
actions-menu-open-link = Abrir enlace
actions-menu-copy-link = Copiar enlace
actions-menu-save-image = Guardar imagen como…
actions-menu-copy-image = Copiar imagen
actions-menu-open-image = Abrir imagen
actions-menu-copy-nimbra-link = Copiar enlace de Nimbra
actions-link-copied = Enlace copiado
actions-address-copied = Dirección copiada

# The composer's signature menu.
actions-menu-no-signature = Sin firma
actions-menu-edit-signatures = Editar firmas…
actions-menu-reset-signature = Restablecer la firma guardada
# A signature saved without a name.
actions-menu-untitled-signature = Sin título

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Editar…
actions-menu-new-folder-inside = Nueva carpeta dentro…
actions-menu-delete-folder = Eliminar carpeta…
actions-menu-new-label-inside = Nueva etiqueta dentro…
actions-menu-delete-label = Eliminar etiqueta…
actions-menu-delete-tag = Eliminar marca…
actions-menu-move-up = Subir
actions-menu-move-down = Bajar
actions-menu-mute-notifications = Silenciar notificaciones
actions-menu-unmute-notifications = Activar notificaciones

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Mostrar en la barra lateral
actions-menu-show-mailbox = Mostrar { $name }
actions-menu-show-all-hidden = Mostrar todos
actions-menu-sidebar-settings = Ajustes de la barra lateral…
actions-menu-hide-from-sidebar = Ocultar de la barra lateral
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Restablecer orden de las categorías de la bandeja de entrada
        [labels] Restablecer orden de Etiquetas
        [folders] Restablecer orden de Carpetas
       *[other] Restablecer orden de Buzones
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Vaciar spam…
       *[trash] Vaciar papelera…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Vista de lectura
actions-menu-original = Vista original
actions-menu-forward-attachment = Reenviar como adjunto
actions-menu-print-conversation = Imprimir conversación
actions-menu-print = Imprimir
actions-menu-save-all-attachments = Guardar todos los adjuntos
actions-menu-avatar-color = Color del avatar
actions-menu-always-show-in = Mostrar siempre en…
actions-menu-category-automatic = Automático
actions-menu-category-put = { $name } se mostrará siempre en { $category }
actions-menu-category-put-automatic = { $name } vuelve a clasificarse automáticamente
actions-menu-filter-like-this = Filtrar mensajes como este
actions-menu-block-name = Bloquear a { $name }
actions-menu-unblock-name = Desbloquear a { $name }
actions-menu-delete-message = Eliminar este mensaje
actions-menu-restore-message = Restaurar este mensaje
actions-menu-mark-unread-from-here = Marcar como no leído desde aquí
actions-menu-translate = Traducir
actions-menu-remind-if-no-reply = Recordarme si no hay respuesta

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Vaciando { $name }…
actions-empty-already = No había nada en { $name }.
actions-emptied =
    { $n ->
        [one] Se eliminó definitivamente { $n } mensaje de { $name }.
       *[other] Se eliminaron definitivamente { $n } mensajes de { $name }.
    }
# Shown with the error that stopped it.
actions-empty-failed = No se vació { $name }
# { $email } is another account's address.
actions-empty-other-account = Para vaciar { $name } en { $email }, abre esa cuenta y vacíalo allí una vez.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Spam
actions-bin-trash = Papelera

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] Se eliminó definitivamente { $n } conversación.
       *[other] Se eliminaron definitivamente { $n } conversaciones.
    }
# { $email } is another account's address.
actions-delete-other-account = Para eliminar definitivamente de { $email }, abre esa cuenta y elimina allí una vez.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = { $n } descartados
actions-removed-many-trash = { $n } movidas a la papelera
actions-removed-many-inbox = { $n } movidas a Recibidos
actions-removed-many-spam = { $n } marcadas como spam
actions-removed-many-restored = { $n } restauradas
actions-removed-many-done = { $n } marcadas como hechas

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Borrador descartado
actions-removed-trash = Movida a la papelera
actions-removed-inbox = Movida a Recibidos
actions-removed-spam = Marcada como spam
actions-removed-restored = Restaurada
actions-removed-done = Marcada como hecha

# The times offered when snoozing.
actions-snooze-later-today = Más tarde hoy
actions-snooze-in-three-hours = En tres horas
actions-snooze-tomorrow-morning = Mañana por la mañana
actions-snooze-this-weekend = Este fin de semana
actions-snooze-next-week = La próxima semana
actions-snooze-no-reply-three-days = Recordarme si no hay respuesta en 3 días
actions-snooze-no-reply-week = Recordarme si no hay respuesta en una semana

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Volverá { $when } si nadie responde
actions-snoozed-until = Pospuesta hasta { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] «{ $subject }» no se pudo cambiar y ha vuelto a la lista: { $error }
       *[no] «{ $subject }» no se pudo cambiar: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Aún sin respuesta
actions-woke-back = Vuelve de posponer
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Esta cuenta no está conectada ahora mismo.
actions-not-in-mailbox = Esta conversación ya no está en el buzón abierto.

# Marking done what may be done already.
actions-marked-done = Marcada como hecha.
actions-done-already =
    { $n ->
        [one] Esta conversación ya está hecha.
       *[other] Estas conversaciones ya están hechas.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Ninguna
actions-swipe-done = Hecho
actions-swipe-snooze = Posponer
actions-swipe-trash = Papelera
actions-swipe-read = Leído
actions-swipe-star = Destacar

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Recibidos
actions-swipe-button-inbox-tip = Mover a Recibidos
actions-swipe-button-done = Hecho
actions-swipe-button-done-tip = Marcar como hecho
actions-swipe-button-snooze = Posponer
actions-swipe-button-snooze-tip = Posponer
actions-swipe-button-delete = Eliminar
actions-swipe-button-delete-tip = Eliminar definitivamente
actions-swipe-button-trash = Papelera
actions-swipe-button-trash-tip = Mover a la papelera
actions-swipe-button-read = Leído
actions-swipe-button-read-tip = Marcar como leído
actions-swipe-button-unread = No leído
actions-swipe-button-unread-tip = Marcar como no leído
actions-swipe-button-star = Destacar
actions-swipe-button-star-tip = Destacar
actions-swipe-button-unstar = Quitar
actions-swipe-button-unstar-tip = Quitar estrella
actions-message-deleted = Mensaje movido a la papelera
actions-menu-send-now = Enviar ahora

actions-menu-view-source = Ver código fuente
actions-menu-appearance = Apariencia

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Acciones de la conversación
actions-menu-mailbox-a11y = Acciones del buzón
actions-menu-account-a11y = Acciones de la cuenta
actions-menu-label-a11y = Acciones de la etiqueta
actions-menu-image-a11y = Acciones de la imagen
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Mes anterior
actions-snooze-next-month-a11y = Mes siguiente
