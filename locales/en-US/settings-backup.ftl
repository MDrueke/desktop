# Settings › General › Backup

settings-backup = Backup
settings-backup-title = Back up settings
# Shown under the buttons until one is used.
settings-backup-detail = Preferences, accounts, signatures, addresses, notes, label colours, shortcuts and swipe actions, in one file. Passwords, sign-ins and mail stay out. The file is not encrypted.
settings-backup-export = Export…
settings-backup-import = Import…
# The button of the system's Open dialog.
settings-backup-import-prompt = Import
# { $error } is the system's reason, in English.
settings-backup-not-made = The backup could not be made: { $error }
# { $name } is the file's name.
settings-backup-saved = Saved as “{ $name }”. Keep it somewhere safe.
settings-backup-not-saved = “{ $name }” could not be saved: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = It could not be opened: { $error }
settings-backup-not-read = It could not be read: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Imported from “{ $name }”.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Sign in to { $accounts } from the sidebar.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] Imported from “{ $name }”. Add { $accounts }, then import again to bring back its signatures.
       *[other] Imported from “{ $name }”. Add { $accounts }, then import again to bring back their signatures.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by the
# separator below.
settings-backup-list = { $rest } and { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Replace your settings?
settings-backup-replace = Replace
# { $name } is the file's name.
settings-backup-replace-detail = Your preferences, shortcuts and swipe actions become the ones in “{ $name }”.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Your preferences, shortcuts and swipe actions become the ones in “{ $name }”, and so do the signatures, addresses and label colours of { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } is not on this { -device }: add it, then import again to bring back its signatures.
       *[other] { $accounts } are not on this { -device }: add them, then import again to bring back their signatures.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = It also adds { $accounts }, signed out: sign in once it is done.
# Follows the sentences above, when the file has Spaces (two or more): they replace this
# device's. { $n } is how many.
settings-backup-replace-spaces = Its { $n } Spaces replace yours.
