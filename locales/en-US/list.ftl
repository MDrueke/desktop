# The message list: its header, rows, selection and empty states.

## Conversations picked: the toolbar that takes the list header's place

# Every conversation of the list is picked; { $n } is how many.
list-all-selected = All { $n } selected
# Some conversations are picked; { $n } is how many.
list-selected = { $n } selected
list-select-all = Select all
list-clear-selection = Clear selection
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Selected the first { $count } conversation.
       *[other] Selected the first { $count } conversations.
    }
# The heading beside the list when several conversations are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } conversation, selected
       *[other] { $n } conversations, selected
    }

## Actions on picked conversations, and on a row's hover buttons

list-mark-done = Mark done
list-move-to-inbox = Move to inbox
list-read-or-unread = Read or unread
list-star = Star
list-label = Label
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Received
list-move-to = Move to
list-snooze = Snooze
list-spam = Spam
list-trash = Trash
list-select = Select
list-deselect = Deselect
list-saving-to-drafts = Saving to Drafts
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Saved locally, waiting to sync
list-scheduled-to-send = Scheduled to send
list-remind-if-no-reply = Remind me if no reply in 3 days

## Pull to refresh

list-pull-to-refresh = Pull to refresh
list-release-to-refresh = Release to refresh
list-checking-for-mail = Checking for mail…
# Shown when a refresh has finished.
list-pull-done = Done

## The list's header

# Filter: every conversation.
list-filter-all = All
# Filter: unread conversations only.
list-filter-unread = Unread
list-filter-needs-reply = Needs reply
list-compose = Compose
list-new-message = New message

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Nothing unread in { $mailbox }
list-empty-unread-line = What you have read is still here.
list-empty-search-title = No results
# { $query } is what was searched for.
list-empty-search-line = Nothing matches “{ $query }”.
# Above the search's results: what was searched for. { $query } is what was typed.
list-search-for = Results for “{ $query }”
# Beside it: makes a filter for new mail like what was found (Settings › Filters).
list-create-filter = Create filter
# The search heading's count: how many results there are in all. { $count } is already written with
# thousands separators.
list-search-count =
    { $n ->
        [one] { $count } result
       *[other] { $count } results
    }
# When an account could only estimate it.
list-search-about =
    { $n ->
        [one] About { $count } result
       *[other] About { $count } results
    }
list-empty-unlisted-title = Not all here yet
list-empty-unlisted-line = The rest could not be checked. Reload to try again.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Nothing in { $mailbox }
list-empty-snoozed-line = Press H on a conversation to put it away until later.
# Under the first new senders, over the inbox: opens all of them in Gatekeeper. { $n } is how
# many people wait, 5 or more.
new-senders-show-all = Show all ({ $n })
list-empty-screener-title = Nobody is waiting
list-empty-screener-line = Mail from people you don't know waits here for your answer.
list-empty-scheduled-line = Messages you Send later wait here until they go.
list-empty-reminders-line = Press H and pick “Remind me if no reply” to be told when nobody answers.
list-empty-line = Conversations will show up here.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Nothing unread.
        [one] One unread conversation.
       *[other] { $count } unread conversations.
    }
# In Drafts, instead of how many are unread.
list-idle-drafts-line = Messages you started wait here until you send them.
# Beside the J and K keys: they move through the list.
list-idle-move = Move
# Beside the Return key: it opens the conversation.
list-idle-open = Open

## Inbox Zero

list-inbox-zero = Inbox zero.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Press
list-undo-after = to undo
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Scheduled
list-mailbox-trash = Trash
list-mailbox-spam = Spam
list-mailbox-inbox = Inbox
list-mailbox-drafts = Drafts
list-mailbox-sent = Sent
list-mailbox-done = Done

## The list's sections

list-section-senders = NEW SENDERS
list-section-starred = STARRED
list-section-rest = EVERYTHING ELSE

## Dragging conversations

list-drag-other-account = Those conversations belong to another account, and this one can’t take them.
list-drag-already-in-inbox = Already in the inbox.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Me

## Screen readers

# What the All and Unread filters are called together.
list-filters-a11y = Filter
# A conversation's row. { $sender } is who it is from (or, in Sent and Drafts, to), { $subject } its
# subject, { $time } when it came.
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Unread
list-row-starred-a11y = Starred
# On a conversation whose latest message was written but never sent.
list-row-draft = Draft
# More people than the row names: { $sender } is those it names, { $n } how many more.
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } and { $n } more
       *[other] { $sender } and { $n } more
    }
# { $when } is when a snoozed conversation comes back, like "Nov 26" or "4:45 PM".
list-row-snoozed-a11y = Snoozed until { $when }
# A reminder: it comes back at { $when } only if nobody has replied.
list-row-reminder-a11y = Comes back { $when } if nobody replies
# How many messages the conversation has.
list-row-messages-a11y =
    { $n ->
        [one] { $n } message
       *[other] { $n } messages
    }
# A row that stands for a grouped sender's conversations.
list-row-group-a11y = Group
# How many conversations it holds, while there may be older ones: "12 or more".
list-group-count-more-a11y = { $n } or more
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Back to inbox
# The question before all of a group's conversations are marked done.
list-group-done-title =
    { $n ->
        [one] Mark { $n } conversation as done?
       *[other] Mark { $n } conversations as done?
    }
# The question before all of a group's conversations go to Trash.
list-group-trash-title =
    { $n ->
        [one] Move { $n } conversation to Trash?
       *[other] Move { $n } conversations to Trash?
    }
# Under those questions: how many of the conversations are starred.
list-group-ask-starred =
    { $n ->
        [one] { $n } of them is starred.
       *[other] { $n } of them are starred.
    }
# Under those questions, when the sender may have older mail that is not loaded yet.
list-group-ask-older = Older conversations with this sender stay.
# It has a calendar invitation.
list-row-invite-a11y = Invitation
# It has files attached.
list-row-attachments-a11y = Attachments
# $note is the text of the user's own note on the conversation.
list-row-note-a11y = Note: { $note }
# While the mailbox loads, before any conversation is shown.
list-loading-a11y = Loading mail
# While the next page of the list loads.
list-loading-more-a11y = Loading more conversations

# The same email came to other accounts too: the tooltip of the row's "+1", and what a screen
# reader says for it. { $accounts } is their addresses, separated by commas.
list-duplicate-also-in = Also in { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = All files
files-kind-image = Images
files-kind-pdf = PDFs
files-kind-document = Documents
files-kind-sheet = Spreadsheets
files-kind-slides = Presentations
files-kind-video = Videos
files-kind-audio = Audio
files-kind-archive = Zip files
files-kind-invite = Calendar invites
files-kind-code = Code
files-kind-other = Other files
files-anyone = Anyone
files-you = You
files-find = Find a file
files-kinds-a11y = File type
files-senders-a11y = Sent by
files-since = Showing files since { $date }
files-everything = Showing all files
files-kept = Showing files from each account’s kept mail
files-keep-more = Keep older mail
files-downloading = Older mail is still downloading.
files-empty = No files yet
files-empty-line = Files you’ve sent and received.
files-empty-match = No files match
files-show-all = Show all files
files-picked = { $n ->
    [one] 1 file picked
   *[other] { $n } files picked
}
files-save-all = Save all
files-clear = Clear
files-saved = { $n ->
    [one] Saved 1 file to { $folder }.
   *[other] Saved { $n } files to { $folder }.
}
