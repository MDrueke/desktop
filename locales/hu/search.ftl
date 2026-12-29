# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = LEGUTÓBBIAK
search-tips = KERESÉSI TIPPEK
search-people = SZEMÉLYEK
search-conversations = BESZÉLGETÉSEK
search-places = MAPPÁK ÉS CÍMKÉK

# Empties the list of recent searches.
search-clear-recent = Összes törlése
search-forget-recent = Eltávolítás a legutóbbiak közül

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Valakitől
search-tip-subject = A tárgyban
search-tip-in = Mappában vagy címkében
search-tip-attachment = Melléklettel
search-tip-note = Jegyzettel
search-tip-unread = Csak olvasatlan
search-tip-after = Egy dátumtól: 2026, 2026-03-15, 2026 március
search-tip-combine = Szó kizárása, vagy bármelyik megtalálása
search-tip-combine-words = -szó  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Összes találat: „{ $query }”
# Tooltip on a person found.
search-person-tip = Minden levél, amelyet vele váltott

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = Nincs találat: „{ $query }”

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Az 1 találat megtekintése: „{ $query }”
search-see-count =
    { $n ->
        [one] Mind a(z) { $count } találat megtekintése: „{ $query }”
       *[other] Mind a(z) { $count } találat megtekintése: „{ $query }”
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Mind a kb. { $count } találat megtekintése: „{ $query }”
       *[other] Mind a kb. { $count } találat megtekintése: „{ $query }”
    }
search-see-all = Összes találat megtekintése: „{ $query }”

search-nothing-yet = Még nincs itt semmi. Nyomja meg az Entert az összes találathoz.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Összes fiók
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Keresés minden levélben
search-searching = Keresés a levelekben
search-clear = Törlés

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Navigálás
search-hint-open = Megnyitás
search-hint-account = Fiók
search-hint-close = Bezárás
search-trash-and-spam = Kuka és spam
search-trash-and-spam-tip = Keresés a kukában és a spamben is

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Keresés a levelekben
search-results-a11y = Találatok
search-count-a11y =
    { $n ->
        [one] { $n } beszélgetés található
       *[other] { $n } beszélgetés található
    }
