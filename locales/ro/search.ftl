# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = RECENTE
search-tips = SFATURI DE CĂUTARE
search-people = PERSOANE
search-conversations = CONVERSAȚII
search-places = DOSARE ȘI ETICHETE

# Empties the list of recent searches.
search-clear-recent = Șterge tot
search-forget-recent = Elimină din recente

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = De la cineva
search-tip-subject = În subiect
search-tip-in = Într-un dosar sau o etichetă
search-tip-attachment = Cu atașamente
search-tip-note = Cu o notă
search-tip-unread = Doar necitite
search-tip-after = De la o dată: 2026, 2026-03-15, martie 2026
search-tip-combine = Excludeți un cuvânt sau găsiți oricare
search-tip-combine-words = -cuvânt  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Toate rezultatele pentru „{ $query }”
# Tooltip on a person found.
search-person-tip = Toate e-mailurile schimbate cu această persoană

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = Niciun rezultat pentru „{ $query }”

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Vedeți rezultatul pentru „{ $query }”
search-see-count =
    { $n ->
        [one] Vedeți { $count } rezultat pentru „{ $query }”
        [few] Vedeți toate cele { $count } rezultate pentru „{ $query }”
       *[other] Vedeți toate cele { $count } de rezultate pentru „{ $query }”
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Vedeți cele aproximativ { $count } rezultat pentru „{ $query }”
        [few] Vedeți cele aproximativ { $count } rezultate pentru „{ $query }”
       *[other] Vedeți cele aproximativ { $count } de rezultate pentru „{ $query }”
    }
search-see-all = Vedeți toate rezultatele pentru „{ $query }”

search-nothing-yet = Încă nimic aici. Apăsați Enter pentru a vedea toate rezultatele.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Toate conturile
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Căutați în toate mesajele
search-searching = Se caută în e-mailuri
search-clear = Șterge

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Navigare
search-hint-open = Deschide
search-hint-account = Cont
search-hint-close = Închide
search-trash-and-spam = Coș și spam
search-trash-and-spam-tip = Caută și în coș și în spam

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Căutați în mesaje
search-results-a11y = Rezultate
search-count-a11y =
    { $n ->
        [one] { $n } conversație găsită
        [few] { $n } conversații găsite
       *[other] { $n } de conversații găsite
    }
