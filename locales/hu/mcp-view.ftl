# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Levelek átnézése…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Összes archiválása
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = { $file } megnyitása
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others = Még { $n }:
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Postafiók
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Új feladók
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails = és még { $n } levél
# { $name } is a person or a company.
mcp-view-blocked = Letiltva: { $name }
mcp-view-left-list = Leiratkozva: { $name }
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Válaszoljon a Nimbra ablakában.
# The user said no there.
mcp-view-nothing-changed = Semmi sem változott.
mcp-view-mailbox-empty = Nem maradt semmi ebben a postafiókban.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Minden kész
mcp-view-nothing-left = Itt nem maradt semmi.
# The line instead, when some were snoozed.
mcp-view-come-back = { $n } levél később visszajön.
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Archiválva: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } visszajön: { $when }
mcp-view-archived-all = { $n } levél archiválva
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Néhány levelet nem sikerült archiválni.
mcp-view-file-opened = { $file } megnyitva a számítógépén.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Válaszolj arra a levélre, amelyet a Nimbra listájában kiválasztottam
# The assistant's app can't take that message.
mcp-view-ask-yourself = Kérje a beszélgetésben, hogy válaszoljon erre a levélre.
mcp-view-opening = Megnyitás…
mcp-view-cut = A levél többi része a Nimbrában olvasható.

## The draft

mcp-view-writing = A piszkozat készül…
mcp-view-no-subject = Nincs tárgy
# For screen readers: the text field.
mcp-view-draft-text = A piszkozat szövege
# { $address } is the account it is sent from.
mcp-view-from = Feladó: { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = { $name } eltávolítása
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Megnyitás a Nimbrában
mcp-view-opened-in-nimbra = Megnyitva a Nimbra szerkesztőjében.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Szerkesztés itt
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = Az aláírás és az idézett üzenet ez alá kerül.
mcp-view-signed = Az aláírás ez alá kerül.
mcp-view-quoted = Az idézett üzenet ez alá kerül.
# What became of the draft.
mcp-view-made = A piszkozat elkészült, a Nimbrában megtalálja.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = A piszkozat elkészült, a Nimbrából küldheti el.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = A piszkozat elkészült, a számítógépén a Nimbrából küldheti el.
mcp-view-edits = A módosításai az üzenettel együtt mennek. Ha megnyitja, a Nimbrában is megmaradnak.
mcp-view-edited = Itt módosítva
mcp-view-confirm-there = Várakozás az Ön megerősítésére a Nimbrában…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Megerősítve: a Nimbra küldi az üzenetet.
mcp-view-sent = Elküldve.
mcp-view-not-sent = Nincs elküldve.
mcp-view-deleted = Piszkozat törölve.
mcp-view-gone = Ezt a piszkozatot már elküldték, törölték vagy megnyitották a Nimbrában.
mcp-view-scheduled = Ütemezve a Nimbrában: a módosításhoz ott vonja vissza.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Ez a piszkozat időközben máshol megváltozott.
mcp-view-see-theirs = Az új megtekintése
mcp-view-keep-mine = A sajátom megtartása

## When something doesn't work

mcp-view-failed = Nem sikerült. Próbálja újra egy pillanat múlva, vagy végezze el a Nimbrában.
mcp-view-error-level = Ez a fiók ezt nem engedélyezi. A Beállítások › MCP-asszisztensek részben módosíthatja.
mcp-view-error-busy = A Nimbra most elfoglalt. Próbálja újra egy pillanat múlva.
mcp-view-error-too-many = Túl sok kérés egyszerre. Próbálja újra egy perc múlva.
mcp-view-error-asking = A Nimbra most mást kérdez Öntől. Előbb arra válaszoljon.
mcp-view-error-open = A Nimbrában valami más van megnyitva. Előbb fejezze be vagy zárja be.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Ott már senki sem vár válaszra.
