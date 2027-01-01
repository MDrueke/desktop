# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Zobrazit nebo skrýt postranní panel
sidebar-back = Zpět
sidebar-forward = Vpřed
sidebar-check-mail = Zkontrolovat poštu

## Offline

sidebar-offline = Offline
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting = Offline · čekající akce: { $n }
sidebar-offline-detail = Změny se uchovají a odešlou, až bude připojení zpět
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } odpovídá pomalu
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting = Čekající akce: { $n }
sidebar-waiting-detail = Změny se uchovají a odešlou, jakmile server odpoví

## Search field

sidebar-search = Hledat v poště
sidebar-clear-search = Vymazat hledání
sidebar-tree-a11y = Schránky

## Section titles, drawn in capitals

sidebar-section-split = KATEGORIE DORUČENÉ POŠTY
sidebar-section-accounts = ÚČTY
sidebar-section-mailbox = SCHRÁNKA
sidebar-section-labels = ŠTÍTKY
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = SLOŽKY
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = ZNAČKY
sidebar-section-shared = SDÍLENÉ

## Rows

sidebar-all-inboxes = Všechny doručené
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = Skryté: { $n }
sidebar-hide-again = Znovu je skrýt
sidebar-new-label = Nový štítek
sidebar-new-folder = Nová složka
sidebar-new-tag = Nová značka
sidebar-account-folders-a11y = { $account }, složky
sidebar-account-labels-a11y = { $account }, štítky
sidebar-new-folder-in = Nová složka v účtu { $account }
sidebar-new-label-in = Nový štítek v účtu { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Zobrazit vnořené štítky
sidebar-show-folders-inside = Zobrazit vnořené složky
sidebar-hide-labels-inside = Skrýt vnořené štítky
sidebar-hide-folders-inside = Skrýt vnořené složky

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Tým
sidebar-demo-calendar = Kalendář
sidebar-demo-newsletters = Newslettery
sidebar-demo-other = Ostatní
sidebar-demo-product = Produkt
sidebar-demo-design = Design
sidebar-demo-finance = Finance
sidebar-demo-travel = Cestování
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Práce · 3 účty

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Restartovat
sidebar-update-install = Aktualizovat
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } je připravená
sidebar-update-available = Je k dispozici Nimbra { $version }
sidebar-update-restart-detail = Restartuj Nimbru a aktualizuj
sidebar-update-install-detail = Nainstalovat aktualizaci
# $version is the version just installed.
sidebar-just-updated = Nimbra byla právě aktualizována na { $version }
sidebar-read-changelog = Přečíst seznam změn
sidebar-open-release-notes = Otevřít poznámky k verzi
sidebar-dismiss = Zavřít

## The Settings row at the bottom

sidebar-settings = Nastavení
sidebar-add-account = Přidat účet
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } účet
        [few] { $n } účty
        [many] { $n } účtu
       *[other] { $n } účtů
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Stahování pošty
sidebar-counting = Počítání pošty
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent } %
sidebar-downloading-tip = Pošta se ukládá do tohoto počítače, aby šla otevřít a prohledat bez serveru
sidebar-downloaded = Pošta stažena
