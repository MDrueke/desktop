# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Toon of verberg navigatiekolom
sidebar-back = Terug
sidebar-forward = Vooruit
sidebar-check-mail = Haal e-mail op

## Offline

sidebar-offline = Offline
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting =
    { $n ->
        [one] Offline · { $n } actie wachtend
       *[other] Offline · { $n } acties wachtend
    }
sidebar-offline-detail = Wijzigingen worden bewaard en verstuurd zodra de verbinding terug is
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } reageert traag
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting =
    { $n ->
        [one] { $n } actie wachtend
       *[other] { $n } acties wachtend
    }
sidebar-waiting-detail = Wijzigingen worden bewaard en verstuurd zodra de server antwoordt

## Search field

sidebar-search = Zoek in e-mail
sidebar-clear-search = Wis zoekopdracht
sidebar-tree-a11y = Postbussen

## Section titles, drawn in capitals

sidebar-section-split = INBOXCATEGORIEËN
sidebar-section-accounts = ACCOUNTS
sidebar-section-mailbox = POSTBUS
sidebar-section-labels = LABELS
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = MAPPEN
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = TAGS
sidebar-section-shared = GEDEELD

## Rows

sidebar-all-inboxes = Alle inboxen
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n } verborgen
sidebar-hide-again = Verberg ze weer
sidebar-new-label = Nieuw label
sidebar-new-folder = Nieuwe map
sidebar-new-tag = Nieuwe tag
sidebar-account-folders-a11y = { $account }, mappen
sidebar-account-labels-a11y = { $account }, labels
sidebar-new-folder-in = Nieuwe map in { $account }
sidebar-new-label-in = Nieuw label in { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Toon labels hierin
sidebar-show-folders-inside = Toon mappen hierin
sidebar-hide-labels-inside = Verberg labels hierin
sidebar-hide-folders-inside = Verberg mappen hierin

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Team
sidebar-demo-calendar = Agenda
sidebar-demo-newsletters = Nieuwsbrieven
sidebar-demo-other = Overig
sidebar-demo-product = Product
sidebar-demo-design = Ontwerp
sidebar-demo-finance = Financiën
sidebar-demo-travel = Reizen
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Werk · 3 accounts

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Herstart
sidebar-update-install = Werk bij
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } staat klaar
sidebar-update-available = Nimbra { $version } is beschikbaar
sidebar-update-restart-detail = Herstart Nimbra om bij te werken
sidebar-update-install-detail = Installeer de update
# $version is the version just installed.
sidebar-just-updated = Nimbra { $version } is net bijgewerkt
sidebar-read-changelog = Lees de wijzigingen
sidebar-open-release-notes = Open de releasenotes
sidebar-dismiss = Sluit

## The Settings row at the bottom

sidebar-settings = Instellingen
sidebar-add-account = Voeg account toe
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } account
       *[other] { $n } accounts
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = E-mail downloaden
sidebar-counting = E-mail tellen
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent }%
sidebar-downloading-tip = E-mail wordt op deze computer bewaard, zodat hij zonder server opent en doorzoekbaar is
sidebar-downloaded = E-mail gedownload
