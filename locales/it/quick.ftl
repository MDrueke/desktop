## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } conversazione
       *[other] { $n } conversazioni
    }
# Everything was as the action would set it.
quick-nothing = { $name }: niente da cambiare.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } è rimasta com’era: { $why }.
       *[other] { $n } sono rimaste com’erano: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
        [one] { $accounts } non ha la cartella «{ $folder }»
       *[other] { $accounts } non hanno la cartella «{ $folder }»
    }
quick-no-tag =
    { $count ->
        [one] { $accounts } non ha l’etichetta «{ $tag }»
       *[other] { $accounts } non hanno l’etichetta «{ $tag }»
    }
quick-not-connected =
    { $count ->
        [one] { $accounts } non è connesso
       *[other] { $accounts } non sono connessi
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] le cartelle di { $accounts } non sono ancora note, apri l’account una volta
       *[other] le cartelle di { $accounts } non sono ancora note, apri ogni account una volta
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = in Bozze, Spam o Cestino
# Reminders are kept with the mail on this computer.
quick-no-reminders = la posta conservata su questo { -device } non si può aprire, quindi niente le farebbe tornare
# Several account names.
quick-two = { $one } e { $two }
quick-more = { $one }, { $two } e altri { $n }

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Nuova
quick-edit = Modifica
quick-delete = Elimina
quick-delete-question = Eliminare «{ $name }»?
# The page's title.
quick-title-new = Nuova azione rapida
quick-title-edit = Modifica azione rapida
quick-name = Nome
# An example of a name.
quick-name-placeholder = Newsletter
quick-key = Tasto
quick-key-detail = Agisce sulla conversazione aperta o su quelle selezionate.
quick-key-clear = Rimuovi il tasto
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } è già usato da: { $names }. Salvando passa a questa azione.
# The heading over the steps below.
quick-steps = Passaggi
quick-step-read = Letto o da leggere
quick-step-star = Speciali
quick-step-add-tags = Aggiungi etichette
quick-step-remove-tags = Rimuovi etichette
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Ricordamelo
quick-no-reminder = Nessun promemoria
quick-remind-detail = Lascia la posta in arrivo e torna in quel momento.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Posticipa: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Poi
# A step's options; the first leaves the conversation as it is.
quick-as-is = Lascia com’è
quick-mark-read = Segna come letto
quick-mark-unread = Segna come da leggere
quick-star-on = Aggiungi a Speciali
quick-star-off = Rimuovi da Speciali
quick-choose-tag = Scegli un’etichetta…
quick-no-tags = Ancora nessuna etichetta
quick-all-tags = Nessun’altra etichetta
# The ✕ on a tag in the list.
quick-tag-off = Togli «{ $tag }» dall’elenco
quick-then-stay = Lasciala dov’è
quick-then-archive = Archivia
quick-then-move = Sposta
quick-folder = Cartella
quick-folder-detail = Cercata per nome nell’account di ogni conversazione.
quick-choose-folder = Scegli cartella…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Ora in nessun account: { $names }
quick-save = Salva
quick-needs = Servono un nome e almeno un passaggio.
# Its steps in a line, under its name.
quick-sum-add = Aggiungi { $tags }
quick-sum-remove = Rimuovi { $tags }
quick-sum-move = Sposta in { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Altre in Impostazioni › Scorciatoie
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Modifica azioni rapide…

quick-step-copy = Copia anche in
quick-copy-detail = Una seconda copia, ovunque vada la conversazione.
quick-no-copy = Nessuna copia
quick-sum-copy = Copia in { $folder }
quick-one-folder = su { $accounts } un’email può stare in una sola cartella, quindi una copia la sposterebbe
quick-step-save = Salva gli allegati in
quick-save-detail = Prima di tutto; Annulla lascia lì i file.
quick-save-off = Non salvare
quick-save-gone = Al momento non è su questo computer: { $folder }
quick-sum-save = Salva gli allegati in { $folder }
quick-saving = { $name }: salvataggio degli allegati…
quick-saved = File salvati in { $folder }: { $n }. Annulla li lascia lì.
quick-saved-before = Gli allegati sono già in { $folder }.
quick-no-files = Nessun allegato da salvare.
quick-saved-only = Nel frattempo l’elenco è cambiato, quindi gli altri passaggi non sono stati eseguiti.
quick-no-save-folder = la cartella “{ $folder }” non è raggiungibile
quick-not-saved = impossibile salvare “{ $file }” ({ $error })
quick-not-read = impossibile leggere gli allegati ({ $error })
quick-locked = cifrato, non si può aprire qui
