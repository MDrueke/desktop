# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Pokaż lub ukryj pasek boczny
sidebar-back = Wstecz
sidebar-forward = Dalej
sidebar-check-mail = Sprawdź pocztę

## Offline

sidebar-offline = Offline
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting = Offline · oczekujące działania: { $n }
sidebar-offline-detail = Zmiany są zachowywane i wysyłane, gdy połączenie wróci
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } odpowiada powoli
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting = Oczekujące działania: { $n }
sidebar-waiting-detail = Zmiany są zachowywane i wysyłane, gdy tylko serwer odpowie

## Search field

sidebar-search = Szukaj w poczcie
sidebar-clear-search = Wyczyść wyszukiwanie
sidebar-tree-a11y = Skrzynki

## Section titles, drawn in capitals

sidebar-section-split = KATEGORIE ODEBRANYCH
sidebar-section-accounts = KONTA
sidebar-section-mailbox = SKRZYNKA
sidebar-section-labels = ETYKIETY
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = FOLDERY
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = ZNACZNIKI
sidebar-section-shared = UDOSTĘPNIONE

## Rows

sidebar-all-inboxes = Wszystkie odebrane
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = Ukryte: { $n }
sidebar-hide-again = Ukryj je ponownie
sidebar-new-label = Nowa etykieta
sidebar-new-folder = Nowy folder
sidebar-new-tag = Nowy znacznik
sidebar-account-folders-a11y = { $account }, foldery
sidebar-account-labels-a11y = { $account }, etykiety
sidebar-new-folder-in = Nowy folder w { $account }
sidebar-new-label-in = Nowa etykieta w { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Pokaż etykiety w środku
sidebar-show-folders-inside = Pokaż foldery w środku
sidebar-hide-labels-inside = Ukryj etykiety w środku
sidebar-hide-folders-inside = Ukryj foldery w środku

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Zespół
sidebar-demo-calendar = Kalendarz
sidebar-demo-newsletters = Newslettery
sidebar-demo-other = Inne
sidebar-demo-product = Produkt
sidebar-demo-design = Projekt
sidebar-demo-finance = Finanse
sidebar-demo-travel = Podróże
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Praca · 3 konta

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Uruchom ponownie
sidebar-update-install = Uaktualnij
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } jest gotowa
sidebar-update-available = Dostępna jest Nimbra { $version }
sidebar-update-restart-detail = Uruchom Nimbrę ponownie, aby uaktualnić
sidebar-update-install-detail = Zainstaluj uaktualnienie
# $version is the version just installed.
sidebar-just-updated = Uaktualniono do Nimbry { $version }
sidebar-read-changelog = Przeczytaj listę zmian
sidebar-open-release-notes = Otwórz informacje o wersji
sidebar-dismiss = Zamknij

## The Settings row at the bottom

sidebar-settings = Ustawienia
sidebar-add-account = Dodaj konto
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } konto
        [few] { $n } konta
        [many] { $n } kont
       *[other] { $n } konta
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Pobieranie poczty
sidebar-counting = Liczenie poczty
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent }%
sidebar-downloading-tip = Poczta jest zapisywana na tym komputerze, aby można ją było otwierać i przeszukiwać bez serwera
sidebar-downloaded = Poczta pobrana
