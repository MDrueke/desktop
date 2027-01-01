# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Mostra o nascondi barra laterale
sidebar-back = Indietro
sidebar-forward = Avanti
sidebar-check-mail = Controlla la posta

## Offline

sidebar-offline = Offline
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting =
    { $n ->
        [one] Offline · { $n } azione in attesa
       *[other] Offline · { $n } azioni in attesa
    }
sidebar-offline-detail = Le modifiche vengono salvate e inviate quando torna la connessione
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } è lento a rispondere
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting =
    { $n ->
        [one] { $n } azione in attesa
       *[other] { $n } azioni in attesa
    }
sidebar-waiting-detail = Le modifiche vengono salvate e inviate appena il server risponde

## Search field

sidebar-search = Cerca nella posta
sidebar-clear-search = Cancella ricerca
sidebar-tree-a11y = Caselle

## Section titles, drawn in capitals

sidebar-section-split = CATEGORIE DELLA POSTA IN ARRIVO
sidebar-section-accounts = ACCOUNT
sidebar-section-mailbox = CASELLA
sidebar-section-labels = ETICHETTE
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = CARTELLE
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = TAG
sidebar-section-shared = CONDIVISI

## Rows

sidebar-all-inboxes = Tutta la posta in arrivo
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n } nascoste
sidebar-hide-again = Nascondile di nuovo
sidebar-new-label = Nuova etichetta
sidebar-new-folder = Nuova cartella
sidebar-new-tag = Nuovo tag
sidebar-account-folders-a11y = { $account }, cartelle
sidebar-account-labels-a11y = { $account }, etichette
sidebar-new-folder-in = Nuova cartella in { $account }
sidebar-new-label-in = Nuova etichetta in { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Mostra etichette interne
sidebar-show-folders-inside = Mostra cartelle interne
sidebar-hide-labels-inside = Nascondi etichette interne
sidebar-hide-folders-inside = Nascondi cartelle interne

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Team
sidebar-demo-calendar = Calendario
sidebar-demo-newsletters = Newsletter
sidebar-demo-other = Altro
sidebar-demo-product = Prodotto
sidebar-demo-design = Design
sidebar-demo-finance = Finanza
sidebar-demo-travel = Viaggi
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Lavoro · 3 account

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Riavvia
sidebar-update-install = Aggiorna
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } è pronto
sidebar-update-available = Nimbra { $version } è disponibile
sidebar-update-restart-detail = Riavvia Nimbra per aggiornare
sidebar-update-install-detail = Installa l’aggiornamento
# $version is the version just installed.
sidebar-just-updated = Nimbra è stato aggiornato a { $version }
sidebar-read-changelog = Leggi le novità
sidebar-open-release-notes = Apri le note di rilascio
sidebar-dismiss = Chiudi

## The Settings row at the bottom

sidebar-settings = Impostazioni
sidebar-add-account = Aggiungi account
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } account
       *[other] { $n } account
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Download della posta
sidebar-counting = Conteggio della posta
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent }%
sidebar-downloading-tip = La posta viene salvata su questo computer per aprirla e cercarla senza il server
sidebar-downloaded = Posta scaricata
