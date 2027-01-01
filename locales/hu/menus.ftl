# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = A Nimbra névjegye
menu-app-check-for-updates = Frissítések keresése…
menu-app-settings = Beállítások…
menu-app-hide-nimbra = Nimbra elrejtése
menu-app-hide-others = A többi elrejtése
menu-app-show-all = Az összes megjelenítése
menu-app-quit-nimbra = Kilépés a Nimbrából

menu-file = Fájl
menu-file-new-message = Új üzenet
menu-file-check-for-mail = Levelek ellenőrzése
menu-file-print-conversation = Beszélgetés nyomtatása…
menu-file-print-this-message = Ez az üzenet nyomtatása…
menu-file-close-window = Ablak bezárása

menu-edit = Szerkesztés
menu-edit-cut = Kivágás
menu-edit-copy = Másolás
menu-edit-paste = Beillesztés
menu-edit-select-all = Az összes kijelölése
menu-edit-find-mail = Levelek keresése
menu-edit-command-palette = Parancspaletta…

menu-view = Nézet
menu-view-show-or-hide-sidebar = Oldalsáv megjelenítése vagy elrejtése
menu-view-show-or-hide-list = Lista megjelenítése vagy elrejtése
menu-view-original-formatting-or-reader = Eredeti formázás vagy olvasónézet
menu-view-default-text-size = Alapértelmezett betűméret
menu-view-bigger-text = Nagyobb betűk
menu-view-smaller-text = Kisebb betűk
menu-view-actual-size = Tényleges méret
menu-view-zoom-in = Nagyítás
menu-view-zoom-out = Kicsinyítés

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Megjelenés
menu-appearance-system = Rendszer
menu-appearance-light = Világos
menu-appearance-dark = Sötét
menu-appearance-switch-light-and-dark = Váltás világos és sötét között

menu-message = Üzenet
menu-message-reply = Válasz
menu-message-reply-all = Válasz mindenkinek
menu-message-forward = Továbbítás
menu-message-forward-as-attachment = Továbbítás mellékletként
menu-message-mark-done = Késznek jelölés
menu-message-mark-read-or-unread = Olvasottnak vagy olvasatlannak jelölés
menu-message-star = Csillagozás
menu-message-snooze = Halasztás…
menu-message-move-to = Áthelyezés…
menu-message-move-to-trash = Áthelyezés a Kukába
menu-message-report-spam = Spam bejelentése
menu-message-undo = Visszavonás

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Ablak
menu-window-minimize = Kis méret
menu-window-close-window = Ablak bezárása

menu-window-button-minimize = Minimalizálás
menu-window-button-maximize = Maximalizálás
menu-window-button-restore = Visszaállítás

menu-help = Súgó
menu-help-report-a-problem = Probléma jelentése…
menu-help-keyboard-shortcuts = Billentyűparancsok
menu-help-release-notes = Kiadási megjegyzések
menu-help-diagnostics = Diagnosztika…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Új üzenet
menu-dock-inbox = Bejövő
menu-dock-starred = Csillagozott
menu-dock-snoozed = Elhalasztott
menu-dock-drafts = Piszkozatok
menu-dock-sent = Elküldött

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Írjon be egy parancsot, postafiókot vagy keresett szavakat
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Mappa vagy címke
        [one] Mappa vagy címke
       *[other] Mappa vagy címke { $n } beszélgetéshez
    }
palette-move-to = Áthelyezés…
palette-hide-images = Képek elrejtése olvasónézetben
palette-show-images = Képek mutatása olvasónézetben
palette-snooze = Halasztás…
palette-all-inboxes = Összes bejövő
# Beside an account's row, dimmed.
palette-account = Fiók
# The last row while typing; $words is what was typed.
palette-search-mail = Keresés a levelekben: „{ $words }”
palette-inbox = Bejövő
palette-spam = Spam
palette-new-folder = Új mappa…
palette-new-label = Új címke…
# Group headings, shown in capitals.
palette-head-conversation = Ez a beszélgetés
palette-head-commands = Parancsok
palette-head-go-to = Ugrás
palette-head-mail = Levelek
palette-head-recent = Legutóbbiak
palette-head-move-to = Áthelyezés ide
palette-head-everywhere = Mindenhol
# The badge before the field in Move to.
palette-move-to-badge = Áthelyezés
palette-nowhere = Még nincs hová áthelyezni.
palette-no-matches = Nincs találat
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Áthelyezés
palette-enter-open = Megnyitás
palette-enter-search = Keresés
palette-enter-run = Futtatás
palette-hint-navigate = Navigálás
palette-hint-commands = Parancsok
palette-hint-close = Bezárás
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = Billentyűparancs módosítása
palette-hint-remove = Billentyűparancs eltávolítása

menu-message-view-source = Forrás megtekintése
palette-view-source = Forrás megtekintése
palette-copy-source = Forrás másolása

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = Parancspaletta
palette-results-a11y = Találatok
palette-count-a11y =
    { $n ->
        [one] { $n } találat
       *[other] { $n } találat
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = Áthelyezés ide: { $folder } ({ $account })…
palette-across-moved = Áthelyezve ide: { $folder } ({ $account }). A visszavonás csak az eredetit hozza vissza.
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
        [one] Átmásolva ide: { $folder } ({ $account }). Közben valami megváltozott, ezért az eredeti nem került áthelyezésre.
       *[other] Átmásolva ide: { $folder } ({ $account }). Közben { $n } megváltozott, ezért ezek eredetije nem került áthelyezésre.
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = Áthelyezve ide: { $folder } ({ $account }). Az eredeti a Kukában van.
palette-across-failed = Nem került át ide: { $account }. Az eredeti változatlan: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = Néhány üzenete már itt van: { $account }.
palette-across-not-connected = { $account } nincs csatlakoztatva.
palette-across-copy-badge = Másolás
palette-across-copy-placeholder =
    { $n ->
        [0] Mappa egy másik fiókban a másolatnak
        [one] Mappa egy másik fiókban a másolatnak
       *[other] Mappa egy másik fiókban { $n } beszélgetés másolatának
    }
palette-across-enter-copy = Másolás
palette-across-copying = Másolás ide: { $folder } ({ $account })…
palette-across-copy-done = Átmásolva ide: { $folder } ({ $account }). Az eredeti a helyén marad.
palette-across-copy-failed = Nem sikerült ide másolni: { $account }. { $why }
palette-across-into-placeholder = Mappa itt: { $account }
palette-across-menu-account = Ide: { $account }…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = Ebben a beszélgetésben van egy el nem küldött piszkozat. Előbb küldd el vagy vesd el, vagy másold a beszélgetést.
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = Ebben a beszélgetésben nincs áthelyezhető vagy másolható üzenet.
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
        [one] Egy már itt van: { $account }. A többi változatlan: { $why }
       *[other] { $n } már itt van: { $account }. A többi változatlan: { $why }
    }
