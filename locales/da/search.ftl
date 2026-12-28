# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = SENESTE
search-tips = SØGETIPS
search-people = PERSONER
search-conversations = SAMTALER
search-places = MAPPER OG ETIKETTER

# Empties the list of recent searches.
search-clear-recent = Ryd alle
search-forget-recent = Fjern fra seneste

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Fra en person
search-tip-subject = I emnet
search-tip-in = I en mappe eller etiket
search-tip-attachment = Med bilag
search-tip-note = Med en note
search-tip-unread = Kun ulæste
search-tip-after = På eller efter en dato: 2026, 2026-03-15, marts 2026
search-tip-combine = Udelad et ord, eller find et af dem
search-tip-combine-words = -ord  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Alle resultater for “{ $query }”
# Tooltip on a person found.
search-person-tip = Al mail udvekslet med personen

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = Ingen resultater for “{ $query }”

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Se det ene resultat for “{ $query }”
search-see-count =
    { $n ->
        [one] Se alle { $count } resultat for “{ $query }”
       *[other] Se alle { $count } resultater for “{ $query }”
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Se alle cirka { $count } resultat for “{ $query }”
       *[other] Se alle cirka { $count } resultater for “{ $query }”
    }
search-see-all = Se alle resultater for “{ $query }”

search-nothing-yet = Intet her endnu. Tryk på Retur for at se alle resultater.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Alle konti
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Søg i al post
search-searching = Søger i mail
search-clear = Ryd

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Naviger
search-hint-open = Åbn
search-hint-account = Konto
search-hint-close = Luk
search-trash-and-spam = Papirkurv og spam
search-trash-and-spam-tip = Søg også i papirkurv og spam

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Søg i post
search-results-a11y = Resultater
search-count-a11y =
    { $n ->
        [one] { $n } samtale fundet
       *[other] { $n } samtaler fundet
    }
