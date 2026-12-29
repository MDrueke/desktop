# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Käydään läpi viestejäsi…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Arkistoi kaikki
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Avaa { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others =
    { $n ->
        [one] { $n } muu:
       *[other] { $n } muuta:
    }
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Postilaatikko
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Uudet lähettäjät
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
        [one] ja { $n } viesti lisää
       *[other] ja { $n } viestiä lisää
    }
# { $name } is a person or a company.
mcp-view-blocked = Estetty: { $name }
mcp-view-left-list = Tilaus peruttu: { $name }
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Vastaa Nimbran ikkunassa.
# The user said no there.
mcp-view-nothing-changed = Mitään ei muutettu.
mcp-view-mailbox-empty = Tässä postilaatikossa ei ole enää mitään.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Kaikki valmista
mcp-view-nothing-left = Täällä ei ole enää mitään.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
        [one] { $n } viesti palaa myöhemmin.
       *[other] { $n } viestiä palaa myöhemmin.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Arkistoitu: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } palaa { $when }
mcp-view-archived-all =
    { $n ->
        [one] { $n } viesti arkistoitu
       *[other] { $n } viestiä arkistoitu
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Joitakin viestejä ei voitu arkistoida.
mcp-view-file-opened = { $file } on auki tietokoneellasi.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Vastaa viestiin, jonka valitsin Nimbran luettelosta
# The assistant's app can't take that message.
mcp-view-ask-yourself = Pyydä keskustelussa vastaamaan tähän viestiin.
mcp-view-opening = Avataan…
mcp-view-cut = Viestin loppuosa on Nimbrassa.

## The draft

mcp-view-writing = Luonnosta kirjoitetaan…
mcp-view-no-subject = Ei aihetta
# For screen readers: the text field.
mcp-view-draft-text = Luonnoksen teksti
# { $address } is the account it is sent from.
mcp-view-from = Lähettäjä: { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Poista { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Avaa Nimbrassa
mcp-view-opened-in-nimbra = Avoinna Nimbran viestieditorissa.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Muokkaa tässä
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = Allekirjoitus ja lainattu viesti tulevat tämän alle.
mcp-view-signed = Allekirjoitus tulee tämän alle.
mcp-view-quoted = Lainattu viesti tulee tämän alle.
# What became of the draft.
mcp-view-made = Luonnos luotu, löytyy Nimbrasta.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Luonnos luotu. Lähetä se Nimbrasta.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Luonnos luotu. Lähetä se tietokoneesi Nimbrasta.
mcp-view-edits = Muutoksesi lähtevät viestin mukana. Jos avaat sen, ne säilyvät Nimbrassa.
mcp-view-edited = Muutettu tässä
mcp-view-confirm-there = Odotetaan vahvistustasi Nimbrassa…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Vahvistettu: Nimbra lähettää viestiä.
mcp-view-sent = Lähetetty.
mcp-view-not-sent = Ei lähetetty.
mcp-view-deleted = Luonnos poistettu.
mcp-view-gone = Tämä luonnos on lähetetty, poistettu tai avattu Nimbrassa.
mcp-view-scheduled = Ajastettu Nimbrassa: peru ajastus siellä, jos haluat muuttaa viestiä.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Tätä luonnosta on sillä välin muutettu muualla.
mcp-view-see-theirs = Näytä uusi
mcp-view-keep-mine = Pidä omani

## When something doesn't work

mcp-view-failed = Se ei onnistunut. Yritä hetken päästä uudelleen tai tee se Nimbrassa.
mcp-view-error-level = Tämä tili ei salli tätä. Voit muuttaa sitä kohdassa Asetukset › MCP-avustajat.
mcp-view-error-busy = Nimbra on kiireinen. Yritä hetken päästä uudelleen.
mcp-view-error-too-many = Liian monta pyyntöä kerralla. Yritä uudelleen minuutin päästä.
mcp-view-error-asking = Nimbra kysyy sinulta jotain muuta. Vastaa ensin siihen.
mcp-view-error-open = Nimbrassa on jotain muuta auki. Viimeistele tai sulje se ensin.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Kukaan ei enää odota siellä vastausta.
