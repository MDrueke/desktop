# A row's right-click menu in the message list.

actions-menu-mark-read = Megjelölés olvasottként
actions-menu-mark-unread = Megjelölés olvasatlanként
actions-menu-star = Csillagozás
actions-menu-unstar = Csillag eltávolítása
actions-menu-mark-done = Késznek jelölés
actions-menu-move-to-inbox = Áthelyezés a Bejövőbe
actions-menu-move-to-trash = Áthelyezés a Kukába
actions-menu-delete-forever = Végleges törlés
actions-menu-report-spam = Spam bejelentése
actions-menu-open-in-gmail = Megnyitás a Gmailben
actions-menu-find-from = Levelek tőle: { $address }
actions-menu-find-with = Minden levél vele: { $address }
actions-menu-find-subject = Levelek ezzel a tárggyal

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Első betöltés: { $service }…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = A levelek első betöltése…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } beszélgetés
       *[other] { $n } beszélgetés
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Újraindítás
actions-menu-update = Frissítés
actions-menu-updating = Frissítés erre: Nimbra { $version }…
actions-menu-checking = Ellenőrzés: Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Bezárás
actions-notice-in-palette-a11y = A(z) { $action } a parancspalettán is megtalálható, { $key }.
actions-menu-undo = Visszavonás
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Elküldve

# The composer's From menu.
actions-menu-edit-addresses = Címek szerkesztése…

# The label picker.
actions-menu-search = Keresés
actions-menu-no-matches = Nincs találat
actions-menu-labels-need-account = A címkékhez csatlakoztatott fiók kell.
actions-menu-one-account = Egy fiók beszélgetéseit válassza ki.
actions-menu-no-labels = Még nincsenek címkéi.
actions-menu-no-tags = Még nincsenek kulcsszavai.
actions-menu-create-new = Új létrehozása…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Bejövő
actions-menu-spam = Spam
actions-menu-nowhere = Még nincs hová áthelyezni.

actions-menu-copy = Másolás
actions-menu-open-link = Hivatkozás megnyitása
actions-menu-copy-link = Hivatkozás másolása
actions-menu-save-image = Kép mentése másként…
actions-menu-copy-image = Kép másolása
actions-menu-open-image = Kép megnyitása
actions-menu-copy-nimbra-link = Nimbra-hivatkozás másolása
actions-link-copied = Hivatkozás másolva
actions-address-copied = Cím másolva

# The composer's signature menu.
actions-menu-no-signature = Nincs aláírás
actions-menu-edit-signatures = Aláírások szerkesztése…
actions-menu-reset-signature = Mentett aláírás visszaállítása
# A signature saved without a name.
actions-menu-untitled-signature = Névtelen

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Szerkesztés…
actions-menu-new-folder-inside = Új mappa ezen belül…
actions-menu-delete-folder = Mappa törlése…
actions-menu-new-label-inside = Új címke ezen belül…
actions-menu-delete-label = Címke törlése…
actions-menu-delete-tag = Kulcsszó törlése…
actions-menu-move-up = Feljebb
actions-menu-move-down = Lejjebb
actions-menu-mute-notifications = Értesítések némítása
actions-menu-unmute-notifications = Értesítések némításának feloldása

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Megjelenítés az oldalsávban
actions-menu-show-mailbox = { $name } megjelenítése
actions-menu-show-all-hidden = Összes megjelenítése
actions-menu-sidebar-settings = Oldalsáv beállításai…
actions-menu-hide-from-sidebar = Elrejtés az oldalsávból
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] A Bejövő-kategóriák sorrendjének visszaállítása
        [labels] A címkék sorrendjének visszaállítása
        [folders] A mappák sorrendjének visszaállítása
       *[other] A postafiókok sorrendjének visszaállítása
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] A Spam ürítése…
       *[trash] A Kuka ürítése…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Olvasónézet
actions-menu-original = Eredeti nézet
actions-menu-forward-attachment = Továbbítás mellékletként
actions-menu-print-conversation = Beszélgetés nyomtatása
actions-menu-print = Nyomtatás
actions-menu-save-all-attachments = Összes melléklet mentése
actions-menu-avatar-color = Avatar színe
actions-menu-always-show-in = Mindig itt jelenjen meg…
actions-menu-category-automatic = Automatikus
actions-menu-category-put = { $name } mindig itt jelenik meg: { $category }
actions-menu-category-put-automatic = { $name } újra automatikusan lesz rendezve
actions-menu-filter-like-this = Hasonló üzenetek szűrése
actions-menu-block-name = { $name } letiltása
actions-menu-unblock-name = { $name } tiltásának feloldása
actions-menu-delete-message = Ez az üzenet törlése
actions-menu-restore-message = Ez az üzenet visszaállítása
actions-menu-mark-unread-from-here = Megjelölés olvasatlanként innentől
actions-menu-translate = Fordítás
actions-menu-remind-if-no-reply = Emlékeztessen, ha nem jön válasz

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Ürítés: { $name }…
actions-empty-already = Már üres volt: { $name }.
actions-emptied =
    { $n ->
        [one] { $n } üzenet véglegesen törölve innen: { $name }.
       *[other] { $n } üzenet véglegesen törölve innen: { $name }.
    }
# Shown with the error that stopped it.
actions-empty-failed = Nem sikerült üríteni: { $name }
# { $email } is another account's address.
actions-empty-other-account = Ha ürítené ezt: { $name } (fiók: { $email }), nyissa meg azt a fiókot, és egyszer ürítse ott.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Spam
actions-bin-trash = Kuka

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] { $n } beszélgetés véglegesen törölve.
       *[other] { $n } beszélgetés véglegesen törölve.
    }
# { $email } is another account's address.
actions-delete-other-account = Ha véglegesen törölne ebből a fiókból: { $email }, nyissa meg azt a fiókot, és egyszer töröljön ott.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = { $n } elvetve
actions-removed-many-trash = { $n } a Kukába helyezve
actions-removed-many-inbox = { $n } a Bejövőbe helyezve
actions-removed-many-spam = { $n } spamként bejelentve
actions-removed-many-restored = { $n } visszaállítva
actions-removed-many-done = { $n } késznek jelölve

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Piszkozat elvetve
actions-removed-trash = A Kukába helyezve
actions-removed-inbox = A Bejövőbe helyezve
actions-removed-spam = Spamként bejelentve
actions-removed-restored = Visszaállítva
actions-removed-done = Késznek jelölve

# The times offered when snoozing.
actions-snooze-later-today = Ma később
actions-snooze-in-three-hours = Három óra múlva
actions-snooze-tomorrow-morning = Holnap reggel
actions-snooze-this-weekend = Ezen a hétvégén
actions-snooze-next-week = Jövő héten
actions-snooze-no-reply-three-days = Emlékeztessen, ha 3 napig nincs válasz
actions-snooze-no-reply-week = Emlékeztessen, ha egy hétig nincs válasz

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Ha senki sem válaszol, visszahozom ekkor: { $when }
actions-snoozed-until = Elhalasztva eddig: { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] Nem sikerült módosítani, ezért visszakerült a listára: „{ $subject }”: { $error }
       *[no] Nem sikerült módosítani: „{ $subject }”: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Még nincs válasz
actions-woke-back = Visszatért a halasztásból
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Ez a fiók most nincs csatlakoztatva.
actions-not-in-mailbox = Ez a beszélgetés már nincs a megnyitott postafiókban.

# Marking done what may be done already.
actions-marked-done = Késznek jelölve.
actions-done-already =
    { $n ->
        [one] Ez a beszélgetés már kész.
       *[other] Ezek a beszélgetések már készek.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Nincs
actions-swipe-done = Kész
actions-swipe-snooze = Halasztás
actions-swipe-trash = Kuka
actions-swipe-read = Olvasott
actions-swipe-star = Csillag

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Bejövő
actions-swipe-button-inbox-tip = Áthelyezés a Bejövőbe
actions-swipe-button-done = Kész
actions-swipe-button-done-tip = Késznek jelölés
actions-swipe-button-snooze = Halasztás
actions-swipe-button-snooze-tip = Halasztás
actions-swipe-button-delete = Törlés
actions-swipe-button-delete-tip = Végleges törlés
actions-swipe-button-trash = Kuka
actions-swipe-button-trash-tip = Áthelyezés a Kukába
actions-swipe-button-read = Olvasott
actions-swipe-button-read-tip = Megjelölés olvasottként
actions-swipe-button-unread = Olvasatlan
actions-swipe-button-unread-tip = Megjelölés olvasatlanként
actions-swipe-button-star = Csillag
actions-swipe-button-star-tip = Csillagozás
actions-swipe-button-unstar = Csillag le
actions-swipe-button-unstar-tip = Csillag eltávolítása
actions-message-deleted = Az üzenet a Kukába került
actions-menu-send-now = Küldés most

actions-menu-view-source = Forrás megtekintése
actions-menu-appearance = Megjelenés

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Beszélgetés műveletei
actions-menu-mailbox-a11y = Postafiók műveletei
actions-menu-account-a11y = Fiók műveletei
actions-menu-label-a11y = Címke műveletei
actions-menu-image-a11y = Kép műveletei
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Előző hónap
actions-snooze-next-month-a11y = Következő hónap
