# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Oldalsáv megjelenítése vagy elrejtése
sidebar-back = Vissza
sidebar-forward = Előre
sidebar-check-mail = Levelek ellenőrzése

## Offline

sidebar-offline = Offline
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting = Offline · várakozó műveletek: { $n }
sidebar-offline-detail = A módosítások megmaradnak, és a kapcsolat visszatérésekor mennek el
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } lassan válaszol
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting = Várakozó műveletek: { $n }
sidebar-waiting-detail = A módosítások megmaradnak, és amint a kiszolgáló válaszol, elmennek

## Search field

sidebar-search = Keresés a levelekben
sidebar-clear-search = Keresés törlése
sidebar-tree-a11y = Postafiókok

## Section titles, drawn in capitals

sidebar-section-split = A BEJÖVŐ KATEGÓRIÁI
sidebar-section-accounts = FIÓKOK
sidebar-section-mailbox = POSTAFIÓK
sidebar-section-labels = CÍMKÉK
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = MAPPÁK
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = KULCSSZAVAK
sidebar-section-shared = MEGOSZTOTT

## Rows

sidebar-all-inboxes = Összes bejövő
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n } rejtett
sidebar-hide-again = Elrejtés újra
sidebar-new-label = Új címke
sidebar-new-folder = Új mappa
sidebar-new-tag = Új kulcsszó
sidebar-account-folders-a11y = { $account }, mappák
sidebar-account-labels-a11y = { $account }, címkék
sidebar-new-folder-in = Új mappa itt: { $account }
sidebar-new-label-in = Új címke itt: { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = A benne lévő címkék mutatása
sidebar-show-folders-inside = A benne lévő mappák mutatása
sidebar-hide-labels-inside = A benne lévő címkék elrejtése
sidebar-hide-folders-inside = A benne lévő mappák elrejtése

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Csapat
sidebar-demo-calendar = Naptár
sidebar-demo-newsletters = Hírlevelek
sidebar-demo-other = Egyéb
sidebar-demo-product = Termék
sidebar-demo-design = Dizájn
sidebar-demo-finance = Pénzügyek
sidebar-demo-travel = Utazás
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Munka · 3 fiók

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Újraindítás
sidebar-update-install = Frissítés
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = A Nimbra { $version } készen áll
sidebar-update-available = Elérhető: Nimbra { $version }
sidebar-update-restart-detail = A frissítéshez indítsa újra a Nimbrát
sidebar-update-install-detail = A frissítés telepítése
# $version is the version just installed.
sidebar-just-updated = Frissítve: Nimbra { $version }
sidebar-read-changelog = A változásnapló elolvasása
sidebar-open-release-notes = A kiadási megjegyzések megnyitása
sidebar-dismiss = Bezárás

## The Settings row at the bottom

sidebar-settings = Beállítások
sidebar-add-account = Fiók hozzáadása
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } fiók
       *[other] { $n } fiók
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Levelek letöltése
sidebar-counting = Levelek számlálása
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent }%
sidebar-downloading-tip = A levelek erre a számítógépre mentődnek, hogy szerver nélkül is megnyithatók és kereshetők legyenek
sidebar-downloaded = Levelek letöltve
