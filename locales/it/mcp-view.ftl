# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Ricerca nella tua posta…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Archivia tutto
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Apri { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others =
    { $n ->
        [one] { $n } altra:
       *[other] { $n } altre:
    }
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Casella
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Nuovi mittenti
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
        [one] e { $n } altra email
       *[other] e altre { $n } email
    }
# { $name } is a person or a company.
mcp-view-blocked = Bloccato: { $name }
mcp-view-left-list = Iscrizione a { $name } annullata
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Rispondi nella finestra di Nimbra.
# The user said no there.
mcp-view-nothing-changed = Non è stato modificato nulla.
mcp-view-mailbox-empty = In questa casella non è rimasto nulla.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Tutto fatto
mcp-view-nothing-left = Qui non è rimasto nulla.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
        [one] { $n } email torna più tardi.
       *[other] { $n } email tornano più tardi.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Archiviata: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } torna { $when }
mcp-view-archived-all =
    { $n ->
        [one] { $n } email archiviata
       *[other] { $n } email archiviate
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Non è stato possibile archiviare alcune email.
mcp-view-file-opened = { $file } è aperto sul tuo computer.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Rispondi all’email che ho scelto nell’elenco di Nimbra
# The assistant's app can't take that message.
mcp-view-ask-yourself = Chiedi nella conversazione di rispondere a questa email.
mcp-view-opening = Apertura…
mcp-view-cut = La fine di questa email è in Nimbra.

## The draft

mcp-view-writing = Scrittura della bozza…
mcp-view-no-subject = Nessun oggetto
# For screen readers: the text field.
mcp-view-draft-text = Testo della bozza
# { $address } is the account it is sent from.
mcp-view-from = Da { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Rimuovi { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Apri in Nimbra
mcp-view-opened-in-nimbra = Aperta nel composer di Nimbra.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Modifica qui
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = La firma e il messaggio citato vanno qui sotto.
mcp-view-signed = La firma va qui sotto.
mcp-view-quoted = Il messaggio citato va qui sotto.
# What became of the draft.
mcp-view-made = Bozza creata, disponibile in Nimbra.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Bozza creata, da inviare da Nimbra.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Bozza creata, da inviare da Nimbra sul tuo computer.
mcp-view-edits = Le tue modifiche partono con il messaggio. Se lo apri, restano in Nimbra.
mcp-view-edited = Modificata qui
mcp-view-confirm-there = In attesa della tua conferma in Nimbra…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Confermato: Nimbra lo sta inviando.
mcp-view-sent = Inviato.
mcp-view-not-sent = Non inviato.
mcp-view-deleted = Bozza eliminata.
mcp-view-gone = Questa bozza è stata inviata, eliminata o ripresa in Nimbra.
mcp-view-scheduled = Programmata in Nimbra: annulla lì la programmazione per modificarla.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Nel frattempo questa bozza è cambiata altrove.
mcp-view-see-theirs = Vedi la nuova versione
mcp-view-keep-mine = Mantieni la mia

## When something doesn't work

mcp-view-failed = Non ha funzionato. Riprova tra un momento o fallo in Nimbra.
mcp-view-error-level = Questo account non lo consente. Puoi modificarlo in Impostazioni › Assistenti MCP.
mcp-view-error-busy = Nimbra è occupato. Riprova tra un momento.
mcp-view-error-too-many = Troppe richieste insieme. Riprova tra un minuto.
mcp-view-error-asking = Nimbra ti sta chiedendo un’altra cosa. Rispondi prima a quella.
mcp-view-error-open = In Nimbra è aperto qualcos’altro. Prima completalo o chiudilo.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Lì nessuno aspetta più una risposta.
