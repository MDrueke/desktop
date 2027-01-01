# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Informazioni su Nimbra
menu-app-check-for-updates = Verifica aggiornamenti…
menu-app-settings = Impostazioni…
menu-app-hide-nimbra = Nascondi Nimbra
menu-app-hide-others = Nascondi altre
menu-app-show-all = Mostra tutte
menu-app-quit-nimbra = Esci da Nimbra

menu-file = Archivio
menu-file-new-message = Nuovo messaggio
menu-file-check-for-mail = Controlla posta
menu-file-print-conversation = Stampa conversazione…
menu-file-print-this-message = Stampa questo messaggio…
menu-file-close-window = Chiudi finestra

menu-edit = Modifica
menu-edit-cut = Taglia
menu-edit-copy = Copia
menu-edit-paste = Incolla
menu-edit-select-all = Seleziona tutto
menu-edit-find-mail = Cerca nella posta
menu-edit-command-palette = Tavolozza comandi…

menu-view = Vista
menu-view-show-or-hide-sidebar = Mostra o nascondi barra laterale
menu-view-show-or-hide-list = Mostra o nascondi elenco
menu-view-original-formatting-or-reader = Formattazione originale o vista lettura
menu-view-default-text-size = Dimensioni testo predefinite
menu-view-bigger-text = Testo più grande
menu-view-smaller-text = Testo più piccolo
menu-view-actual-size = Dimensioni reali
menu-view-zoom-in = Ingrandisci
menu-view-zoom-out = Riduci

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Aspetto
menu-appearance-system = Sistema
menu-appearance-light = Chiaro
menu-appearance-dark = Scuro
menu-appearance-switch-light-and-dark = Alterna chiaro e scuro

menu-message = Messaggio
menu-message-reply = Rispondi
menu-message-reply-all = Rispondi a tutti
menu-message-forward = Inoltra
menu-message-forward-as-attachment = Inoltra come allegato
menu-message-mark-done = Segna come fatto
menu-message-mark-read-or-unread = Segna come letto o da leggere
menu-message-star = Speciale
menu-message-snooze = Posticipa…
menu-message-move-to = Sposta in…
menu-message-move-to-trash = Sposta nel Cestino
menu-message-report-spam = Segnala come spam
menu-message-undo = Annulla

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Finestra
menu-window-minimize = Contrai
menu-window-close-window = Chiudi finestra

menu-window-button-minimize = Minimizza
menu-window-button-maximize = Massimizza
menu-window-button-restore = Ripristina

menu-help = Aiuto
menu-help-report-a-problem = Segnala un problema…
menu-help-keyboard-shortcuts = Scorciatoie da tastiera
menu-help-release-notes = Note di rilascio
menu-help-diagnostics = Diagnostica…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Nuovo messaggio
menu-dock-inbox = Posta in arrivo
menu-dock-starred = Speciali
menu-dock-snoozed = Posticipati
menu-dock-drafts = Bozze
menu-dock-sent = Inviati

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Scrivi un comando, una casella o parole da cercare
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Cartella o etichetta
        [one] Cartella o etichetta
       *[other] Cartella o etichetta per { $n } conversazioni
    }
palette-move-to = Sposta in…
palette-hide-images = Nascondi le immagini nella vista lettura
palette-show-images = Mostra le immagini nella vista lettura
palette-snooze = Posticipa…
palette-all-inboxes = Tutta la posta in arrivo
# Beside an account's row, dimmed.
palette-account = Account
# The last row while typing; $words is what was typed.
palette-search-mail = Cerca «{ $words }» nella posta
palette-inbox = Posta in arrivo
palette-spam = Spam
palette-new-folder = Nuova cartella…
palette-new-label = Nuova etichetta…
# Group headings, shown in capitals.
palette-head-conversation = Questa conversazione
palette-head-commands = Comandi
palette-head-go-to = Vai a
palette-head-mail = Posta
palette-head-recent = Recenti
palette-head-move-to = Sposta in
palette-head-everywhere = Ovunque
# The badge before the field in Move to.
palette-move-to-badge = Sposta in
palette-nowhere = Non c’è ancora un posto dove spostarla.
palette-no-matches = Nessun risultato
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Sposta
palette-enter-open = Apri
palette-enter-search = Cerca
palette-enter-run = Esegui
palette-hint-navigate = Naviga
palette-hint-commands = Comandi
palette-hint-close = Chiudi
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = Cambia scorciatoia
palette-hint-remove = Rimuovi scorciatoia

menu-message-view-source = Visualizza sorgente
palette-view-source = Visualizza sorgente
palette-copy-source = Copia sorgente

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = Tavolozza comandi
palette-results-a11y = Risultati
palette-count-a11y =
    { $n ->
        [one] { $n } risultato
       *[other] { $n } risultati
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = Spostamento in { $folder } di { $account }…
palette-across-moved = Spostata in { $folder } di { $account }. Annulla ripristina solo l’originale.
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
        [one] Copiata in { $folder } di { $account }. Nel frattempo qualcosa è cambiato, quindi l’originale non è stato spostato.
       *[other] Copiate in { $folder } di { $account }. { $n } sono cambiate nel frattempo, quindi i loro originali non sono stati spostati.
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = Spostata in { $folder } di { $account }. L’originale è nel Cestino.
palette-across-failed = Non spostata in { $account }, l’originale è invariato: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = Alcuni dei suoi messaggi sono già in { $account }.
palette-across-not-connected = { $account } non è connesso.
palette-across-copy-badge = Copia in
palette-across-copy-placeholder =
    { $n ->
        [0] Cartella di un altro account per una copia
        [one] Cartella di un altro account per una copia
       *[other] Cartella di un altro account per copiare { $n } conversazioni
    }
palette-across-enter-copy = Copia
palette-across-copying = Copia in { $folder } di { $account }…
palette-across-copy-done = Copiata in { $folder } di { $account }. L’originale resta dov’è.
palette-across-copy-failed = Non copiata in { $account }: { $why }
palette-across-into-placeholder = Cartella in { $account }
palette-across-menu-account = In { $account }…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = Questa conversazione ha una bozza non inviata. Inviala o eliminala prima, oppure copia la conversazione.
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = Questa conversazione non ha messaggi da spostare o copiare.
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
        [one] Una è in { $account }, le altre restano com’erano: { $why }
       *[other] { $n } sono in { $account }, le altre restano com’erano: { $why }
    }
