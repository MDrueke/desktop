# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = NYLIGE
search-tips = SØKETIPS
search-people = PERSONER
search-conversations = SAMTALER
search-places = MAPPER OG ETIKETTER

# Empties the list of recent searches.
search-clear-recent = Fjern alle
search-forget-recent = Fjern fra nylige

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Fra noen
search-tip-subject = I emnet
search-tip-in = I en mappe eller etikett
search-tip-attachment = Med vedlegg
search-tip-note = Med notat
search-tip-unread = Bare uleste
search-tip-after = På eller etter en dato: 2026, 2026-03-15, mars 2026
search-tip-combine = Utelat et ord, eller finn ett av dem
search-tip-combine-words = -ord  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Alle resultater for «{ $query }»
# Tooltip on a person found.
search-person-tip = All e-post utvekslet med denne personen

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = Ingen resultater for «{ $query }»

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Se det ene resultatet for «{ $query }»
search-see-count =
    { $n ->
        [one] Se { $count } resultat for «{ $query }»
       *[other] Se alle { $count } resultatene for «{ $query }»
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Se omtrent { $count } resultat for «{ $query }»
       *[other] Se alle omtrent { $count } resultater for «{ $query }»
    }
search-see-all = Se alle resultater for «{ $query }»

search-nothing-yet = Ingenting her ennå. Trykk på returtasten for å se alle resultater.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Alle kontoer
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Søk i all e-post
search-searching = Søker i e-post
search-clear = Tøm

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Naviger
search-hint-open = Åpne
search-hint-account = Konto
search-hint-close = Lukk
search-trash-and-spam = Papirkurv og søppelpost
search-trash-and-spam-tip = Søk også i papirkurv og søppelpost

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Søk i e-post
search-results-a11y = Resultater
search-count-a11y =
    { $n ->
        [one] { $n } samtale funnet
       *[other] { $n } samtaler funnet
    }
