# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Mostrar u ocultar barra lateral
sidebar-back = Atrás
sidebar-forward = Adelante
sidebar-check-mail = Comprobar correo

## Offline

sidebar-offline = Sin conexión
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting =
    { $n ->
        [one] Sin conexión · { $n } acción en espera
       *[other] Sin conexión · { $n } acciones en espera
    }
sidebar-offline-detail = Los cambios se guardan y se envían cuando vuelva la conexión
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } tarda en responder
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting =
    { $n ->
        [one] { $n } acción en espera
       *[other] { $n } acciones en espera
    }
sidebar-waiting-detail = Los cambios se guardan y se envían en cuanto responda el servidor

## Search field

sidebar-search = Buscar en el correo
sidebar-clear-search = Borrar búsqueda
sidebar-tree-a11y = Buzones

## Section titles, drawn in capitals

sidebar-section-split = CATEGORÍAS DE LA BANDEJA DE ENTRADA
sidebar-section-accounts = CUENTAS
sidebar-section-mailbox = BUZÓN
sidebar-section-labels = ETIQUETAS
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = CARPETAS
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = MARCAS
sidebar-section-shared = COMPARTIDOS

## Rows

sidebar-all-inboxes = Todas las bandejas
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n } ocultos
sidebar-hide-again = Volver a ocultarlos
sidebar-new-label = Nueva etiqueta
sidebar-new-folder = Nueva carpeta
sidebar-new-tag = Nueva marca
sidebar-account-folders-a11y = { $account }, carpetas
sidebar-account-labels-a11y = { $account }, etiquetas
sidebar-new-folder-in = Nueva carpeta en { $account }
sidebar-new-label-in = Nueva etiqueta en { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Mostrar etiquetas internas
sidebar-show-folders-inside = Mostrar carpetas internas
sidebar-hide-labels-inside = Ocultar etiquetas internas
sidebar-hide-folders-inside = Ocultar carpetas internas

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Equipo
sidebar-demo-calendar = Calendario
sidebar-demo-newsletters = Boletines
sidebar-demo-other = Otros
sidebar-demo-product = Producto
sidebar-demo-design = Diseño
sidebar-demo-finance = Finanzas
sidebar-demo-travel = Viajes
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Trabajo · 3 cuentas

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Reiniciar
sidebar-update-install = Actualizar
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } está listo
sidebar-update-available = Nimbra { $version } está disponible
sidebar-update-restart-detail = Reinicia Nimbra para actualizar
sidebar-update-install-detail = Instala la actualización
# $version is the version just installed.
sidebar-just-updated = Nimbra se acaba de actualizar a { $version }
sidebar-read-changelog = Leer el registro de cambios
sidebar-open-release-notes = Abrir las notas de la versión
sidebar-dismiss = Cerrar

## The Settings row at the bottom

sidebar-settings = Ajustes
sidebar-add-account = Añadir cuenta
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } cuenta
       *[other] { $n } cuentas
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Descargando correo
sidebar-counting = Contando correo
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent }%
sidebar-downloading-tip = El correo se guarda en este equipo para abrirlo y buscar en él sin el servidor
sidebar-downloaded = Correo descargado
