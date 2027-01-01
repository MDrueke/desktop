# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Acerca de Nimbra
menu-app-check-for-updates = Buscar actualizaciones…
menu-app-settings = Ajustes…
menu-app-hide-nimbra = Ocultar Nimbra
menu-app-hide-others = Ocultar otros
menu-app-show-all = Mostrar todo
menu-app-quit-nimbra = Salir de Nimbra

menu-file = Archivo
menu-file-new-message = Nuevo mensaje
menu-file-check-for-mail = Comprobar correo
menu-file-print-conversation = Imprimir conversación…
menu-file-print-this-message = Imprimir este mensaje…
menu-file-close-window = Cerrar ventana

menu-edit = Edición
menu-edit-cut = Cortar
menu-edit-copy = Copiar
menu-edit-paste = Pegar
menu-edit-select-all = Seleccionar todo
menu-edit-find-mail = Buscar correo
menu-edit-command-palette = Paleta de comandos…

menu-view = Visualización
menu-view-show-or-hide-sidebar = Mostrar u ocultar barra lateral
menu-view-show-or-hide-list = Mostrar u ocultar lista
menu-view-original-formatting-or-reader = Formato original o vista de lectura
menu-view-default-text-size = Tamaño de texto predeterminado
menu-view-bigger-text = Texto más grande
menu-view-smaller-text = Texto más pequeño
menu-view-actual-size = Tamaño real
menu-view-zoom-in = Ampliar
menu-view-zoom-out = Reducir

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Apariencia
menu-appearance-system = Sistema
menu-appearance-light = Claro
menu-appearance-dark = Oscuro
menu-appearance-switch-light-and-dark = Alternar claro y oscuro

menu-message = Mensaje
menu-message-reply = Responder
menu-message-reply-all = Responder a todos
menu-message-forward = Reenviar
menu-message-forward-as-attachment = Reenviar como adjunto
menu-message-mark-done = Marcar como hecho
menu-message-mark-read-or-unread = Marcar como leído o no leído
menu-message-star = Destacar
menu-message-snooze = Posponer…
menu-message-move-to = Mover a…
menu-message-move-to-trash = Mover a la papelera
menu-message-report-spam = Marcar como spam
menu-message-undo = Deshacer

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Ventana
menu-window-minimize = Minimizar
menu-window-close-window = Cerrar ventana

menu-window-button-minimize = Minimizar
menu-window-button-maximize = Maximizar
menu-window-button-restore = Restaurar

menu-help = Ayuda
menu-help-report-a-problem = Informar de un problema…
menu-help-keyboard-shortcuts = Atajos de teclado
menu-help-release-notes = Notas de la versión
menu-help-diagnostics = Diagnóstico…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Nuevo mensaje
menu-dock-inbox = Recibidos
menu-dock-starred = Destacados
menu-dock-snoozed = Pospuestos
menu-dock-drafts = Borradores
menu-dock-sent = Enviados

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Escribe un comando, un buzón o palabras para buscar
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Carpeta o etiqueta
        [one] Carpeta o etiqueta
       *[other] Carpeta o etiqueta para { $n } conversaciones
    }
palette-move-to = Mover a…
palette-hide-images = Ocultar imágenes en la vista de lectura
palette-show-images = Mostrar imágenes en la vista de lectura
palette-snooze = Posponer…
palette-all-inboxes = Todas las bandejas
# Beside an account's row, dimmed.
palette-account = Cuenta
# The last row while typing; $words is what was typed.
palette-search-mail = Buscar «{ $words }» en el correo
palette-inbox = Recibidos
palette-spam = Spam
palette-new-folder = Nueva carpeta…
palette-new-label = Nueva etiqueta…
# Group headings, shown in capitals.
palette-head-conversation = Esta conversación
palette-head-commands = Comandos
palette-head-go-to = Ir a
palette-head-mail = Correo
palette-head-recent = Recientes
palette-head-move-to = Mover a
palette-head-everywhere = En todas partes
# The badge before the field in Move to.
palette-move-to-badge = Mover a
palette-nowhere = Aún no hay adónde moverlo.
palette-no-matches = Sin resultados
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Mover
palette-enter-open = Abrir
palette-enter-search = Buscar
palette-enter-run = Ejecutar
palette-hint-navigate = Navegar
palette-hint-commands = Comandos
palette-hint-close = Cerrar
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = Cambiar atajo
palette-hint-remove = Quitar atajo

menu-message-view-source = Ver código fuente
palette-view-source = Ver código fuente
palette-copy-source = Copiar código fuente

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = Paleta de comandos
palette-results-a11y = Resultados
palette-count-a11y =
    { $n ->
        [one] { $n } resultado
       *[other] { $n } resultados
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = Moviendo a { $folder } en { $account }…
palette-across-moved = Movida a { $folder } en { $account }. Deshacer solo recupera el original.
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
        [one] Copiada a { $folder } en { $account }. Algo cambió mientras tanto, así que el original no se movió.
       *[other] Copiadas a { $folder } en { $account }. { $n } cambiaron mientras tanto, así que sus originales no se movieron.
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = Movida a { $folder } en { $account }. El original está en la papelera.
palette-across-failed = No se movió a { $account }, el original sigue igual: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = Algunos de sus mensajes ya están en { $account }.
palette-across-not-connected = { $account } no está conectada.
palette-across-copy-badge = Copiar a
palette-across-copy-placeholder =
    { $n ->
        [0] Carpeta de otra cuenta para una copia
        [one] Carpeta de otra cuenta para una copia
       *[other] Carpeta de otra cuenta para copiar { $n } conversaciones
    }
palette-across-enter-copy = Copiar
palette-across-copying = Copiando a { $folder } en { $account }…
palette-across-copy-done = Copiada a { $folder } en { $account }. El original se queda donde está.
palette-across-copy-failed = No se copió a { $account }: { $why }
palette-across-into-placeholder = Carpeta en { $account }
palette-across-menu-account = A { $account }…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = Esta conversación tiene un borrador sin enviar. Envíalo o descártalo primero, o copia la conversación.
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = Esta conversación no tiene ningún mensaje que mover o copiar.
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
        [one] Una está en { $account }, el resto sigue como estaba: { $why }
       *[other] { $n } están en { $account }, el resto sigue como estaba: { $why }
    }
