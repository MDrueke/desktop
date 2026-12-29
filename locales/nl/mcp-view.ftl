# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Je e-mail wordt doorzocht…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Archiveer alles
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Open { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others = { $n } andere:
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Mailbox
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Nieuwe afzenders
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
        [one] en nog { $n } e-mail
       *[other] en nog { $n } e-mails
    }
# { $name } is a person or a company.
mcp-view-blocked = Geblokkeerd: { $name }
mcp-view-left-list = Afgemeld bij { $name }
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Antwoord in het venster van Nimbra.
# The user said no there.
mcp-view-nothing-changed = Er is niets gewijzigd.
mcp-view-mailbox-empty = Er staat niets meer in deze mailbox.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Alles klaar
mcp-view-nothing-left = Hier staat niets meer.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
        [one] { $n } e-mail komt later terug.
       *[other] { $n } e-mails komen later terug.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Gearchiveerd: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } komt { $when } terug
mcp-view-archived-all =
    { $n ->
        [one] { $n } e-mail gearchiveerd
       *[other] { $n } e-mails gearchiveerd
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Sommige e-mails konden niet worden gearchiveerd.
mcp-view-file-opened = { $file } is geopend op je computer.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Beantwoord de e-mail die ik in de Nimbra-lijst heb gekozen
# The assistant's app can't take that message.
mcp-view-ask-yourself = Vraag in het gesprek om deze e-mail te beantwoorden.
mcp-view-opening = Openen…
mcp-view-cut = Het einde van deze e-mail staat in Nimbra.

## The draft

mcp-view-writing = Het concept wordt geschreven…
mcp-view-no-subject = Geen onderwerp
# For screen readers: the text field.
mcp-view-draft-text = Tekst van het concept
# { $address } is the account it is sent from.
mcp-view-from = Van { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Verwijder { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Open in Nimbra
mcp-view-opened-in-nimbra = Geopend in het opstelvenster van Nimbra.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Wijzig hier
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = De handtekening en het geciteerde bericht komen hieronder.
mcp-view-signed = De handtekening komt hieronder.
mcp-view-quoted = Het geciteerde bericht komt hieronder.
# What became of the draft.
mcp-view-made = Concept gemaakt, beschikbaar in Nimbra.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Concept gemaakt, te versturen vanuit Nimbra.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Concept gemaakt, te versturen vanuit Nimbra op je computer.
mcp-view-edits = Je wijzigingen gaan mee met het bericht. Als je het opent, blijven ze in Nimbra bewaard.
mcp-view-edited = Hier gewijzigd
mcp-view-confirm-there = Wachten op je bevestiging in Nimbra…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Bevestigd: Nimbra verstuurt het.
mcp-view-sent = Verstuurd.
mcp-view-not-sent = Niet verstuurd.
mcp-view-deleted = Concept verwijderd.
mcp-view-gone = Dit concept is verstuurd, verwijderd of verder bewerkt in Nimbra.
mcp-view-scheduled = Gepland in Nimbra: annuleer de planning daar om het te wijzigen.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Dit concept is intussen ergens anders gewijzigd.
mcp-view-see-theirs = Bekijk de nieuwe versie
mcp-view-keep-mine = Behoud die van mij

## When something doesn't work

mcp-view-failed = Het is niet gelukt. Probeer het zo opnieuw of doe het in Nimbra.
mcp-view-error-level = Dit account staat dit niet toe. Je kunt het wijzigen in Instellingen › MCP-assistenten.
mcp-view-error-busy = Nimbra is even druk. Probeer het zo opnieuw.
mcp-view-error-too-many = Te veel verzoeken tegelijk. Probeer het over een minuut opnieuw.
mcp-view-error-asking = Nimbra vraagt je al iets anders. Beantwoord dat eerst.
mcp-view-error-open = Er staat iets anders open in Nimbra. Maak het eerst af of sluit het.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Daar wacht niemand meer op een antwoord.
