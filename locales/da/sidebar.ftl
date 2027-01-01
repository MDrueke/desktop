# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Vis eller skjul indholdsoversigt
sidebar-back = Tilbage
sidebar-forward = Frem
sidebar-check-mail = Tjek for ny mail

## Offline

sidebar-offline = Offline
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting =
    { $n ->
        [one] Offline · { $n } handling venter
       *[other] Offline · { $n } handlinger venter
    }
sidebar-offline-detail = Ændringer gemmes og sendes, når forbindelsen er tilbage
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } er langsom til at svare
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting =
    { $n ->
        [one] { $n } handling venter
       *[other] { $n } handlinger venter
    }
sidebar-waiting-detail = Ændringer gemmes og sendes, så snart serveren svarer

## Search field

sidebar-search = Søg i mail
sidebar-clear-search = Ryd søgning
sidebar-tree-a11y = Postkasser

## Section titles, drawn in capitals

sidebar-section-split = INDBAKKEKATEGORIER
sidebar-section-accounts = KONTI
sidebar-section-mailbox = POSTKASSE
sidebar-section-labels = ETIKETTER
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = MAPPER
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = TAGS
sidebar-section-shared = DELTE

## Rows

sidebar-all-inboxes = Alle indbakker
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n } skjult
sidebar-hide-again = Skjul dem igen
sidebar-new-label = Ny etiket
sidebar-new-folder = Ny mappe
sidebar-new-tag = Nyt tag
sidebar-account-folders-a11y = { $account }, mapper
sidebar-account-labels-a11y = { $account }, etiketter
sidebar-new-folder-in = Ny mappe i { $account }
sidebar-new-label-in = Ny etiket i { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Vis etiketter heri
sidebar-show-folders-inside = Vis mapper heri
sidebar-hide-labels-inside = Skjul etiketter heri
sidebar-hide-folders-inside = Skjul mapper heri

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Team
sidebar-demo-calendar = Kalender
sidebar-demo-newsletters = Nyhedsbreve
sidebar-demo-other = Andet
sidebar-demo-product = Produkt
sidebar-demo-design = Design
sidebar-demo-finance = Økonomi
sidebar-demo-travel = Rejser
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Arbejde · 3 konti

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Genstart
sidebar-update-install = Opdater
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } er klar
sidebar-update-available = Nimbra { $version } er tilgængelig
sidebar-update-restart-detail = Genstart Nimbra for at opdatere
sidebar-update-install-detail = Installer opdateringen
# $version is the version just installed.
sidebar-just-updated = Nimbra er opdateret til { $version }
sidebar-read-changelog = Læs ændringsloggen
sidebar-open-release-notes = Åbn versionsnoterne
sidebar-dismiss = Luk

## The Settings row at the bottom

sidebar-settings = Indstillinger
sidebar-add-account = Tilføj konto
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } konto
       *[other] { $n } konti
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Henter mail
sidebar-counting = Tæller mail
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent } %
sidebar-downloading-tip = Din mail gemmes på denne computer, så den kan åbnes og søges i uden serveren
sidebar-downloaded = Mail hentet
