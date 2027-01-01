## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } conversation
       *[other] { $n } conversations
    }
# Everything was as the action would set it.
quick-nothing = { $name }: nothing to change.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } left as it was: { $why }.
       *[other] { $n } left as they were: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
        [one] { $accounts } has no folder “{ $folder }”
       *[other] { $accounts } have no folder “{ $folder }”
    }
quick-no-tag =
    { $count ->
        [one] { $accounts } has no label “{ $tag }”
       *[other] { $accounts } have no label “{ $tag }”
    }
quick-not-connected =
    { $count ->
        [one] { $accounts } is not connected
       *[other] { $accounts } are not connected
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] the folders of { $accounts } are not known yet, open it once
       *[other] the folders of { $accounts } are not known yet, open each once
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = in Drafts, Spam or Trash
# Reminders are kept with the mail on this computer.
quick-no-reminders = the mail kept on this { -device } can’t be opened, so nothing would bring them back
# Several account names.
quick-two = { $one } and { $two }
quick-more = { $one }, { $two } and { $n } more

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = New
quick-edit = Edit
quick-delete = Delete
quick-delete-question = Delete “{ $name }”?
# The page's title.
quick-title-new = New quick action
quick-title-edit = Edit quick action
quick-name = Name
# An example of a name.
quick-name-placeholder = Newsletters
quick-key = Key
quick-key-detail = Works on the open or selected conversations.
quick-key-clear = Remove the key
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } is used by { $names }. Saving takes it.
# The heading over the steps below.
quick-steps = Steps
quick-step-read = Read or unread
quick-step-star = Star
quick-step-add-tags = Add labels
quick-step-remove-tags = Remove labels
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Remind me
quick-no-reminder = No reminder
quick-remind-detail = It leaves the inbox and comes back then.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Snooze: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Then
# A step's options; the first leaves the conversation as it is.
quick-as-is = Leave as is
quick-mark-read = Mark read
quick-mark-unread = Mark unread
quick-star-on = Star
quick-star-off = Remove star
quick-choose-tag = Choose a label…
quick-no-tags = No labels yet
quick-all-tags = No other labels
# The ✕ on a tag in the list.
quick-tag-off = Take “{ $tag }” off the list
quick-then-stay = Leave it there
quick-then-archive = Archive
quick-then-move = Move
quick-folder = Folder
quick-folder-detail = Found by its name in each conversation’s own account.
quick-choose-folder = Choose a folder…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = No account has this now: { $names }
quick-save = Save
quick-needs = It needs a name and at least one step.
# Its steps in a line, under its name.
quick-sum-add = Add { $tags }
quick-sum-remove = Remove { $tags }
quick-sum-move = Move to { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = More in Settings › Shortcuts
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Edit quick actions…

# A step: another copy into a folder (on Gmail another label), or none.
quick-step-copy = Also copy to
quick-copy-detail = A second copy, wherever the conversation itself goes.
quick-no-copy = No copy
quick-sum-copy = Copy to { $folder }
# A reason a conversation is left alone, as those above.
quick-one-folder = on { $accounts } an email can only be in one folder, so a copy would move it
# A step: the attachments saved to a folder of the computer or its network.
quick-step-save = Save attachments to
quick-save-detail = First of all, and Undo leaves the files there.
quick-save-off = Don’t save
quick-save-gone = Not on this computer now: { $folder }
quick-sum-save = Save attachments to { $folder }
# While the files are saved, and after.
quick-saving = { $name }: saving attachments…
quick-saved = Files saved to { $folder }: { $n }. Undo leaves them there.
quick-saved-before = The attachments are in { $folder } already.
quick-no-files = No attachments to save.
# After what was saved.
quick-saved-only = The list changed meanwhile, so the other steps were not done.
# Reasons a conversation is left alone, as those above.
quick-no-save-folder = the folder “{ $folder }” can’t be reached
quick-not-saved = “{ $file }” could not be saved ({ $error })
quick-not-read = the attachments could not be read ({ $error })
quick-locked = encrypted, and can’t be opened here
