# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Buscando en tu correo…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Archivar todo
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Abrir { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others = { $n } más:
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Buzón
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Remitentes nuevos
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
        [one] y { $n } correo más
       *[other] y { $n } correos más
    }
# { $name } is a person or a company.
mcp-view-blocked = Bloqueado: { $name }
mcp-view-left-list = Suscripción a { $name } cancelada
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Responde en la ventana de Nimbra.
# The user said no there.
mcp-view-nothing-changed = No se ha cambiado nada.
mcp-view-mailbox-empty = No queda nada en este buzón.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Todo listo
mcp-view-nothing-left = Aquí no queda nada.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
        [one] { $n } correo vuelve más tarde.
       *[other] { $n } correos vuelven más tarde.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Archivado: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } vuelve { $when }
mcp-view-archived-all =
    { $n ->
        [one] { $n } correo archivado
       *[other] { $n } correos archivados
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = No se pudieron archivar algunos correos.
mcp-view-file-opened = { $file } está abierto en tu ordenador.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Responde al correo que he elegido en la lista de Nimbra
# The assistant's app can't take that message.
mcp-view-ask-yourself = Pide en la conversación que se responda a este correo.
mcp-view-opening = Abriendo…
mcp-view-cut = El final de este correo está en Nimbra.

## The draft

mcp-view-writing = Escribiendo el borrador…
mcp-view-no-subject = Sin asunto
# For screen readers: the text field.
mcp-view-draft-text = Texto del borrador
# { $address } is the account it is sent from.
mcp-view-from = De { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Quitar a { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Abrir en Nimbra
mcp-view-opened-in-nimbra = Abierto en el editor de Nimbra.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Editar aquí
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = La firma y el mensaje citado van debajo.
mcp-view-signed = La firma va debajo.
mcp-view-quoted = El mensaje citado va debajo.
# What became of the draft.
mcp-view-made = Borrador creado, disponible en Nimbra.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Borrador creado, para enviar desde Nimbra.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Borrador creado, para enviar desde Nimbra en tu ordenador.
mcp-view-edits = Tus cambios se envían con el mensaje. Al abrirlo, se conservan en Nimbra.
mcp-view-edited = Modificado aquí
mcp-view-confirm-there = Esperando tu confirmación en Nimbra…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Confirmado: Nimbra lo está enviando.
mcp-view-sent = Enviado.
mcp-view-not-sent = No enviado.
mcp-view-deleted = Borrador eliminado.
mcp-view-gone = Este borrador se ha enviado, eliminado o retomado en Nimbra.
mcp-view-scheduled = Programado en Nimbra: cancela allí la programación para modificarlo.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Mientras tanto, este borrador ha cambiado en otro lugar.
mcp-view-see-theirs = Ver la nueva versión
mcp-view-keep-mine = Conservar la mía

## When something doesn't work

mcp-view-failed = No ha funcionado. Vuelve a intentarlo en un momento o hazlo en Nimbra.
mcp-view-error-level = Esta cuenta no lo permite. Puedes cambiarlo en Ajustes › Asistentes MCP.
mcp-view-error-busy = Nimbra está ocupado. Vuelve a intentarlo en un momento.
mcp-view-error-too-many = Demasiadas solicitudes a la vez. Vuelve a intentarlo en un minuto.
mcp-view-error-asking = Nimbra te está preguntando otra cosa. Responde a eso primero.
mcp-view-error-open = Hay otra cosa abierta en Nimbra. Termínala o ciérrala primero.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Ya no hay nadie esperando respuesta ahí.
