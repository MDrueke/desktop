# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Mind a(z) { $n } kijelölve
# Some threads are picked; { $n } is how many.
list-selected = { $n } kijelölve
list-select-all = Az összes kijelölése
list-clear-selection = Kijelölés törlése
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Az első { $count } beszélgetés kijelölve.
       *[other] Az első { $count } beszélgetés kijelölve.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } beszélgetés kijelölve
       *[other] { $n } beszélgetés kijelölve
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Késznek jelölés
list-move-to-inbox = Áthelyezés a Bejövőbe
list-read-or-unread = Olvasott vagy olvasatlan
list-star = Csillagozás
list-label = Címke
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Érkezett
list-move-to = Áthelyezés
list-snooze = Halasztás
list-spam = Spam
list-trash = Kuka
list-select = Kijelölés
list-deselect = Kijelölés megszüntetése
list-saving-to-drafts = Mentés a Piszkozatokba
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Helyben mentve, szinkronizálásra vár
list-scheduled-to-send = Küldésre ütemezve
list-remind-if-no-reply = Emlékeztessen, ha 3 napig nincs válasz

## Pull to refresh

list-pull-to-refresh = Húzza le a frissítéshez
list-release-to-refresh = Engedje el a frissítéshez
list-checking-for-mail = Levelek ellenőrzése…
# Shown when a refresh has finished.
list-pull-done = Kész

## The list's header

# Filter: every thread.
list-filter-all = Összes
# Filter: unread threads only.
list-filter-unread = Olvasatlan
list-filter-needs-reply = Válaszra vár
list-compose = Új levél
list-new-message = Új üzenet

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Nincs olvasatlan itt: { $mailbox }
list-empty-unread-line = Amit elolvasott, az is itt van még.
list-empty-search-title = Nincs találat
# { $query } is what was searched for.
list-empty-search-line = Semmi sem felel meg ennek: „{ $query }”.
list-search-for = Találatok a következőre: „{ $query }”
list-create-filter = Szűrő létrehozása
list-search-count =
    { $n ->
        [one] { $count } találat
       *[other] { $count } találat
    }
list-search-about =
    { $n ->
        [one] Kb. { $count } találat
       *[other] Kb. { $count } találat
    }
list-empty-unlisted-title = Még nincs itt minden
list-empty-unlisted-line = A többit nem sikerült ellenőrizni. Töltse újra a próbálkozáshoz.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Nincs semmi itt: { $mailbox }
list-empty-snoozed-line = Nyomja meg a H billentyűt egy beszélgetésen, hogy későbbre félretegye.
new-senders-show-all = Összes megjelenítése ({ $n })
list-empty-screener-title = Senki sem vár
list-empty-screener-line = Az ismeretlenek levelei itt várják a válaszát.
list-empty-scheduled-line = A Küldés később funkcióval küldött üzenetek itt várnak, amíg el nem mennek.
list-empty-reminders-line = Nyomja meg a H billentyűt, és válassza az „Emlékeztessen, ha nincs válasz” lehetőséget, hogy szóljunk, ha senki sem válaszol.
list-empty-line = A beszélgetések itt jelennek meg.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Nincs olvasatlan.
        [one] { $count } olvasatlan beszélgetés.
       *[other] { $count } olvasatlan beszélgetés.
    }
list-idle-drafts-line = Az elkezdett üzenetek itt várnak, amíg el nem küldi őket.
# Beside the J and K keys: they move through the list.
list-idle-move = Lépkedés
# Beside the Return key: it opens the conversation.
list-idle-open = Megnyitás

## Inbox Zero

list-inbox-zero = Inbox Zero.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Nyomja meg:
list-undo-after = a visszavonáshoz
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Ütemezett
list-mailbox-trash = Kuka
list-mailbox-spam = Spam
list-mailbox-inbox = Bejövő
list-mailbox-drafts = Piszkozatok
list-mailbox-sent = Elküldött
list-mailbox-done = Kész

## The list's sections

list-section-senders = ÚJ FELADÓK
list-section-starred = CSILLAGOZOTT
list-section-rest = MINDEN MÁS

## Dragging threads

list-drag-other-account = Ezek a beszélgetések egy másik fiókhoz tartoznak, és ez a fiók nem tudja fogadni őket.
list-drag-already-in-inbox = Már a Bejövőben van.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Én

## Screen readers

list-filters-a11y = Szűrő
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Olvasatlan
list-row-starred-a11y = Csillagozott
list-row-draft = Piszkozat
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } és még { $n }
       *[other] { $sender } és még { $n }
    }
list-row-snoozed-a11y = Halasztva eddig: { $when }
list-row-reminder-a11y = Visszajön { $when }, ha senki sem válaszol
list-row-messages-a11y =
    { $n ->
        [one] { $n } üzenet
       *[other] { $n } üzenet
    }
list-row-group-a11y = Csoport
list-group-count-more-a11y = { $n } vagy több
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Vissza a Bejövőbe
list-group-done-title = { $n } beszélgetés késznek jelölése?
list-group-trash-title = { $n } beszélgetés áthelyezése a Kukába?
list-group-ask-starred = Csillagozott: { $n }.
list-group-ask-older = A feladóval folytatott régebbi beszélgetések maradnak.
list-row-invite-a11y = Meghívó
list-row-attachments-a11y = Mellékletek
list-row-note-a11y = Jegyzet: { $note }
list-loading-a11y = Levelek betöltése
list-loading-more-a11y = További beszélgetések betöltése

list-duplicate-also-in = Itt is: { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Minden fájl
files-kind-image = Képek
files-kind-pdf = PDF-ek
files-kind-document = Dokumentumok
files-kind-sheet = Táblázatok
files-kind-slides = Bemutatók
files-kind-video = Videók
files-kind-audio = Hang
files-kind-archive = ZIP-fájlok
files-kind-invite = Meghívók
files-kind-code = Kód
files-kind-other = Egyéb fájlok
files-anyone = Bárki
files-you = Én
files-find = Fájl keresése
files-kinds-a11y = Fájltípus
files-senders-a11y = Küldő
files-since = Fájlok { $date } óta
files-everything = Minden fájl
files-kept = Fájlok az egyes fiókok megőrzött leveleiből
files-keep-more = Régebbi levelek megtartása
files-downloading = A régebbi levelek még töltődnek.
files-empty = Még nincsenek fájlok
files-empty-line = Az elküldött és kapott fájlok.
files-empty-match = Nincs egyező fájl
files-show-all = Minden fájl mutatása
files-save-all = Összes mentése
files-clear = Törlés
files-picked = { $n ->
    [one] 1 fájl kiválasztva
   *[other] { $n } fájl kiválasztva
}
files-saved = { $n ->
    [one] 1 fájl mentve ide: { $folder }.
   *[other] { $n } fájl mentve ide: { $folder }.
}
