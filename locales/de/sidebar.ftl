# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Seitenleiste ein- oder ausblenden
sidebar-back = Zurück
sidebar-forward = Vorwärts
sidebar-check-mail = Nach neuen E-Mails sehen

## Offline

sidebar-offline = Offline
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting =
    { $n ->
        [one] Offline · { $n } Aktion wartet
       *[other] Offline · { $n } Aktionen warten
    }
sidebar-offline-detail = Änderungen werden behalten und gesendet, sobald die Verbindung wieder da ist
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } antwortet langsam
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting =
    { $n ->
        [one] { $n } Aktion wartet
       *[other] { $n } Aktionen warten
    }
sidebar-waiting-detail = Änderungen werden behalten und gesendet, sobald der Server antwortet

## Search field

sidebar-search = E-Mails durchsuchen
sidebar-clear-search = Suche löschen
sidebar-tree-a11y = Postfächer

## Section titles, drawn in capitals

sidebar-section-split = POSTEINGANGSKATEGORIEN
sidebar-section-accounts = KONTEN
sidebar-section-mailbox = POSTFACH
sidebar-section-labels = LABELS
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = ORDNER
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = SCHLAGWÖRTER
sidebar-section-shared = FREIGEGEBEN

## Rows

sidebar-all-inboxes = Alle Posteingänge
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n } ausgeblendet
sidebar-hide-again = Wieder ausblenden
sidebar-new-label = Neues Label
sidebar-new-folder = Neuer Ordner
sidebar-new-tag = Neues Schlagwort
sidebar-account-folders-a11y = { $account }, Ordner
sidebar-account-labels-a11y = { $account }, Labels
sidebar-new-folder-in = Neuer Ordner in { $account }
sidebar-new-label-in = Neues Label in { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Labels darin einblenden
sidebar-show-folders-inside = Ordner darin einblenden
sidebar-hide-labels-inside = Labels darin ausblenden
sidebar-hide-folders-inside = Ordner darin ausblenden

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Team
sidebar-demo-calendar = Kalender
sidebar-demo-newsletters = Newsletter
sidebar-demo-other = Sonstiges
sidebar-demo-product = Produkt
sidebar-demo-design = Design
sidebar-demo-finance = Finanzen
sidebar-demo-travel = Reisen
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Arbeit · 3 Konten

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Neu starten
sidebar-update-install = Aktualisieren
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } ist bereit
sidebar-update-available = Nimbra { $version } ist verfügbar
sidebar-update-restart-detail = Zum Aktualisieren Nimbra neu starten
sidebar-update-install-detail = Update installieren
# $version is the version just installed.
sidebar-just-updated = Nimbra { $version } wurde aktualisiert
sidebar-read-changelog = Änderungsprotokoll lesen
sidebar-open-release-notes = Versionshinweise öffnen
sidebar-dismiss = Schließen

## The Settings row at the bottom

sidebar-settings = Einstellungen
sidebar-add-account = Konto hinzufügen
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } Konto
       *[other] { $n } Konten
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = E-Mails werden geladen
sidebar-counting = E-Mails werden gezählt
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent } %
sidebar-downloading-tip = E-Mails werden auf diesem Computer gespeichert, damit sie sich ohne Server öffnen und durchsuchen lassen
sidebar-downloaded = E-Mails geladen
