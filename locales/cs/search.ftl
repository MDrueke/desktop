# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = NEDÁVNÉ
search-tips = TIPY K HLEDÁNÍ
search-people = LIDÉ
search-conversations = KONVERZACE
search-places = SLOŽKY A ŠTÍTKY

# Empties the list of recent searches.
search-clear-recent = Vymazat vše
search-forget-recent = Odebrat z nedávných

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Od určité osoby
search-tip-subject = V předmětu
search-tip-in = Ve složce nebo štítku
search-tip-attachment = S přílohami
search-tip-note = S poznámkou
search-tip-unread = Jen nepřečtené
search-tip-after = Od data: 2026, 2026-03-15, březen 2026
search-tip-combine = Vynechat slovo, nebo najít jedno z nich
search-tip-combine-words = -slovo  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Všechny výsledky pro „{ $query }“
# Tooltip on a person found.
search-person-tip = Veškerá pošta s touto osobou

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = Žádné výsledky pro „{ $query }“

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Zobrazit 1 výsledek pro „{ $query }“
search-see-count =
    { $n ->
        [one] Zobrazit { $count } výsledek pro „{ $query }“
        [few] Zobrazit všechny { $count } výsledky pro „{ $query }“
        [many] Zobrazit všech { $count } výsledku pro „{ $query }“
       *[other] Zobrazit všech { $count } výsledků pro „{ $query }“
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Zobrazit přibližně { $count } výsledek pro „{ $query }“
        [few] Zobrazit přibližně { $count } výsledky pro „{ $query }“
        [many] Zobrazit přibližně { $count } výsledku pro „{ $query }“
       *[other] Zobrazit přibližně { $count } výsledků pro „{ $query }“
    }
search-see-all = Zobrazit všechny výsledky pro „{ $query }“

search-nothing-yet = Zatím tu nic není. Stiskni Enter a zobraz všechny výsledky.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Všechny účty
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Prohledat všechnu poštu
search-searching = Prohledávání pošty
search-clear = Vymazat

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Pohyb
search-hint-open = Otevřít
search-hint-account = Účet
search-hint-close = Zavřít
search-trash-and-spam = Koš a spam
search-trash-and-spam-tip = Hledat i v koši a ve spamu

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Hledat v poště
search-results-a11y = Výsledky
search-count-a11y =
    { $n ->
        [one] Nalezena { $n } konverzace
        [few] Nalezeny { $n } konverzace
        [many] Nalezeno { $n } konverzace
       *[other] Nalezeno { $n } konverzací
    }
