# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = TË FUNDIT
search-tips = KËSHILLA KËRKIMI
search-people = NJERËZ
search-conversations = BISEDA
search-places = DOSJE DHE ETIKETA

# Empties the list of recent searches.
search-clear-recent = Pastroji të gjitha
search-forget-recent = Hiqe nga të fundit

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Nga dikush
search-tip-subject = Në subjekt
search-tip-in = Në një dosje ose etiketë
search-tip-attachment = Me bashkëngjitje
search-tip-note = Me shënim
search-tip-unread = Vetëm të palexuarat
search-tip-after = Nga një datë: 2026, 2026-03-15, mars 2026
search-tip-combine = Përjashtoni një fjalë, ose gjeni njërën
search-tip-combine-words = -fjalë  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Të gjitha rezultatet për “{ $query }”
# Tooltip on a person found.
search-person-tip = Gjithë posta e shkëmbyer me këtë person

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = Asnjë rezultat për “{ $query }”

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Shihni 1 rezultatin për “{ $query }”
search-see-count =
    { $n ->
        [one] Shihni { $count } rezultat për “{ $query }”
       *[other] Shihni të { $count } rezultatet për “{ $query }”
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Shihni rreth { $count } rezultat për “{ $query }”
       *[other] Shihni të gjitha, rreth { $count } rezultate, për “{ $query }”
    }
search-see-all = Shihni të gjitha rezultatet për “{ $query }”

search-nothing-yet = Asgjë këtu ende. Shtypni Enter për të parë të gjitha rezultatet.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Të gjitha llogaritë
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Kërko në gjithë postën
search-searching = Po kërkohet në postë
search-clear = Pastro

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Lëviz
search-hint-open = Hap
search-hint-account = Llogaria
search-hint-close = Mbyll
search-trash-and-spam = Koshi dhe spami
search-trash-and-spam-tip = Kërko edhe te koshi dhe spami

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Kërko në postë
search-results-a11y = Rezultate
search-count-a11y =
    { $n ->
        [one] U gjet { $n } bisedë
       *[other] U gjetën { $n } biseda
    }
