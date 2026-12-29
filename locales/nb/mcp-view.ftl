# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Ser gjennom e-posten din…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Arkiver alle
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Åpne { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others =
    { $n ->
        [one] { $n } annen:
       *[other] { $n } andre:
    }
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Postboks
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Nye avsendere
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
        [one] og { $n } e-post til
       *[other] og { $n } e-poster til
    }
# { $name } is a person or a company.
mcp-view-blocked = Blokkerte { $name }
mcp-view-left-list = Avsluttet abonnementet hos { $name }
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Svar i Nimbras vindu.
# The user said no there.
mcp-view-nothing-changed = Ingenting ble endret.
mcp-view-mailbox-empty = Ingenting igjen i denne postboksen.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Alt er gjort
mcp-view-nothing-left = Det er ingenting igjen her.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
        [one] { $n } e-post kommer tilbake senere.
       *[other] { $n } e-poster kommer tilbake senere.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Arkivert: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } kommer tilbake { $when }
mcp-view-archived-all =
    { $n ->
        [one] { $n } e-post arkivert
       *[other] { $n } e-poster arkivert
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Noen e-poster kunne ikke arkiveres.
mcp-view-file-opened = { $file } er åpen på datamaskinen din.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Svar på e-posten jeg valgte i Nimbras liste
# The assistant's app can't take that message.
mcp-view-ask-yourself = Be om et svar på denne e-posten i samtalen.
mcp-view-opening = Åpner…
mcp-view-cut = Resten av denne e-posten er i Nimbra.

## The draft

mcp-view-writing = Skriver utkastet…
mcp-view-no-subject = Uten emne
# For screen readers: the text field.
mcp-view-draft-text = Teksten i utkastet
# { $address } is the account it is sent from.
mcp-view-from = Fra { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Fjern { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Åpne i Nimbra
mcp-view-opened-in-nimbra = Åpent i Nimbras redigeringsvindu.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Rediger her
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = Signaturen og den siterte meldingen kommer nedenfor.
mcp-view-signed = Signaturen kommer nedenfor.
mcp-view-quoted = Den siterte meldingen kommer nedenfor.
# What became of the draft.
mcp-view-made = Utkastet er opprettet og ligger i Nimbra.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Utkastet er opprettet. Send det fra Nimbra.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Utkastet er opprettet. Send det fra Nimbra på datamaskinen din.
mcp-view-edits = Endringene dine blir med meldingen. Åpner du den, beholdes de i Nimbra.
mcp-view-edited = Endret her
mcp-view-confirm-there = Venter på bekreftelsen din i Nimbra…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Bekreftet: Nimbra sender den.
mcp-view-sent = Sendt.
mcp-view-not-sent = Ikke sendt.
mcp-view-deleted = Utkastet er slettet.
mcp-view-gone = Dette utkastet er sendt, slettet eller åpnet i Nimbra.
mcp-view-scheduled = Planlagt i Nimbra: avbryt det der for å endre det.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Dette utkastet er i mellomtiden endret et annet sted.
mcp-view-see-theirs = Se det nye
mcp-view-keep-mine = Behold mitt

## When something doesn't work

mcp-view-failed = Det virket ikke. Prøv igjen om litt, eller gjør det i Nimbra.
mcp-view-error-level = Denne kontoen tillater ikke dette. Du kan endre det i Innstillinger › MCP-assistenter.
mcp-view-error-busy = Nimbra er opptatt. Prøv igjen om litt.
mcp-view-error-too-many = For mange forespørsler på én gang. Prøv igjen om et minutt.
mcp-view-error-asking = Nimbra spør deg om noe annet. Svar på det først.
mcp-view-error-open = Noe annet er åpent i Nimbra. Fullfør eller lukk det først.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Ingen venter på svar der lenger.
