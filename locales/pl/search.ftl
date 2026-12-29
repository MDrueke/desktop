# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = OSTATNIE
search-tips = WSKAZÓWKI
search-people = OSOBY
search-conversations = WĄTKI
search-places = FOLDERY I ETYKIETY

# Empties the list of recent searches.
search-clear-recent = Wyczyść wszystko
search-forget-recent = Usuń z ostatnich

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Od kogoś
search-tip-subject = W temacie
search-tip-in = W folderze lub etykiecie
search-tip-attachment = Z załącznikami
search-tip-note = Z notatką
search-tip-unread = Tylko nieprzeczytane
search-tip-after = Od daty: 2026, 2026-03-15, marzec 2026
search-tip-combine = Pomiń słowo albo znajdź jedno z nich
search-tip-combine-words = -słowo  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Wszystkie wyniki dla „{ $query }”
# Tooltip on a person found.
search-person-tip = Cała korespondencja z tą osobą

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = Brak wyników dla „{ $query }”

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Zobacz 1 wynik dla „{ $query }”
search-see-count =
    { $n ->
        [one] Zobacz { $count } wynik dla „{ $query }”
        [few] Zobacz wszystkie { $count } wyniki dla „{ $query }”
        [many] Zobacz wszystkie { $count } wyników dla „{ $query }”
       *[other] Zobacz wszystkie { $count } wyniku dla „{ $query }”
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Zobacz około { $count } wyniku dla „{ $query }”
        [few] Zobacz około { $count } wyników dla „{ $query }”
        [many] Zobacz około { $count } wyników dla „{ $query }”
       *[other] Zobacz około { $count } wyniku dla „{ $query }”
    }
search-see-all = Zobacz wszystkie wyniki dla „{ $query }”

search-nothing-yet = Na razie nic tu nie ma. Naciśnij { $os ->
        [macos] Return
       *[other] Enter
    }, aby zobaczyć wszystkie wyniki.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Wszystkie konta
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Przeszukaj całą pocztę
search-searching = Przeszukiwanie poczty
search-clear = Wyczyść

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Nawigacja
search-hint-open = Otwórz
search-hint-account = Konto
search-hint-close = Zamknij
search-trash-and-spam = Kosz i spam
search-trash-and-spam-tip = Szukaj także w koszu i spamie

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Przeszukaj pocztę
search-results-a11y = Wyniki
search-count-a11y =
    { $n ->
        [one] Znaleziono { $n } wątek
        [few] Znaleziono { $n } wątki
        [many] Znaleziono { $n } wątków
       *[other] Znaleziono { $n } wątku
    }
