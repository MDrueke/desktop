# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = RECENTI
search-tips = SUGGERIMENTI DI RICERCA
search-people = PERSONE
search-conversations = CONVERSAZIONI
search-places = CARTELLE ED ETICHETTE

# Empties the list of recent searches.
search-clear-recent = Cancella tutto
search-forget-recent = Rimuovi dalle recenti

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Da qualcuno
search-tip-subject = Nell’oggetto
search-tip-in = In una cartella o etichetta
search-tip-attachment = Con allegati
search-tip-note = Con una nota
search-tip-unread = Solo da leggere
search-tip-after = Da una data: 2026, 2026-03-15, marzo 2026
search-tip-combine = Escludere una parola, o trovare l’una o l’altra
search-tip-combine-words = -parola  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Tutti i risultati per «{ $query }»
# Tooltip on a person found.
search-person-tip = Tutta la posta scambiata con questa persona

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = Nessun risultato per «{ $query }»

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Vedi l’unico risultato per «{ $query }»
search-see-count =
    { $n ->
        [one] Vedi { $count } risultato per «{ $query }»
       *[other] Vedi tutti i { $count } risultati per «{ $query }»
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Vedi circa { $count } risultato per «{ $query }»
       *[other] Vedi tutti i circa { $count } risultati per «{ $query }»
    }
search-see-all = Vedi tutti i risultati per «{ $query }»

search-nothing-yet = Ancora niente qui. Premi Invio per vedere tutti i risultati.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Tutti gli account
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Cerca in tutta la posta
search-searching = Ricerca nella posta
search-clear = Cancella

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Naviga
search-hint-open = Apri
search-hint-account = Account
search-hint-close = Chiudi
search-trash-and-spam = Cestino e spam
search-trash-and-spam-tip = Cerca anche nel cestino e nello spam

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Cerca nella posta
search-results-a11y = Risultati
search-count-a11y =
    { $n ->
        [one] { $n } conversazione trovata
       *[other] { $n } conversazioni trovate
    }
