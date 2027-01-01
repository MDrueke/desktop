# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = BUZONES INTELIGENTES
smart-new = Nuevo buzón inteligente
smart-edit = Editar buzón inteligente…
smart-delete = Eliminar buzón inteligente

smart-title-new = Nuevo buzón inteligente
smart-title-edit = Editar buzón inteligente
smart-name = Nombre
smart-name-hint = Nombre del buzón inteligente
# Before and after the choice between any and all.
smart-match-before = Contiene mensajes que cumplen
smart-match-after = las siguientes condiciones:
smart-match = Cuántas condiciones deben cumplirse
smart-any = alguna de
smart-all = todas
smart-field = Qué comprobar
smart-how = Cómo debe coincidir
smart-value = Valor
smart-value-hint = Valor
smart-choose = Elegir…
# After a number of days.
smart-days = días
smart-condition-a11y = Condición { $n }
smart-remove = Quitar condición { $n }
smart-add = Añadir condición
smart-include-trash = Incluir mensajes de la Papelera
smart-include-sent = Incluir mensajes de Enviados
smart-save = Guardar
smart-too-long = Es demasiado para buscar a la vez. Quita una condición o acorta alguna.

## Settings › Smart mailboxes

settings-tab-smart = Buzones inteligentes
settings-smart-what = Muestra los mensajes que cumplen sus condiciones, estén donde estén. No se mueve nada.
settings-smart-none = No hay buzones inteligentes
settings-smart-how = Para crear uno, elige Nuevo buzón inteligente o pulsa + en la barra lateral.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Alguna de: { $conditions }
settings-smart-all = Todas: { $conditions }
settings-smart-delete-detail = Los mensajes que muestra se quedan donde están.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Importar de Apple Mail
smart-import-what = Trae los buzones inteligentes que tienes en Mail en este Mac.
smart-import-choose = Importar…
# The button of the window a file is chosen in.
smart-import-prompt = Importar
smart-imported = { $n ->
    [one] Se ha importado un buzón inteligente de Apple Mail.
   *[other] Se han importado { $n } buzones inteligentes de Apple Mail.
}
smart-import-none = Apple Mail no tiene ningún buzón inteligente que no esté ya aquí.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Omitidos por una condición que Nimbra no tiene: { $names }.
smart-import-unreadable = Ese archivo no contiene los buzones inteligentes de Apple Mail. Elige SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Elige SyncedSmartMailboxes.plist en ~/Library/Mail/V10/MailData. La carpeta Library está oculta: pulsa ⇧⌘G y escribe la ruta.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = Esta es la copia que guarda iCloud, que puede estar algo atrasada. Elige el archivo del propio Mail para usarlo en su lugar.
smart-import-file = Elegir archivo…

## What a condition looks at

smart-field-message = Mensaje completo
smart-field-from = De
smart-field-recipient = Cualquier destinatario
smart-field-subject = Asunto
smart-field-received = Fecha de recepción
smart-field-account = Cuenta
smart-field-flagged = Mensaje destacado
smart-field-unflagged = Mensaje no destacado
smart-field-read = Mensaje leído
smart-field-unread = Mensaje no leído
smart-field-in-mailbox = Mensaje en el buzón
smart-field-not-in-mailbox = Mensaje fuera del buzón
smart-field-attachments = Contiene adjuntos
smart-field-attachment-name = Nombre de algún adjunto

## How it matches

smart-how-contains = contiene
smart-how-contains-not = no contiene
smart-how-begins = empieza por
smart-how-ends = termina en
smart-how-is = es igual a
smart-how-is-not = no es
smart-how-today = es hoy
smart-how-within = está en los últimos
smart-how-not-within = no está en los últimos
