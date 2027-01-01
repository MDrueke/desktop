# Settings › General › Backup

settings-backup = Backup
settings-backup-title = Back up settings
# Shown under the buttons until one is used.
settings-backup-detail = Preferences, accounts, signatures, templates, filters, addresses, notes, label colors, color rules, smart mailboxes, shortcuts, quick actions and swipe actions, in one file. Color rules and smart mailboxes hold the addresses and words you gave them. Passwords, sign-ins and mail stay out. The file is not encrypted.
settings-backup-export = Export…

# The settings as a file someone edits by hand.
settings-file-title = Settings file
settings-file-detail = Your preferences and shortcuts as JSON, to edit or keep with your other configuration files. What you change in it takes effect when you come back to Nimbra. Accounts stay out.
settings-file-open = Open file
settings-file-not-an-object = it holds no settings
settings-file-not-read = The settings file could not be read, and nothing was changed: { $error }
settings-file-not-made = The settings file could not be made: { $error }
settings-file-not-saved = The settings file could not be saved, so what you changed in Settings is not in it: { $error }
settings-backup-import = Import…
# The button of the system's Open dialog.
settings-backup-import-prompt = Import
# { $error } is the system's reason, in English.
settings-backup-not-made = The backup could not be made: { $error }
# { $name } is the file's name.
settings-backup-saved = Saved as “{ $name }”. Keep it somewhere safe.
# Follows that sentence. { $accounts } lists the accounts whose filters could not be read.
settings-backup-saved-without-filters = The filters of { $accounts } could not be read, so they are not in it.
settings-backup-not-saved = “{ $name }” could not be saved: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = It could not be opened: { $error }
settings-backup-not-read = It could not be read: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Imported from “{ $name }”.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Sign in to { $accounts } from the sidebar.
# Follows the sentences after importing: { $n } is how many templates were not valid, or too
# many or too large to keep.
settings-backup-imported-templates-skipped =
    { $n ->
        [one] { $n } template could not be added.
       *[other] { $n } templates could not be added.
    }
# Follows the sentences after importing: { $n } is how many filters were not valid, or too
# many.
settings-backup-imported-filters-skipped =
    { $n ->
        [one] { $n } filter could not be added.
       *[other] { $n } filters could not be added.
    }
# The same, for accounts whose filters could not be written. { $accounts } lists them.
settings-backup-imported-filters-failed = The filters of { $accounts } could not be added.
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
settings-backup-replace-detail = Your preferences, color rules, smart mailboxes, shortcuts, quick actions and swipe actions become the ones in “{ $name }”.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Your preferences, color rules, smart mailboxes, shortcuts, quick actions and swipe actions become the ones in “{ $name }”, and so do the signatures, addresses and label colors of { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } is not on this { -device }: add it, then import again to bring back its signatures.
       *[other] { $accounts } are not on this { -device }: add them, then import again to bring back their signatures.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = It also adds { $accounts }, signed out: sign in once it is done.
# Follows the sentences above, when the file has Spaces: they replace this
# device's. { $n } is how many.
settings-backup-replace-spaces =
    { $n ->
        [one] Its { $n } Space replaces yours.
       *[other] Its { $n } Spaces replace yours.
    }
# Follows the sentences above, when the file has templates this device does not: they are
# added, and this device's stay. { $n } is how many.
settings-backup-replace-templates =
    { $n ->
        [one] It adds { $n } template to yours.
       *[other] It adds { $n } templates to yours.
    }
# Follows the sentences above, when the file has filters this device does not: they are
# added, and this device's stay. { $n } is how many.
settings-backup-replace-filters =
    { $n ->
        [one] It adds { $n } filter to yours.
       *[other] It adds { $n } filters to yours.
    }
# Follows that sentence: { $n } is how many of the filters added move mail to Trash.
settings-backup-replace-filters-trash =
    { $n ->
        [one] { $n } of them moves mail to Trash.
       *[other] { $n } of them move mail to Trash.
    }
