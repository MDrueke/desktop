# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Shfaq ose fshih shiritin anësor
sidebar-back = Prapa
sidebar-forward = Para
sidebar-check-mail = Kontrollo postën

## Offline

sidebar-offline = Jashtë linje
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting =
    { $n ->
        [one] Jashtë linje · { $n } veprim në pritje
       *[other] Jashtë linje · { $n } veprime në pritje
    }
sidebar-offline-detail = Ndryshimet ruhen dhe dërgohen kur të kthehet lidhja
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } po vonon të përgjigjet
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting =
    { $n ->
        [one] { $n } veprim në pritje
       *[other] { $n } veprime në pritje
    }
sidebar-waiting-detail = Ndryshimet ruhen dhe dërgohen sapo të përgjigjet serveri

## Search field

sidebar-search = Kërko në postë
sidebar-clear-search = Pastro kërkimin
sidebar-tree-a11y = Kutitë postare

## Section titles, drawn in capitals

sidebar-section-split = KATEGORITË E KUTISË HYRËSE
sidebar-section-accounts = LLOGARITË
sidebar-section-mailbox = KUTIA POSTARE
sidebar-section-labels = ETIKETAT
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = DOSJET
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = SHENJAT
sidebar-section-shared = TË PËRBASHKËTA

## Rows

sidebar-all-inboxes = Të gjitha kutitë hyrëse
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n } të fshehura
sidebar-hide-again = Fshihi përsëri
sidebar-new-label = Etiketë e re
sidebar-new-folder = Dosje e re
sidebar-new-tag = Shenjë e re
sidebar-account-folders-a11y = { $account }, dosjet
sidebar-account-labels-a11y = { $account }, etiketat
sidebar-new-folder-in = Dosje e re në { $account }
sidebar-new-label-in = Etiketë e re në { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Shfaq etiketat brenda
sidebar-show-folders-inside = Shfaq dosjet brenda
sidebar-hide-labels-inside = Fshih etiketat brenda
sidebar-hide-folders-inside = Fshih dosjet brenda

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Ekipi
sidebar-demo-calendar = Kalendari
sidebar-demo-newsletters = Buletinet
sidebar-demo-other = Të tjera
sidebar-demo-product = Produkti
sidebar-demo-design = Dizajni
sidebar-demo-finance = Financat
sidebar-demo-travel = Udhëtimet
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Puna · 3 llogari

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Rinis
sidebar-update-install = Përditëso
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } është gati
sidebar-update-available = Nimbra { $version } është në dispozicion
sidebar-update-restart-detail = Rinisni Nimbra-n për ta përditësuar
sidebar-update-install-detail = Instaloni përditësimin
# $version is the version just installed.
sidebar-just-updated = Nimbra u përditësua në { $version }
sidebar-read-changelog = Lexoni listën e ndryshimeve
sidebar-open-release-notes = Hapni shënimet e versionit
sidebar-dismiss = Hiqe

## The Settings row at the bottom

sidebar-settings = Preferencat
sidebar-add-account = Shto llogari
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } llogari
       *[other] { $n } llogari
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Po shkarkohet posta
sidebar-counting = Po numërohet posta
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent }%
sidebar-downloading-tip = Posta po ruhet në këtë kompjuter, që të hapet dhe të kërkohet pa serverin
sidebar-downloaded = Posta u shkarkua
