# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = RECENT
search-tips = ZOEKTIPS
search-people = PERSONEN
search-conversations = GESPREKKEN
search-places = MAPPEN EN LABELS

# Empties the list of recent searches.
search-clear-recent = Wis alles
search-forget-recent = Verwijder uit recent

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Van iemand
search-tip-subject = In het onderwerp
search-tip-in = In een map of label
search-tip-attachment = Met bijlagen
search-tip-note = Met een notitie
search-tip-unread = Alleen ongelezen
search-tip-after = Vanaf een datum: 2026, 2026-03-15, maart 2026
search-tip-combine = Een woord uitsluiten, of een van beide vinden
search-tip-combine-words = -woord  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Alle resultaten voor “{ $query }”
# Tooltip on a person found.
search-person-tip = Alle e-mail met deze persoon

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = Geen resultaten voor “{ $query }”

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Bekijk het ene resultaat voor “{ $query }”
search-see-count =
    { $n ->
        [one] Bekijk { $count } resultaat voor “{ $query }”
       *[other] Bekijk alle { $count } resultaten voor “{ $query }”
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Bekijk ongeveer { $count } resultaat voor “{ $query }”
       *[other] Bekijk alle circa { $count } resultaten voor “{ $query }”
    }
search-see-all = Bekijk alle resultaten voor “{ $query }”

search-nothing-yet = Nog niets hier. Druk op Return om alle resultaten te zien.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Alle accounts
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Alle e-mail doorzoeken
search-searching = E-mail doorzoeken
search-clear = Wis

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Navigeer
search-hint-open = Open
search-hint-account = Account
search-hint-close = Sluit
search-trash-and-spam = Prullenmand en spam
search-trash-and-spam-tip = Ook in prullenmand en spam zoeken

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = E-mail doorzoeken
search-results-a11y = Resultaten
search-count-a11y =
    { $n ->
        [one] { $n } gesprek gevonden
       *[other] { $n } gesprekken gevonden
    }
