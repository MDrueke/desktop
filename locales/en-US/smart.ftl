# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = SMART MAILBOXES
smart-new = New smart mailbox
smart-edit = Edit smart mailbox…
smart-delete = Delete smart mailbox

smart-title-new = New smart mailbox
smart-title-edit = Edit smart mailbox
smart-name = Name
smart-name-hint = Smart mailbox name
# Before and after the choice between any and all.
smart-match-before = Contains messages that match
smart-match-after = of the following conditions:
smart-match = How many of the conditions have to match
smart-any = any
smart-all = all
smart-field = What the condition looks at
smart-how = How it matches
smart-value = Value
smart-value-hint = Value
smart-choose = Choose…
# After a number of days.
smart-days = days
smart-condition-a11y = Condition { $n }
smart-remove = Remove condition { $n }
smart-add = Add a condition
smart-include-trash = Include messages from Trash
smart-include-sent = Include messages from Sent
smart-save = Save
# Over Save, which waits, when a smart mailbox has more in its conditions than can be searched for.
smart-too-long = That’s too much to search for at once. Remove a condition or shorten one.

## Settings › Smart mailboxes

settings-tab-smart = Smart mailboxes
settings-smart-what = Lists the mail that fits its conditions, wherever that mail is. Nothing is moved.
settings-smart-none = No smart mailboxes
settings-smart-how = To make one, choose New smart mailbox, or press + in the sidebar.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Any of: { $conditions }
settings-smart-all = All of: { $conditions }
settings-smart-delete-detail = The mail it lists stays where it is.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Import from Apple Mail
smart-import-what = Brings over the smart mailboxes you have in Mail on this Mac.
smart-import-choose = Import…
# The button of the window a file is chosen in.
smart-import-prompt = Import
smart-imported = { $n ->
    [one] Imported a smart mailbox from Apple Mail.
   *[other] Imported { $n } smart mailboxes from Apple Mail.
}
smart-import-none = Apple Mail has no smart mailbox that isn’t here already.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Left out, for a condition Nimbra doesn’t have: { $names }.
smart-import-unreadable = That file doesn’t hold Apple Mail’s smart mailboxes. Choose SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Choose SyncedSmartMailboxes.plist in ~/Library/Mail/V10/MailData. The Library folder is hidden: press ⇧⌘G and type the path.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = This is the copy iCloud keeps, which can be a little behind. Choose Mail’s own file to use that instead.
smart-import-file = Choose file…

## What a condition looks at

smart-field-message = Entire message
smart-field-from = From
smart-field-recipient = Any recipient
smart-field-subject = Subject
smart-field-received = Date received
smart-field-account = Account
smart-field-flagged = Message is starred
smart-field-unflagged = Message is not starred
smart-field-read = Message is read
smart-field-unread = Message is unread
smart-field-in-mailbox = Message is in mailbox
smart-field-not-in-mailbox = Message is not in mailbox
smart-field-attachments = Contains attachments
smart-field-attachment-name = Any attachment name

## How it matches

smart-how-contains = contains
smart-how-contains-not = does not contain
smart-how-begins = begins with
smart-how-ends = ends with
smart-how-is = is equal to
smart-how-is-not = is not
smart-how-today = is today
smart-how-within = is in the last
smart-how-not-within = is not in the last
