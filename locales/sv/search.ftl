# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = SENASTE
search-tips = SÖKTIPS
search-people = PERSONER
search-conversations = KONVERSATIONER
search-places = MAPPAR OCH ETIKETTER

# Empties the list of recent searches.
search-clear-recent = Rensa alla
search-forget-recent = Ta bort från senaste

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Från någon
search-tip-subject = I ämnet
search-tip-in = I en mapp eller etikett
search-tip-attachment = Med bilagor
search-tip-note = Med anteckning
search-tip-unread = Bara olästa
search-tip-after = Från ett datum: 2026, 2026-03-15, mars 2026
search-tip-combine = Uteslut ett ord, eller hitta något av dem
search-tip-combine-words = -ord  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Alla resultat för ”{ $query }”
# Tooltip on a person found.
search-person-tip = All e-post som ni har skickat till varandra

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = Inga resultat för ”{ $query }”

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Visa det enda resultatet för ”{ $query }”
search-see-count =
    { $n ->
        [one] Visa { $count } resultat för ”{ $query }”
       *[other] Visa alla { $count } resultat för ”{ $query }”
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Visa cirka { $count } resultat för ”{ $query }”
       *[other] Visa alla cirka { $count } resultat för ”{ $query }”
    }
search-see-all = Visa alla resultat för ”{ $query }”

search-nothing-yet = Inget här än. Tryck på returtangenten för att se alla resultat.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Alla konton
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Sök i all e-post
search-searching = Söker i e-post
search-clear = Rensa

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Navigera
search-hint-open = Öppna
search-hint-account = Konto
search-hint-close = Stäng
search-trash-and-spam = Papperskorg och skräppost
search-trash-and-spam-tip = Sök även i papperskorgen och skräpposten

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Sök i e-post
search-results-a11y = Resultat
search-count-a11y =
    { $n ->
        [one] { $n } konversation hittades
       *[other] { $n } konversationer hittades
    }
