# A row's right-click menu in the message list.

actions-menu-mark-read = Segna come letto
actions-menu-mark-unread = Segna come da leggere
actions-menu-star = Aggiungi a Speciali
actions-menu-unstar = Rimuovi da Speciali
actions-menu-mark-done = Segna come fatto
actions-menu-move-to-inbox = Sposta in Posta in arrivo
actions-menu-move-to-trash = Sposta nel Cestino
actions-menu-delete-forever = Elimina definitivamente
actions-menu-report-spam = Segnala come spam
actions-menu-open-in-gmail = Apri in Gmail
actions-menu-find-from = Posta da { $address }
actions-menu-find-with = Tutta la posta con { $address }
actions-menu-find-subject = Posta con questo oggetto

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Primo caricamento di { $service }…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Primo caricamento della posta…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } conversazione
       *[other] { $n } conversazioni
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Riavvia
actions-menu-update = Aggiorna
actions-menu-updating = Aggiornamento a Nimbra { $version }…
actions-menu-checking = Verifica di Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Chiudi
actions-notice-in-palette-a11y = { $action } è anche nella tavolozza comandi, { $key }.
actions-menu-undo = Annulla
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Inviato

# The composer's From menu.
actions-menu-edit-addresses = Modifica indirizzi…

# The label picker.
actions-menu-search = Cerca
actions-menu-no-matches = Nessun risultato
actions-menu-labels-need-account = Le etichette richiedono un account connesso.
actions-menu-one-account = Scegli conversazioni di un solo account.
actions-menu-no-labels = Non hai ancora etichette.
actions-menu-no-tags = Non hai ancora tag.
actions-menu-create-new = Crea nuova…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Posta in arrivo
actions-menu-spam = Spam
actions-menu-nowhere = Non c’è ancora un posto dove spostarla.

actions-menu-copy = Copia
actions-menu-open-link = Apri link
actions-menu-copy-link = Copia link
actions-menu-save-image = Salva immagine con nome…
actions-menu-copy-image = Copia immagine
actions-menu-open-image = Apri immagine
actions-menu-copy-nimbra-link = Copia link Nimbra
actions-link-copied = Link copiato
actions-address-copied = Indirizzo copiato

# The composer's signature menu.
actions-menu-no-signature = Nessuna firma
actions-menu-edit-signatures = Modifica firme…
actions-menu-reset-signature = Ripristina la firma salvata
# A signature saved without a name.
actions-menu-untitled-signature = Senza titolo

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Modifica…
actions-menu-new-folder-inside = Nuova cartella all’interno…
actions-menu-delete-folder = Elimina cartella…
actions-menu-new-label-inside = Nuova etichetta all’interno…
actions-menu-delete-label = Elimina etichetta…
actions-menu-delete-tag = Elimina tag…
actions-menu-move-up = Sposta su
actions-menu-move-down = Sposta giù
actions-menu-mute-notifications = Silenzia le notifiche
actions-menu-unmute-notifications = Riattiva le notifiche

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Mostra nella barra laterale
actions-menu-show-mailbox = Mostra { $name }
actions-menu-show-all-hidden = Mostra tutte
actions-menu-sidebar-settings = Impostazioni della barra laterale…
actions-menu-hide-from-sidebar = Nascondi dalla barra laterale
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Ripristina ordine delle categorie della posta in arrivo
        [labels] Ripristina ordine delle etichette
        [folders] Ripristina ordine delle cartelle
       *[other] Ripristina ordine delle caselle
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Svuota Spam…
       *[trash] Svuota Cestino…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Vista lettura
actions-menu-original = Vista originale
actions-menu-forward-attachment = Inoltra come allegato
actions-menu-print-conversation = Stampa conversazione
actions-menu-print = Stampa
actions-menu-save-all-attachments = Salva tutti gli allegati
actions-menu-avatar-color = Colore avatar
actions-menu-always-show-in = Mostra sempre in…
actions-menu-category-automatic = Automatico
actions-menu-category-put = { $name } verrà mostrato sempre in { $category }
actions-menu-category-put-automatic = { $name } è di nuovo ordinato automaticamente
actions-menu-filter-like-this = Filtra messaggi simili
actions-menu-block-name = Blocca { $name }
actions-menu-unblock-name = Sblocca { $name }
actions-menu-delete-message = Elimina questo messaggio
actions-menu-restore-message = Ripristina questo messaggio
actions-menu-mark-unread-from-here = Segna come da leggere da qui
actions-menu-translate = Traduci
actions-menu-remind-if-no-reply = Ricordamelo se non c’è risposta

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Svuotamento di { $name }…
actions-empty-already = { $name } era già vuoto.
actions-emptied =
    { $n ->
        [one] { $n } messaggio eliminato definitivamente da { $name }.
       *[other] { $n } messaggi eliminati definitivamente da { $name }.
    }
# Shown with the error that stopped it.
actions-empty-failed = { $name } non è stato svuotato
# { $email } is another account's address.
actions-empty-other-account = Per svuotare { $name } in { $email }, apri quell’account e svuotalo lì una volta.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Spam
actions-bin-trash = Cestino

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] { $n } conversazione eliminata definitivamente.
       *[other] { $n } conversazioni eliminate definitivamente.
    }
# { $email } is another account's address.
actions-delete-other-account = Per eliminare definitivamente da { $email }, apri quell’account ed elimina lì una volta.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = { $n } eliminate
actions-removed-many-trash = { $n } spostate nel Cestino
actions-removed-many-inbox = { $n } spostate in Posta in arrivo
actions-removed-many-spam = { $n } segnalate come spam
actions-removed-many-restored = { $n } ripristinate
actions-removed-many-done = { $n } segnate come fatte

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Bozza eliminata
actions-removed-trash = Spostata nel Cestino
actions-removed-inbox = Spostata in Posta in arrivo
actions-removed-spam = Segnalata come spam
actions-removed-restored = Ripristinata
actions-removed-done = Segnata come fatta

# The times offered when snoozing.
actions-snooze-later-today = Più tardi oggi
actions-snooze-in-three-hours = Tra tre ore
actions-snooze-tomorrow-morning = Domattina
actions-snooze-this-weekend = Questo fine settimana
actions-snooze-next-week = Settimana prossima
actions-snooze-no-reply-three-days = Ricordamelo se nessuno risponde in 3 giorni
actions-snooze-no-reply-week = Ricordamelo se nessuno risponde in una settimana

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Se nessuno risponde, te la riporto { $when }
actions-snoozed-until = Posticipata fino a { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] Non è stato possibile modificare «{ $subject }», che è di nuovo nell’elenco: { $error }
       *[no] Non è stato possibile modificare «{ $subject }»: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Ancora nessuna risposta
actions-woke-back = Di nuovo qui
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Questo account non è connesso in questo momento.
actions-not-in-mailbox = Questa conversazione non è più nella casella aperta.

# Marking done what may be done already.
actions-marked-done = Segnata come fatta.
actions-done-already =
    { $n ->
        [one] Questa conversazione è già fatta.
       *[other] Queste conversazioni sono già fatte.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Nessuna
actions-swipe-done = Fatto
actions-swipe-snooze = Posticipa
actions-swipe-trash = Cestino
actions-swipe-read = Letto
actions-swipe-star = Speciale

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = In arrivo
actions-swipe-button-inbox-tip = Sposta in Posta in arrivo
actions-swipe-button-done = Fatto
actions-swipe-button-done-tip = Segna come fatto
actions-swipe-button-snooze = Posticipa
actions-swipe-button-snooze-tip = Posticipa
actions-swipe-button-delete = Elimina
actions-swipe-button-delete-tip = Elimina definitivamente
actions-swipe-button-trash = Cestino
actions-swipe-button-trash-tip = Sposta nel Cestino
actions-swipe-button-read = Letto
actions-swipe-button-read-tip = Segna come letto
actions-swipe-button-unread = Da leggere
actions-swipe-button-unread-tip = Segna come da leggere
actions-swipe-button-star = Speciale
actions-swipe-button-star-tip = Aggiungi a Speciali
actions-swipe-button-unstar = Togli
actions-swipe-button-unstar-tip = Rimuovi da Speciali
actions-message-deleted = Messaggio spostato nel Cestino
actions-menu-send-now = Invia ora

actions-menu-view-source = Visualizza sorgente
actions-menu-appearance = Aspetto

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Azioni della conversazione
actions-menu-mailbox-a11y = Azioni della casella
actions-menu-account-a11y = Azioni dell’account
actions-menu-label-a11y = Azioni dell’etichetta
actions-menu-image-a11y = Azioni dell’immagine
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Mese precedente
actions-snooze-next-month-a11y = Mese successivo
