# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Se caută în e-mailuri…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Arhivează tot
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Deschide { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others = Încă { $n }:
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Căsuță poștală
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Expeditori noi
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
        [one] și încă { $n } e-mail
        [few] și încă { $n } e-mailuri
       *[other] și încă { $n } de e-mailuri
    }
# { $name } is a person or a company.
mcp-view-blocked = Blocat: { $name }
mcp-view-left-list = Dezabonat de la { $name }
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Răspundeți în fereastra Nimbra.
# The user said no there.
mcp-view-nothing-changed = Nu s-a modificat nimic.
mcp-view-mailbox-empty = Nu a mai rămas nimic în această căsuță poștală.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Totul e rezolvat
mcp-view-nothing-left = Nu a mai rămas nimic aici.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
        [one] { $n } e-mail revine mai târziu.
        [few] { $n } e-mailuri revin mai târziu.
       *[other] { $n } de e-mailuri revin mai târziu.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Arhivat: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } revine { $when }
mcp-view-archived-all =
    { $n ->
        [one] { $n } e-mail arhivat
        [few] { $n } e-mailuri arhivate
       *[other] { $n } de e-mailuri arhivate
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Unele e-mailuri nu au putut fi arhivate.
mcp-view-file-opened = { $file } este deschis pe computerul dvs.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Răspundeți la e-mailul pe care l-am ales în lista Nimbra
# The assistant's app can't take that message.
mcp-view-ask-yourself = Cereți în conversație un răspuns la acest e-mail.
mcp-view-opening = Se deschide…
mcp-view-cut = Finalul acestui e-mail este în Nimbra.

## The draft

mcp-view-writing = Se scrie ciorna…
mcp-view-no-subject = Fără subiect
# For screen readers: the text field.
mcp-view-draft-text = Textul ciornei
# { $address } is the account it is sent from.
mcp-view-from = De la { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Elimină { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Deschide în Nimbra
mcp-view-opened-in-nimbra = Deschisă în fereastra de compunere din Nimbra.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Editează aici
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = Semnătura și mesajul citat apar mai jos.
mcp-view-signed = Semnătura apare mai jos.
mcp-view-quoted = Mesajul citat apare mai jos.
# What became of the draft.
mcp-view-made = Ciornă creată, disponibilă în Nimbra.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Ciornă creată, de trimis din Nimbra.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Ciornă creată, de trimis din Nimbra pe computerul dvs.
mcp-view-edits = Modificările dvs. pleacă odată cu mesajul. Dacă îl deschideți, se păstrează în Nimbra.
mcp-view-edited = Modificată aici
mcp-view-confirm-there = Se așteaptă confirmarea dvs. în Nimbra…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Confirmat: Nimbra îl trimite.
mcp-view-sent = Trimis.
mcp-view-not-sent = Netrimis.
mcp-view-deleted = Ciornă ștearsă.
mcp-view-gone = Această ciornă a fost trimisă, ștearsă sau preluată în Nimbra.
mcp-view-scheduled = Programată în Nimbra: anulați programarea acolo pentru a o modifica.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Între timp, această ciornă s-a modificat în altă parte.
mcp-view-see-theirs = Vezi versiunea nouă
mcp-view-keep-mine = Păstrează versiunea mea

## When something doesn't work

mcp-view-failed = Nu a funcționat. Încercați din nou peste câteva momente sau faceți asta în Nimbra.
mcp-view-error-level = Acest cont nu permite acest lucru. Puteți schimba asta în Setări › Asistenți MCP.
mcp-view-error-busy = Nimbra este ocupat. Încercați din nou peste câteva momente.
mcp-view-error-too-many = Prea multe cereri deodată. Încercați din nou peste un minut.
mcp-view-error-asking = Nimbra vă întreabă altceva acum. Răspundeți mai întâi la acea întrebare.
mcp-view-error-open = Altceva este deschis în Nimbra. Terminați sau închideți mai întâi.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Nimeni nu mai așteaptă un răspuns acolo.
