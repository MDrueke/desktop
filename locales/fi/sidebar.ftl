# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Näytä tai piilota sivupalkki
sidebar-back = Takaisin
sidebar-forward = Eteenpäin
sidebar-check-mail = Tarkista uudet viestit

## Offline

sidebar-offline = Offline
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting = Offline · odottavia toimintoja: { $n }
sidebar-offline-detail = Muutokset säilytetään ja lähetetään, kun yhteys palaa
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } vastaa hitaasti
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting = Odottavia toimintoja: { $n }
sidebar-waiting-detail = Muutokset säilytetään ja lähetetään heti, kun palvelin vastaa

## Search field

sidebar-search = Hae viesteistä
sidebar-clear-search = Tyhjennä haku
sidebar-tree-a11y = Postilaatikot

## Section titles, drawn in capitals

sidebar-section-split = SAAPUNEIDEN LUOKAT
sidebar-section-accounts = TILIT
sidebar-section-mailbox = POSTILAATIKKO
sidebar-section-labels = TUNNISTEET
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = KANSIOT
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = AVAINSANAT
sidebar-section-shared = YHTEISET

## Rows

sidebar-all-inboxes = Kaikki saapuneet
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n } piilotettu
sidebar-hide-again = Piilota taas
sidebar-new-label = Uusi tunniste
sidebar-new-folder = Uusi kansio
sidebar-new-tag = Uusi avainsana
sidebar-account-folders-a11y = { $account }, kansiot
sidebar-account-labels-a11y = { $account }, tunnisteet
sidebar-new-folder-in = Uusi kansio tilille { $account }
sidebar-new-label-in = Uusi tunniste tilille { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Näytä sisemmät tunnisteet
sidebar-show-folders-inside = Näytä sisemmät kansiot
sidebar-hide-labels-inside = Piilota sisemmät tunnisteet
sidebar-hide-folders-inside = Piilota sisemmät kansiot

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Tiimi
sidebar-demo-calendar = Kalenteri
sidebar-demo-newsletters = Uutiskirjeet
sidebar-demo-other = Muut
sidebar-demo-product = Tuote
sidebar-demo-design = Suunnittelu
sidebar-demo-finance = Talous
sidebar-demo-travel = Matkat
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Työ · 3 tiliä

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Käynnistä uudelleen
sidebar-update-install = Päivitä
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } on valmis
sidebar-update-available = Nimbra { $version } on saatavilla
sidebar-update-restart-detail = Päivitä käynnistämällä Nimbra uudelleen
sidebar-update-install-detail = Asenna päivitys
# $version is the version just installed.
sidebar-just-updated = Nimbra päivitettiin versioon { $version }
sidebar-read-changelog = Lue muutosloki
sidebar-open-release-notes = Avaa julkaisutiedot
sidebar-dismiss = Sulje

## The Settings row at the bottom

sidebar-settings = Asetukset
sidebar-add-account = Lisää tili
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } tili
       *[other] { $n } tiliä
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Ladataan postia
sidebar-counting = Lasketaan postia
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent } %
sidebar-downloading-tip = Posti tallennetaan tälle tietokoneelle, jotta sen voi avata ja siitä voi hakea ilman palvelinta
sidebar-downloaded = Posti ladattu
