# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Går igenom din e-post…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Arkivera alla
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Öppna { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others = { $n } till:
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Brevlåda
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Nya avsändare
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails = och { $n } mejl till
# { $name } is a person or a company.
mcp-view-blocked = Blockerade { $name }
mcp-view-left-list = Prenumerationen hos { $name } är avslutad
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Svara i Nimbras fönster.
# The user said no there.
mcp-view-nothing-changed = Inget ändrades.
mcp-view-mailbox-empty = Inget kvar i den här brevlådan.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Allt klart
mcp-view-nothing-left = Det finns inget kvar här.
# The line instead, when some were snoozed.
mcp-view-come-back = { $n } mejl kommer tillbaka senare.
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Arkiverat: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } kommer tillbaka { $when }
mcp-view-archived-all =
    { $n ->
        [one] { $n } mejl arkiverat
       *[other] { $n } mejl arkiverade
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Några mejl kunde inte arkiveras.
mcp-view-file-opened = { $file } är öppen på din dator.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Svara på mejlet jag valde i Nimbras lista
# The assistant's app can't take that message.
mcp-view-ask-yourself = Be om ett svar på det här mejlet i konversationen.
mcp-view-opening = Öppnar…
mcp-view-cut = Resten av det här mejlet finns i Nimbra.

## The draft

mcp-view-writing = Skriver utkastet…
mcp-view-no-subject = Inget ämne
# For screen readers: the text field.
mcp-view-draft-text = Utkastets text
# { $address } is the account it is sent from.
mcp-view-from = Från { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Ta bort { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Öppna i Nimbra
mcp-view-opened-in-nimbra = Öppet i Nimbras redigerare.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Redigera här
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = Signaturen och det citerade meddelandet hamnar nedanför.
mcp-view-signed = Signaturen hamnar nedanför.
mcp-view-quoted = Det citerade meddelandet hamnar nedanför.
# What became of the draft.
mcp-view-made = Utkastet är skapat och finns i Nimbra.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Utkastet är skapat. Skicka det från Nimbra.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Utkastet är skapat. Skicka det från Nimbra på din dator.
mcp-view-edits = Dina ändringar följer med meddelandet. Om du öppnar det finns de kvar i Nimbra.
mcp-view-edited = Ändrat här
mcp-view-confirm-there = Väntar på din bekräftelse i Nimbra…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Bekräftat: Nimbra skickar det.
mcp-view-sent = Skickat.
mcp-view-not-sent = Inte skickat.
mcp-view-deleted = Utkastet har raderats.
mcp-view-gone = Det här utkastet har skickats, raderats eller öppnats i Nimbra.
mcp-view-scheduled = Schemalagt i Nimbra: avbryt det där för att ändra det.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Det här utkastet har under tiden ändrats någon annanstans.
mcp-view-see-theirs = Visa det nya
mcp-view-keep-mine = Behåll mitt

## When something doesn't work

mcp-view-failed = Det fungerade inte. Försök igen om en stund eller gör det i Nimbra.
mcp-view-error-level = Det här kontot tillåter inte det. Du kan ändra det i Inställningar › MCP-assistenter.
mcp-view-error-busy = Nimbra är upptaget. Försök igen om en stund.
mcp-view-error-too-many = För många förfrågningar på en gång. Försök igen om en minut.
mcp-view-error-asking = Nimbra frågar dig om något annat. Svara på det först.
mcp-view-error-open = Något annat är öppet i Nimbra. Avsluta eller stäng det först.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Ingen väntar på svar där längre.
