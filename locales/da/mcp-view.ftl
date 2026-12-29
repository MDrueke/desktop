# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Ser din mail igennem…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Arkivér alle
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Åbn { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others =
    { $n ->
        [one] { $n } anden:
       *[other] { $n } andre:
    }
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Postkasse
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Nye afsendere
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
        [one] og { $n } mail mere
       *[other] og { $n } mails mere
    }
# { $name } is a person or a company.
mcp-view-blocked = { $name } er blokeret
mcp-view-left-list = Afmeldt fra { $name }
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Svar i Nimbras vindue.
# The user said no there.
mcp-view-nothing-changed = Intet blev ændret.
mcp-view-mailbox-empty = Der er ikke mere i denne postkasse.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Alt er klaret
mcp-view-nothing-left = Der er ikke mere her.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
        [one] { $n } mail kommer tilbage senere.
       *[other] { $n } mails kommer tilbage senere.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Arkiveret: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } kommer tilbage { $when }
mcp-view-archived-all =
    { $n ->
        [one] { $n } mail arkiveret
       *[other] { $n } mails arkiveret
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Nogle mails kunne ikke arkiveres.
mcp-view-file-opened = { $file } er åben på din computer.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Svar på den mail, jeg valgte på Nimbras liste
# The assistant's app can't take that message.
mcp-view-ask-yourself = Bed om et svar på denne mail i samtalen.
mcp-view-opening = Åbner…
mcp-view-cut = Resten af denne mail er i Nimbra.

## The draft

mcp-view-writing = Skriver kladden…
mcp-view-no-subject = Intet emne
# For screen readers: the text field.
mcp-view-draft-text = Kladdens tekst
# { $address } is the account it is sent from.
mcp-view-from = Fra { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Fjern { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Åbn i Nimbra
mcp-view-opened-in-nimbra = Åben i Nimbras beskedvindue.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Rediger her
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = Signaturen og den citerede besked kommer nedenunder.
mcp-view-signed = Signaturen kommer nedenunder.
mcp-view-quoted = Den citerede besked kommer nedenunder.
# What became of the draft.
mcp-view-made = Kladden er oprettet og ligger i Nimbra.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Kladden er oprettet. Send den fra Nimbra.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Kladden er oprettet. Send den fra Nimbra på din computer.
mcp-view-edits = Dine ændringer sendes med beskeden. Åbner du den, bevares de i Nimbra.
mcp-view-edited = Ændret her
mcp-view-confirm-there = Venter på din bekræftelse i Nimbra…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Bekræftet: Nimbra sender den.
mcp-view-sent = Sendt.
mcp-view-not-sent = Ikke sendt.
mcp-view-deleted = Kladden er slettet.
mcp-view-gone = Denne kladde er sendt, slettet eller åbnet i Nimbra.
mcp-view-scheduled = Planlagt i Nimbra: annuller den der for at ændre den.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Denne kladde er imens blevet ændret et andet sted.
mcp-view-see-theirs = Se den nye
mcp-view-keep-mine = Behold min

## When something doesn't work

mcp-view-failed = Det virkede ikke. Prøv igen om lidt, eller gør det i Nimbra.
mcp-view-error-level = Denne konto tillader det ikke. Du kan ændre det i Indstillinger › MCP-assistenter.
mcp-view-error-busy = Nimbra har travlt. Prøv igen om lidt.
mcp-view-error-too-many = For mange forespørgsler på én gang. Prøv igen om et minut.
mcp-view-error-asking = Nimbra spørger dig om noget andet. Svar på det først.
mcp-view-error-open = Noget andet er åbent i Nimbra. Gør det færdigt, eller luk det først.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Der er ikke længere nogen, der venter på svar der.
