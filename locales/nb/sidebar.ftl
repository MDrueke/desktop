# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Vis eller skjul sidepanelet
sidebar-back = Tilbake
sidebar-forward = Frem
sidebar-check-mail = Se etter e-post

## Offline

sidebar-offline = Frakoblet
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting =
    { $n ->
        [one] Frakoblet · { $n } handling venter
       *[other] Frakoblet · { $n } handlinger venter
    }
sidebar-offline-detail = Endringer lagres og sendes når tilkoblingen er tilbake
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } svarer tregt
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting =
    { $n ->
        [one] { $n } handling venter
       *[other] { $n } handlinger venter
    }
sidebar-waiting-detail = Endringer lagres og sendes så snart serveren svarer

## Search field

sidebar-search = Søk i e-post
sidebar-clear-search = Tøm søk
sidebar-tree-a11y = Postbokser

## Section titles, drawn in capitals

sidebar-section-split = INNBOKSKATEGORIER
sidebar-section-accounts = KONTOER
sidebar-section-mailbox = POSTBOKS
sidebar-section-labels = ETIKETTER
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = MAPPER
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = STIKKORD
sidebar-section-shared = FELLES

## Rows

sidebar-all-inboxes = Alle innbokser
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n } skjult
sidebar-hide-again = Skjul dem igjen
sidebar-new-label = Ny etikett
sidebar-new-folder = Ny mappe
sidebar-new-tag = Nytt stikkord
sidebar-account-folders-a11y = { $account }, mapper
sidebar-account-labels-a11y = { $account }, etiketter
sidebar-new-folder-in = Ny mappe i { $account }
sidebar-new-label-in = Ny etikett i { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Vis etiketter inni
sidebar-show-folders-inside = Vis mapper inni
sidebar-hide-labels-inside = Skjul etiketter inni
sidebar-hide-folders-inside = Skjul mapper inni

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Team
sidebar-demo-calendar = Kalender
sidebar-demo-newsletters = Nyhetsbrev
sidebar-demo-other = Annet
sidebar-demo-product = Produkt
sidebar-demo-design = Design
sidebar-demo-finance = Økonomi
sidebar-demo-travel = Reise
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Jobb · 3 kontoer

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Start på nytt
sidebar-update-install = Oppdater
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } er klar
sidebar-update-available = Nimbra { $version } er tilgjengelig
sidebar-update-restart-detail = Start Nimbra på nytt for å oppdatere
sidebar-update-install-detail = Installer oppdateringen
# $version is the version just installed.
sidebar-just-updated = Nimbra { $version } er nettopp oppdatert
sidebar-read-changelog = Les endringsloggen
sidebar-open-release-notes = Åpne versjonsmerknadene
sidebar-dismiss = Lukk

## The Settings row at the bottom

sidebar-settings = Innstillinger
sidebar-add-account = Legg til konto
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } konto
       *[other] { $n } kontoer
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Laster ned e-post
sidebar-counting = Teller e-post
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent } %
sidebar-downloading-tip = E-posten lagres på denne datamaskinen, så den kan åpnes og søkes i uten serveren
sidebar-downloaded = E-post lastet ned
