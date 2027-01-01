# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Show or hide sidebar
sidebar-back = Back
sidebar-forward = Forward
sidebar-check-mail = Check for mail

## Offline

sidebar-offline = Offline
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting =
    { $n ->
        [one] Offline · { $n } action waiting
       *[other] Offline · { $n } actions waiting
    }
sidebar-offline-detail = Changes are kept and sent when the connection is back
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } is slow to respond
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting =
    { $n ->
        [one] { $n } action waiting
       *[other] { $n } actions waiting
    }
sidebar-waiting-detail = Changes are kept and sent as soon as the server answers

## Search field

sidebar-search = Search mail
sidebar-clear-search = Clear search
# For screen readers: the sidebar's sections, mailboxes, labels and accounts, under its search field.
sidebar-tree-a11y = Mailboxes

## Section titles, drawn in capitals

sidebar-section-split = INBOX CATEGORIES
sidebar-section-accounts = ACCOUNTS
sidebar-section-mailbox = MAILBOX
sidebar-section-labels = LABELS
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = FOLDERS
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = TAGS
# The mailboxes an account can open beside its own, such as a team's or another person's.
sidebar-section-shared = SHARED

## Rows

sidebar-all-inboxes = All inboxes
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n } hidden
sidebar-hide-again = Hide them again
sidebar-new-label = New label
sidebar-new-folder = New folder
sidebar-new-tag = New tag
sidebar-account-folders-a11y = { $account }, folders
sidebar-account-labels-a11y = { $account }, labels
sidebar-new-folder-in = New folder in { $account }
sidebar-new-label-in = New label in { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Show labels inside
sidebar-show-folders-inside = Show folders inside
sidebar-hide-labels-inside = Hide labels inside
sidebar-hide-folders-inside = Hide folders inside

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Team
sidebar-demo-calendar = Calendar
sidebar-demo-newsletters = Newsletters
sidebar-demo-other = Other
sidebar-demo-product = Product
sidebar-demo-design = Design
sidebar-demo-finance = Finance
sidebar-demo-travel = Travel
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Work · 3 accounts

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Restart
sidebar-update-install = Update
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } is ready
sidebar-update-available = Nimbra { $version } is available
sidebar-update-restart-detail = Restart Nimbra to update
sidebar-update-install-detail = Install the update
# $version is the version just installed.
sidebar-just-updated = Nimbra { $version } just updated
sidebar-read-changelog = Read the changelog
sidebar-open-release-notes = Open the release notes
sidebar-dismiss = Dismiss

## The Settings row at the bottom

sidebar-settings = Settings
# Under Settings before any account is added; the row opens Settings › Accounts.
sidebar-add-account = Add account
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } account
       *[other] { $n } accounts
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Downloading mail
# Before that, while its conversations are found and counted (no percent yet).
sidebar-counting = Counting mail
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent }%
sidebar-downloading-tip = Saving your mail on this computer so it opens and searches without the server
sidebar-downloaded = Mail downloaded
