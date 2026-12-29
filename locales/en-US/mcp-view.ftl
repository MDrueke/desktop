# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Looking through your mail…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Archive all
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Open { $file }
# How many more emails, before the names of who they are from: "3 others: Ana, Bob, Cleo".
mcp-view-others =
    { $n ->
        [one] { $n } other:
       *[other] { $n } others:
    }
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Mailbox
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = New senders
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
        [one] and { $n } more email
       *[other] and { $n } more emails
    }
# { $name } is a person or a company.
mcp-view-blocked = Blocked: { $name }
mcp-view-left-list = Unsubscribed from { $name }
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Answer in Nimbra’s window.
# The user said no there.
mcp-view-nothing-changed = Nothing was changed.
mcp-view-mailbox-empty = Nothing left in this mailbox.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = All done
mcp-view-nothing-left = Nothing is left here.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
        [one] { $n } email comes back later.
       *[other] { $n } emails come back later.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Archived: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } comes back { $when }
mcp-view-archived-all =
    { $n ->
        [one] { $n } email archived
       *[other] { $n } emails archived
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Some emails could not be archived.
mcp-view-file-opened = { $file } is open on your computer.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Reply to the email I picked in the Nimbra list
# The assistant's app can't take that message.
mcp-view-ask-yourself = Ask in the conversation to reply to this email.
mcp-view-opening = Opening…
mcp-view-cut = The end of this email is in Nimbra.

## The draft

mcp-view-writing = Writing the draft…
mcp-view-no-subject = No subject
# For screen readers: the text field.
mcp-view-draft-text = Text of the draft
# { $address } is the account it is sent from.
mcp-view-from = From { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Remove { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Open in Nimbra
mcp-view-opened-in-nimbra = Open in Nimbra’s composer.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Edit here
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = The signature and the quoted message go below.
mcp-view-signed = The signature goes below.
mcp-view-quoted = The quoted message goes below.
# What became of the draft.
mcp-view-made = Draft created, available in Nimbra.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Draft created, to send from Nimbra.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Draft created, to send from Nimbra on your computer.
mcp-view-edits = Your changes go with the message. Opening it keeps them in Nimbra.
mcp-view-edited = Changed here
mcp-view-confirm-there = Waiting for your confirmation in Nimbra…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Confirmed: Nimbra is sending it.
mcp-view-sent = Sent.
mcp-view-not-sent = Not sent.
mcp-view-deleted = Draft deleted.
mcp-view-gone = This draft has been sent, deleted or taken up in Nimbra.
mcp-view-scheduled = Scheduled in Nimbra: cancel it there to change it.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = This draft has changed elsewhere in the meantime.
mcp-view-see-theirs = See the new one
mcp-view-keep-mine = Keep mine

## When something doesn't work

mcp-view-failed = It didn’t work. Try again in a moment, or do it in Nimbra.
mcp-view-error-level = This account doesn’t allow this. You can change it in Settings › Assistants MCP.
mcp-view-error-busy = Nimbra is busy. Try again in a moment.
mcp-view-error-too-many = Too many requests at once. Try again in a minute.
mcp-view-error-asking = Nimbra is asking you something else. Answer that first.
mcp-view-error-open = Nimbra has something else open. Finish or close it first.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Nobody is waiting for an answer there any more.
