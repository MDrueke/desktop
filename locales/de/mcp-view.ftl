# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Deine E-Mails werden durchsucht…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Alle archivieren
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = { $file } öffnen
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others = { $n } weitere:
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Postfach
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Neue Absender
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
        [one] und { $n } weitere E-Mail
       *[other] und { $n } weitere E-Mails
    }
# { $name } is a person or a company.
mcp-view-blocked = Blockiert: { $name }
mcp-view-left-list = { $name } abbestellt
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Antworte im Fenster von Nimbra.
# The user said no there.
mcp-view-nothing-changed = Es wurde nichts geändert.
mcp-view-mailbox-empty = In diesem Postfach ist nichts mehr übrig.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Alles erledigt
mcp-view-nothing-left = Hier ist nichts mehr übrig.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
        [one] { $n } E-Mail kommt später zurück.
       *[other] { $n } E-Mails kommen später zurück.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Archiviert: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } kommt { $when } zurück
mcp-view-archived-all =
    { $n ->
        [one] { $n } E-Mail archiviert
       *[other] { $n } E-Mails archiviert
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Einige E-Mails konnten nicht archiviert werden.
mcp-view-file-opened = { $file } ist auf deinem Computer geöffnet.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Antworte auf die E-Mail, die ich in der Nimbra-Liste ausgewählt habe
# The assistant's app can't take that message.
mcp-view-ask-yourself = Bitte in der Unterhaltung darum, diese E-Mail zu beantworten.
mcp-view-opening = Wird geöffnet…
mcp-view-cut = Das Ende dieser E-Mail findest du in Nimbra.

## The draft

mcp-view-writing = Der Entwurf wird geschrieben…
mcp-view-no-subject = Kein Betreff
# For screen readers: the text field.
mcp-view-draft-text = Text des Entwurfs
# { $address } is the account it is sent from.
mcp-view-from = Von { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = { $name } entfernen
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = In Nimbra öffnen
mcp-view-opened-in-nimbra = Im Editor von Nimbra geöffnet.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Hier bearbeiten
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = Die Signatur und die zitierte Nachricht folgen darunter.
mcp-view-signed = Die Signatur folgt darunter.
mcp-view-quoted = Die zitierte Nachricht folgt darunter.
# What became of the draft.
mcp-view-made = Entwurf erstellt, in Nimbra verfügbar.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Entwurf erstellt, zum Senden in Nimbra.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Entwurf erstellt, zum Senden in Nimbra auf deinem Computer.
mcp-view-edits = Deine Änderungen werden mitgesendet. Beim Öffnen bleiben sie in Nimbra erhalten.
mcp-view-edited = Hier geändert
mcp-view-confirm-there = Warten auf deine Bestätigung in Nimbra…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Bestätigt: Nimbra sendet die Nachricht.
mcp-view-sent = Gesendet.
mcp-view-not-sent = Nicht gesendet.
mcp-view-deleted = Entwurf gelöscht.
mcp-view-gone = Dieser Entwurf wurde gesendet, gelöscht oder in Nimbra weiterbearbeitet.
mcp-view-scheduled = In Nimbra geplant: Hebe die Planung dort auf, um ihn zu ändern.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Dieser Entwurf wurde inzwischen an anderer Stelle geändert.
mcp-view-see-theirs = Neue Version ansehen
mcp-view-keep-mine = Meine behalten

## When something doesn't work

mcp-view-failed = Das hat nicht geklappt. Versuch es gleich noch einmal oder erledige es in Nimbra.
mcp-view-error-level = Dieses Konto erlaubt das nicht. Du kannst es in Einstellungen › MCP-Assistenten ändern.
mcp-view-error-busy = Nimbra ist gerade ausgelastet. Versuch es gleich noch einmal.
mcp-view-error-too-many = Zu viele Anfragen auf einmal. Versuch es in einer Minute erneut.
mcp-view-error-asking = Nimbra fragt dich gerade etwas anderes. Beantworte das zuerst.
mcp-view-error-open = In Nimbra ist noch etwas anderes offen. Beende oder schließe es zuerst.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Dort wartet niemand mehr auf eine Antwort.
