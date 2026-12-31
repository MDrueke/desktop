# A row's right-click menu in the message list.

actions-menu-mark-read = Mark as read
actions-menu-mark-unread = Mark as unread
actions-menu-star = Star
actions-menu-unstar = Remove star
actions-menu-mark-done = Mark done
actions-menu-move-to-inbox = Move to inbox
actions-menu-move-to-trash = Move to trash
actions-menu-delete-forever = Delete permanently
actions-menu-report-spam = Report spam
actions-menu-open-in-gmail = Open in Gmail
# Find related mail (right-click a row): { $address } is the other person's address.
actions-menu-find-from = Mail from { $address }
actions-menu-find-with = All mail with { $address }
actions-menu-find-subject = Mail with this subject

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Loading { $service } for the first time…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Loading your mail for the first time…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } conversation
       *[other] { $n } conversations
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Restart
actions-menu-update = Update
actions-menu-updating = Updating to Nimbra { $version }…
actions-menu-checking = Checking Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Dismiss
# Said to a screen reader after a notice that has a button: the same button is a row of the command palette. $action is the button (Sign in again), $key the palette's key (⌘K).
actions-notice-in-palette-a11y = { $action } is also in the command palette, { $key }.
actions-menu-undo = Undo
actions-menu-undo-key = { -mod }Z
# In the pill of a message being sent: send it without waiting out the Undo send delay.
actions-menu-send-now = Send now
# In the Undo pill once a message went.
actions-menu-sent = Sent

# The composer's From menu.
actions-menu-edit-addresses = Edit addresses…

# The label picker.
actions-menu-search = Search
actions-menu-no-matches = No matches
actions-menu-labels-need-account = Labels need a connected account.
actions-menu-one-account = Pick conversations from one account.
actions-menu-no-labels = You have no labels yet.
actions-menu-no-tags = You have no tags yet.
actions-menu-create-new = Create new…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Inbox
actions-menu-spam = Spam
actions-menu-nowhere = Nowhere to move this to yet.

actions-menu-copy = Copy
actions-menu-open-link = Open link
actions-menu-copy-link = Copy link
# Right-click on a picture in an email.
actions-menu-save-image = Save image as…
actions-menu-copy-image = Copy image
actions-menu-open-image = Open image
# A message's ⋯ and a row's right-click menu: its nimbra:// link, which opens it in Nimbra.
actions-menu-copy-nimbra-link = Copy Nimbra link
# Said once the link to an email (`nimbra://message/…`) is copied.
actions-link-copied = Link copied
# Said once the sender’s address is copied (⌘⇧C, Settings › Shortcuts).
actions-address-copied = Address copied

# The composer's signature menu.
actions-menu-no-signature = No signature
actions-menu-edit-signatures = Edit signatures…
actions-menu-reset-signature = Reset to saved signature
# A signature saved without a name.
actions-menu-untitled-signature = Untitled

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Edit…
actions-menu-new-folder-inside = New folder inside…
actions-menu-delete-folder = Delete folder…
actions-menu-new-label-inside = New label inside…
actions-menu-delete-label = Delete label…
actions-menu-delete-tag = Delete tag…
actions-menu-move-up = Move up
actions-menu-move-down = Move down
# New mail with the label, or in the folder, never notifies (Settings › Notifications › Except).
actions-menu-mute-notifications = Mute notifications
actions-menu-unmute-notifications = Unmute notifications

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Show in sidebar
# The right-click menu of the sidebar's "4 hidden" row. { $name } is a mailbox ("Spam").
actions-menu-show-mailbox = Show { $name }
actions-menu-show-all-hidden = Show all
actions-menu-sidebar-settings = Sidebar settings…
actions-menu-hide-from-sidebar = Hide from sidebar
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the inbox categories), "labels", "folders" (an IMAP account's labels) or another.
actions-menu-reset-order =
    { $section ->
        [split] Reset inbox categories order
        [labels] Reset Labels order
        [folders] Reset Folders order
       *[other] Reset Mailbox order
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Empty spam…
       *[trash] Empty trash…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Reader view
actions-menu-original = Original view
actions-menu-forward-attachment = Forward as attachment
actions-menu-print-conversation = Print conversation
actions-menu-print = Print
actions-menu-save-all-attachments = Save all attachments
# Colours the initials of the message's sender, on all their mail.
actions-menu-avatar-color = Avatar color
# Opens the inbox categories (People, Notifications, Newsletters, or Important and Other) for the message's sender, on an account whose inbox Nimbra sorts on the device.
actions-menu-always-show-in = Always show in…
# The first of those choices: the category their mail says, as Nimbra sorts it.
actions-menu-category-automatic = Automatic
# Said once a sender's mail was put in one of them, with Undo beside it: $name is the sender, $category an inbox category (People, Notifications, Newsletters, Important, Other).
actions-menu-category-put = { $name } will always show in { $category }
# The same, once they went back to the first choice, Automatic.
actions-menu-category-put-automatic = { $name } is sorted automatically again
actions-menu-filter-like-this = Filter messages like this
actions-menu-block-name = Block { $name }
actions-menu-unblock-name = Unblock { $name }
actions-menu-delete-message = Delete this message
actions-menu-restore-message = Restore this message
actions-menu-mark-unread-from-here = Mark unread from here
actions-menu-translate = Translate
actions-menu-remind-if-no-reply = Remind me if no reply

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Emptying { $name }…
actions-empty-already = { $name } was already empty.
actions-emptied =
    { $n ->
        [one] Deleted { $n } message from { $name } permanently.
       *[other] Deleted { $n } messages from { $name } permanently.
    }
# Shown with the error that stopped it.
actions-empty-failed = { $name } was not emptied
# { $email } is another account's address.
actions-empty-other-account = To empty { $name } in { $email }, open that account and empty it there once.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Spam
actions-bin-trash = Trash

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] Deleted { $n } conversation permanently.
       *[other] Deleted { $n } conversations permanently.
    }
# { $email } is another account's address.
actions-delete-other-account = To delete permanently from { $email }, open that account and delete there once.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = { $n } discarded
actions-removed-many-trash = { $n } moved to trash
actions-removed-many-inbox = { $n } moved to inbox
actions-removed-many-spam = { $n } reported as spam
actions-removed-many-restored = { $n } restored
actions-removed-many-done = { $n } marked done

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Draft discarded
actions-removed-trash = Moved to trash
actions-removed-inbox = Moved to inbox
actions-removed-spam = Reported as spam
actions-removed-restored = Restored
actions-removed-done = Marked done

# The times offered when snoozing.
actions-snooze-later-today = Later today
actions-snooze-in-three-hours = In three hours
actions-snooze-tomorrow-morning = Tomorrow morning
actions-snooze-this-weekend = This weekend
actions-snooze-next-week = Next week
actions-snooze-no-reply-three-days = Remind me if no reply in 3 days
actions-snooze-no-reply-week = Remind me if no reply in a week

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = I’ll bring it back { $when } if nobody replies
actions-snoozed-until = Snoozed until { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] “{ $subject }” could not be changed and is back in the list: { $error }
       *[no] “{ $subject }” could not be changed: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = No reply yet
actions-woke-back = Back from snooze
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = This account is not connected right now.
actions-not-in-mailbox = This conversation is no longer in the open mailbox.

# Marking done what may be done already.
actions-marked-done = Marked done.
actions-done-already =
    { $n ->
        [one] This conversation is done already.
       *[other] These conversations are done already.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = None
actions-swipe-done = Done
actions-swipe-snooze = Snooze
actions-swipe-trash = Trash
actions-swipe-read = Read
actions-swipe-star = Star

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Inbox
actions-swipe-button-inbox-tip = Move to inbox
actions-swipe-button-done = Done
actions-swipe-button-done-tip = Mark done
actions-swipe-button-snooze = Snooze
actions-swipe-button-snooze-tip = Snooze
actions-swipe-button-delete = Delete
actions-swipe-button-delete-tip = Delete forever
actions-swipe-button-trash = Trash
actions-swipe-button-trash-tip = Move to trash
actions-swipe-button-read = Read
actions-swipe-button-read-tip = Mark as read
actions-swipe-button-unread = Unread
actions-swipe-button-unread-tip = Mark as unread
actions-swipe-button-star = Star
actions-swipe-button-star-tip = Star
actions-swipe-button-unstar = Unstar
actions-swipe-button-unstar-tip = Remove star
actions-message-deleted = Message moved to Trash

actions-menu-view-source = View source
# A message's ⋯ menu, in the dark theme: a switch between its email light and dark.
actions-menu-appearance = Appearance

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Conversation actions
actions-menu-mailbox-a11y = Mailbox actions
actions-menu-account-a11y = Account actions
actions-menu-label-a11y = Label actions
actions-menu-image-a11y = Image actions
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Previous month
actions-snooze-next-month-a11y = Next month
