# A row's right-click menu in the message list.

actions-menu-mark-read = Označit jako přečtené
actions-menu-mark-unread = Označit jako nepřečtené
actions-menu-star = Označit hvězdičkou
actions-menu-unstar = Odebrat hvězdičku
actions-menu-mark-done = Označit jako hotové
actions-menu-move-to-inbox = Přesunout do doručené pošty
actions-menu-move-to-trash = Přesunout do koše
actions-menu-delete-forever = Trvale smazat
actions-menu-report-spam = Nahlásit spam
actions-menu-open-in-gmail = Otevřít v Gmailu
actions-menu-find-from = Pošta od { $address }
actions-menu-find-with = Veškerá pošta s { $address }
actions-menu-find-subject = Pošta s tímto předmětem

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = První načítání služby { $service }…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = První načítání pošty…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } konverzace
        [few] { $n } konverzace
        [many] { $n } konverzace
       *[other] { $n } konverzací
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Restartovat
actions-menu-update = Aktualizovat
actions-menu-updating = Aktualizace na Nimbru { $version }…
actions-menu-checking = Ověřování Nimbry { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Zavřít
actions-notice-in-palette-a11y = { $action } najdeš také v paletě příkazů, { $key }.
actions-menu-undo = Zpět
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Odesláno

# The composer's From menu.
actions-menu-edit-addresses = Upravit adresy…

# The label picker.
actions-menu-search = Hledat
actions-menu-no-matches = Žádné shody
actions-menu-labels-need-account = Štítky vyžadují připojený účet.
actions-menu-one-account = Vyber konverzace z jednoho účtu.
actions-menu-no-labels = Zatím nemáš žádné štítky.
actions-menu-no-tags = Zatím nemáš žádné značky.
actions-menu-create-new = Vytvořit nový…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Doručená pošta
actions-menu-spam = Spam
actions-menu-nowhere = Zatím to není kam přesunout.

actions-menu-copy = Kopírovat
actions-menu-open-link = Otevřít odkaz
actions-menu-copy-link = Kopírovat odkaz
actions-menu-save-image = Uložit obrázek jako…
actions-menu-copy-image = Kopírovat obrázek
actions-menu-open-image = Otevřít obrázek
actions-menu-copy-nimbra-link = Kopírovat odkaz Nimbra
actions-link-copied = Odkaz zkopírován
actions-address-copied = Adresa zkopírována

# The composer's signature menu.
actions-menu-no-signature = Bez podpisu
actions-menu-edit-signatures = Upravit podpisy…
actions-menu-reset-signature = Obnovit uložený podpis
# A signature saved without a name.
actions-menu-untitled-signature = Bez názvu

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Upravit…
actions-menu-new-folder-inside = Nová podsložka…
actions-menu-delete-folder = Smazat složku…
actions-menu-new-label-inside = Nový vnořený štítek…
actions-menu-delete-label = Smazat štítek…
actions-menu-delete-tag = Smazat značku…
actions-menu-move-up = Posunout nahoru
actions-menu-move-down = Posunout dolů
actions-menu-mute-notifications = Ztlumit oznámení
actions-menu-unmute-notifications = Zrušit ztlumení oznámení

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Zobrazit v postranním panelu
actions-menu-show-mailbox = Zobrazit { $name }
actions-menu-show-all-hidden = Zobrazit vše
actions-menu-sidebar-settings = Nastavení postranního panelu…
actions-menu-hide-from-sidebar = Skrýt z postranního panelu
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Obnovit pořadí kategorií doručené pošty
        [labels] Obnovit pořadí štítků
        [folders] Obnovit pořadí složek
       *[other] Obnovit pořadí schránek
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Vysypat spam…
       *[trash] Vysypat koš…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Zobrazení čtečky
actions-menu-original = Původní zobrazení
actions-menu-forward-attachment = Přeposlat jako přílohu
actions-menu-print-conversation = Tisknout konverzaci
actions-menu-print = Tisknout
actions-menu-save-all-attachments = Uložit všechny přílohy
actions-menu-avatar-color = Barva avataru
actions-menu-always-show-in = Vždy zobrazit v…
actions-menu-category-automatic = Automaticky
actions-menu-category-put = { $name }: vždy zobrazit v { $category }
actions-menu-category-put-automatic = { $name }: znovu řazeno automaticky
actions-menu-filter-like-this = Filtrovat podobné zprávy
actions-menu-block-name = Blokovat { $name }
actions-menu-unblock-name = Odblokovat { $name }
actions-menu-delete-message = Smazat tuto zprávu
actions-menu-restore-message = Obnovit tuto zprávu
actions-menu-mark-unread-from-here = Označit jako nepřečtené odsud
actions-menu-translate = Přeložit
actions-menu-remind-if-no-reply = Připomenout, pokud nikdo neodpoví

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Vysypávání složky { $name }…
actions-empty-already = Složka { $name } už byla prázdná.
actions-emptied =
    { $n ->
        [one] Ze složky { $name } byla trvale smazána { $n } zpráva.
        [few] Ze složky { $name } byly trvale smazány { $n } zprávy.
        [many] Ze složky { $name } bylo trvale smazáno { $n } zprávy.
       *[other] Ze složky { $name } bylo trvale smazáno { $n } zpráv.
    }
# Shown with the error that stopped it.
actions-empty-failed = Složka { $name } nebyla vysypána
# { $email } is another account's address.
actions-empty-other-account = Chceš-li vysypat složku { $name } v účtu { $email }, otevři tento účet a jednou ji vysyp tam.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Spam
actions-bin-trash = Koš

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] Trvale smazána { $n } konverzace.
        [few] Trvale smazány { $n } konverzace.
        [many] Trvale smazáno { $n } konverzace.
       *[other] Trvale smazáno { $n } konverzací.
    }
# { $email } is another account's address.
actions-delete-other-account = Chceš-li trvale mazat z účtu { $email }, otevři tento účet a jednou smaž tam.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = Zahozeno: { $n }
actions-removed-many-trash = Přesunuto do koše: { $n }
actions-removed-many-inbox = Přesunuto do doručené pošty: { $n }
actions-removed-many-spam = Nahlášeno jako spam: { $n }
actions-removed-many-restored = Obnoveno: { $n }
actions-removed-many-done = Hotovo: { $n }

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Koncept zahozen
actions-removed-trash = Přesunuto do koše
actions-removed-inbox = Přesunuto do doručené pošty
actions-removed-spam = Nahlášeno jako spam
actions-removed-restored = Obnoveno
actions-removed-done = Hotovo

# The times offered when snoozing.
actions-snooze-later-today = Později dnes
actions-snooze-in-three-hours = Za tři hodiny
actions-snooze-tomorrow-morning = Zítra ráno
actions-snooze-this-weekend = Tento víkend
actions-snooze-next-week = Příští týden
actions-snooze-no-reply-three-days = Připomenout, když do 3 dnů nikdo neodpoví
actions-snooze-no-reply-week = Připomenout, když do týdne nikdo neodpoví

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Pokud nikdo neodpoví, vrátím ji zpět: { $when }
actions-snoozed-until = Odloženo do: { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] „{ $subject }“ se nepodařilo změnit, je zpět v seznamu: { $error }
       *[no] „{ $subject }“ se nepodařilo změnit: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Zatím bez odpovědi
actions-woke-back = Zpět z odložení
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Tento účet teď není připojený.
actions-not-in-mailbox = Tato konverzace už v otevřené schránce není.

# Marking done what may be done already.
actions-marked-done = Označeno jako hotové.
actions-done-already =
    { $n ->
        [one] Tato konverzace už je hotová.
        [few] Tyto konverzace už jsou hotové.
        [many] Tyto konverzace už jsou hotové.
       *[other] Tyto konverzace už jsou hotové.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Žádná
actions-swipe-done = Hotovo
actions-swipe-snooze = Odložit
actions-swipe-trash = Koš
actions-swipe-read = Přečtené
actions-swipe-star = Hvězdička

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Doručené
actions-swipe-button-inbox-tip = Přesunout do doručené pošty
actions-swipe-button-done = Hotovo
actions-swipe-button-done-tip = Označit jako hotové
actions-swipe-button-snooze = Odložit
actions-swipe-button-snooze-tip = Odložit
actions-swipe-button-delete = Smazat
actions-swipe-button-delete-tip = Smazat navždy
actions-swipe-button-trash = Koš
actions-swipe-button-trash-tip = Přesunout do koše
actions-swipe-button-read = Přečtené
actions-swipe-button-read-tip = Označit jako přečtené
actions-swipe-button-unread = Nepřečtené
actions-swipe-button-unread-tip = Označit jako nepřečtené
actions-swipe-button-star = Hvězdička
actions-swipe-button-star-tip = Označit hvězdičkou
actions-swipe-button-unstar = Bez hvězdičky
actions-swipe-button-unstar-tip = Odebrat hvězdičku
actions-message-deleted = Zpráva přesunuta do koše
actions-menu-send-now = Odeslat hned

actions-menu-view-source = Zobrazit zdroj
actions-menu-appearance = Vzhled

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Akce konverzace
actions-menu-mailbox-a11y = Akce schránky
actions-menu-account-a11y = Akce účtu
actions-menu-label-a11y = Akce štítku
actions-menu-image-a11y = Akce obrázku
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Předchozí měsíc
actions-snooze-next-month-a11y = Další měsíc
