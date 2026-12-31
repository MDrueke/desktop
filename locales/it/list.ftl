# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Tutte le { $n } selezionate
# Some threads are picked; { $n } is how many.
list-selected = { $n } selezionate
list-select-all = Seleziona tutto
list-clear-selection = Deseleziona
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Selezionata la prima { $count } conversazione.
       *[other] Selezionate le prime { $count } conversazioni.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } conversazione selezionata
       *[other] { $n } conversazioni selezionate
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Segna come fatto
list-move-to-inbox = Sposta in Posta in arrivo
list-read-or-unread = Letto o da leggere
list-star = Speciale
list-label = Etichetta
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Ricevuto
list-move-to = Sposta in
list-snooze = Posticipa
list-spam = Spam
list-trash = Cestino
list-select = Seleziona
list-deselect = Deseleziona
list-saving-to-drafts = Salvataggio in Bozze
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Salvato in locale, in attesa di sincronizzazione
list-scheduled-to-send = Invio programmato
list-remind-if-no-reply = Ricordamelo se nessuno risponde in 3 giorni

## Pull to refresh

list-pull-to-refresh = Trascina per aggiornare
list-release-to-refresh = Rilascia per aggiornare
list-checking-for-mail = Controllo della posta…
# Shown when a refresh has finished.
list-pull-done = Fatto

## The list's header

# Filter: every thread.
list-filter-all = Tutti
# Filter: unread threads only.
list-filter-unread = Da leggere
list-filter-needs-reply = Da rispondere
list-compose = Scrivi
list-new-message = Nuovo messaggio

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Niente da leggere in { $mailbox }
list-empty-unread-line = Ciò che hai letto è ancora qui.
list-empty-search-title = Nessun risultato
# { $query } is what was searched for.
list-empty-search-line = Nessun risultato per «{ $query }».
list-search-for = Risultati per “{ $query }”
list-create-filter = Crea filtro
list-search-count =
    { $n ->
        [one] { $count } risultato
       *[other] { $count } risultati
    }
list-search-about =
    { $n ->
        [one] Circa { $count } risultato
       *[other] Circa { $count } risultati
    }
list-empty-unlisted-title = Non è ancora tutto qui
list-empty-unlisted-line = Non è stato possibile controllare il resto. Ricarica per riprovare.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Niente in { $mailbox }
list-empty-snoozed-line = Premi H su una conversazione per metterla da parte fino a più tardi.
new-senders-show-all = Mostra tutto ({ $n })
list-empty-screener-title = Nessuno in attesa
list-empty-screener-line = La posta di chi non conosci aspetta qui la tua risposta.
list-empty-scheduled-line = I messaggi che invii più tardi aspettano qui finché non partono.
list-empty-reminders-line = Premi H e scegli «Ricordamelo se nessuno risponde» per sapere quando nessuno risponde.
list-empty-line = Le conversazioni appariranno qui.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Niente da leggere.
        [one] { $count } conversazione da leggere.
       *[other] { $count } conversazioni da leggere.
    }
list-idle-drafts-line = I messaggi che hai iniziato aspettano qui finché non li invii.
# Beside the J and K keys: they move through the list.
list-idle-move = Scorri
# Beside the Return key: it opens the conversation.
list-idle-open = Apri

## Inbox Zero

list-inbox-zero = Inbox zero.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Premi
list-undo-after = per annullare
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Programmati
list-mailbox-trash = Cestino
list-mailbox-spam = Spam
list-mailbox-inbox = Posta in arrivo
list-mailbox-drafts = Bozze
list-mailbox-sent = Inviati
list-mailbox-done = Fatti

## The list's sections

list-section-senders = NUOVI MITTENTI
list-section-starred = SPECIALI
list-section-rest = TUTTO IL RESTO

## Dragging threads

list-drag-other-account = Quelle conversazioni appartengono a un altro account, e questo non può riceverle.
list-drag-already-in-inbox = Già in Posta in arrivo.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Io

## Screen readers

list-filters-a11y = Filtro
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Da leggere
list-row-starred-a11y = Speciale
list-row-draft = Bozza
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } e { $n } altro
       *[other] { $sender } e altri { $n }
    }
list-row-snoozed-a11y = Posticipata fino a { $when }
list-row-reminder-a11y = Torna { $when } se nessuno risponde
list-row-messages-a11y =
    { $n ->
        [one] { $n } messaggio
       *[other] { $n } messaggi
    }
list-row-group-a11y = Gruppo
list-group-count-more-a11y = { $n } o più
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Torna alla posta in arrivo
list-group-done-title =
    { $n ->
        [one] Segnare { $n } conversazione come fatta?
       *[other] Segnare { $n } conversazioni come fatte?
    }
list-group-trash-title =
    { $n ->
        [one] Spostare { $n } conversazione nel Cestino?
       *[other] Spostare { $n } conversazioni nel Cestino?
    }
list-group-ask-starred =
    { $n ->
        [one] { $n } è tra gli Speciali.
       *[other] { $n } sono tra gli Speciali.
    }
list-group-ask-older = Le conversazioni più vecchie con questo mittente restano.
list-row-invite-a11y = Invito
list-row-attachments-a11y = Allegati
list-row-note-a11y = Nota: { $note }
list-loading-a11y = Caricamento della posta
list-loading-more-a11y = Caricamento di altre conversazioni

list-duplicate-also-in = Anche in { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Tutti i file
files-kind-image = Immagini
files-kind-pdf = PDF
files-kind-document = Documenti
files-kind-sheet = Fogli di calcolo
files-kind-slides = Presentazioni
files-kind-video = Video
files-kind-audio = Audio
files-kind-archive = File ZIP
files-kind-invite = Inviti
files-kind-code = Codice
files-kind-other = Altri file
files-anyone = Chiunque
files-you = Io
files-find = Trova un file
files-kinds-a11y = Tipo di file
files-senders-a11y = Inviato da
files-since = File da { $date }
files-everything = Tutti i file
files-kept = File della posta conservata di ogni account
files-keep-more = Conserva la posta più vecchia
files-downloading = La posta più vecchia è ancora in download.
files-empty = Ancora nessun file
files-empty-line = File che hai inviato e ricevuto.
files-empty-match = Nessun file corrisponde
files-show-all = Mostra tutti i file
files-save-all = Salva tutti
files-clear = Annulla
files-picked = { $n ->
    [one] 1 file scelto
   *[other] { $n } file scelti
}
files-saved = { $n ->
    [one] 1 file salvato in { $folder }.
   *[other] { $n } file salvati in { $folder }.
}
