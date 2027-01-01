# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = About Nimbra
menu-app-check-for-updates = Check for Updates…
menu-app-settings = Settings…
menu-app-hide-nimbra = Hide Nimbra
menu-app-hide-others = Hide Others
menu-app-show-all = Show All
menu-app-quit-nimbra = Quit Nimbra

menu-file = File
menu-file-new-message = New Message
menu-file-check-for-mail = Check for Mail
menu-file-print-conversation = Print Conversation…
menu-file-print-this-message = Print This Message…
menu-file-close-window = Close Window

menu-edit = Edit
menu-edit-cut = Cut
menu-edit-copy = Copy
menu-edit-paste = Paste
menu-edit-select-all = Select All
menu-edit-find-mail = Find Mail
menu-edit-command-palette = Command Palette…

menu-view = View
menu-view-show-or-hide-sidebar = Show or Hide Sidebar
menu-view-show-or-hide-list = Show or Hide List
menu-view-original-formatting-or-reader = Original Formatting or Reader
menu-view-default-text-size = Default Text Size
menu-view-bigger-text = Bigger Text
menu-view-smaller-text = Smaller Text
menu-view-actual-size = Actual Size
menu-view-zoom-in = Zoom In
menu-view-zoom-out = Zoom Out

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Appearance
menu-appearance-system = System
menu-appearance-light = Light
menu-appearance-dark = Dark
menu-appearance-switch-light-and-dark = Switch Light and Dark

menu-message = Message
menu-message-reply = Reply
menu-message-reply-all = Reply All
menu-message-forward = Forward
menu-message-forward-as-attachment = Forward as Attachment
menu-message-mark-done = Mark Done
menu-message-mark-read-or-unread = Mark Read or Unread
menu-message-star = Star
menu-message-snooze = Snooze…
menu-message-move-to = Move To…
menu-message-move-to-trash = Move to Trash
menu-message-report-spam = Report Spam
menu-message-undo = Undo

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Window
menu-window-minimize = Minimize
menu-window-close-window = Close Window

# The buttons at the right end of a window's top bar on Linux, where the desktop draws
# no title bar (GNOME): beside the close button, named like Close Window above.
menu-window-button-minimize = Minimize
menu-window-button-maximize = Maximize
menu-window-button-restore = Restore

menu-help = Help
menu-help-report-a-problem = Report a Problem…
menu-help-keyboard-shortcuts = Keyboard Shortcuts
menu-help-release-notes = Release Notes
menu-help-diagnostics = Diagnostics…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = New Message
menu-dock-inbox = Inbox
menu-dock-starred = Starred
menu-dock-snoozed = Snoozed
menu-dock-drafts = Drafts
menu-dock-sent = Sent

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Type a command, a mailbox or words to search
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Folder or label
        [one] Folder or label
       *[other] Folder or label for { $n } conversations
    }
palette-move-to = Move to…
# Command palette: turns images in reader mode off, or on again (a setting, kept).
palette-hide-images = Hide images in reader mode
palette-show-images = Show images in reader mode
palette-snooze = Snooze…
palette-all-inboxes = All inboxes
# Beside an account's row, dimmed.
palette-account = Account
# The last row while typing; $words is what was typed.
palette-search-mail = Search mail for “{ $words }”
palette-inbox = Inbox
palette-spam = Spam
palette-new-folder = New folder…
palette-new-label = New label…
# Group headings, shown in capitals.
palette-head-conversation = This conversation
palette-head-commands = Commands
palette-head-go-to = Go to
palette-head-mail = Mail
palette-head-recent = Recent
palette-head-move-to = Move to
palette-head-everywhere = Everywhere
# The badge before the field in Move to.
palette-move-to-badge = Move to
palette-nowhere = Nowhere to move this to yet.
palette-no-matches = No matches
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Move
palette-enter-open = Open
palette-enter-search = Search
palette-enter-run = Run
palette-hint-navigate = Navigate
palette-hint-commands = Commands
palette-hint-close = Close
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = Change shortcut
palette-hint-remove = Remove shortcut

menu-message-view-source = View Source
palette-view-source = View source
palette-copy-source = Copy source

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = Command palette
palette-results-a11y = Results
palette-count-a11y =
    { $n ->
        [one] { $n } match
       *[other] { $n } matches
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = Moving to { $folder } in { $account }…
palette-across-moved = Moved to { $folder } in { $account }. Undo brings back only the original.
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
        [one] Copied to { $folder } in { $account }. It changed meanwhile, so the original was not moved.
       *[other] Copied to { $folder } in { $account }. { $n } of them changed meanwhile, so their originals were not moved.
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = Moved to { $folder } in { $account }. The original is in Trash.
palette-across-failed = Not moved to { $account }, the original is unchanged: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = Some of its messages are already in { $account }.
palette-across-not-connected = { $account } is not connected.
palette-across-copy-badge = Copy to
palette-across-copy-placeholder =
    { $n ->
        [0] Folder in another account for a copy
        [one] Folder in another account for a copy
       *[other] Folder in another account for copies of { $n } conversations
    }
palette-across-enter-copy = Copy
palette-across-copying = Copying to { $folder } in { $account }…
palette-across-copy-done = Copied to { $folder } in { $account }. The original stays where it is.
palette-across-copy-failed = Not copied to { $account }: { $why }
palette-across-into-placeholder = Folder in { $account }
palette-across-menu-account = To { $account }…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = This conversation has a draft that was not sent. Send or discard it first, or copy the conversation.
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = This conversation has no message to move or copy.
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
        [one] One is in { $account }, the rest stay as they were: { $why }
       *[other] { $n } are in { $account }, the rest stay as they were: { $why }
    }
