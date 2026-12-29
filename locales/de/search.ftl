# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = ZULETZT
search-tips = SUCHTIPPS
search-people = PERSONEN
search-conversations = KONVERSATIONEN
search-places = ORDNER UND LABELS

# Empties the list of recent searches.
search-clear-recent = Alle löschen
search-forget-recent = Aus Verlauf entfernen

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Von jemandem
search-tip-subject = Im Betreff
search-tip-in = In einem Ordner oder Label
search-tip-attachment = Mit Anhängen
search-tip-note = Mit Notiz
search-tip-unread = Nur ungelesene
search-tip-after = Ab einem Datum: 2026, 2026-03-15, März 2026
search-tip-combine = Ein Wort ausschließen oder eines von beiden finden
search-tip-combine-words = -Wort  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Alle Ergebnisse für „{ $query }“
# Tooltip on a person found.
search-person-tip = Alle E-Mails mit dieser Person

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = Keine Ergebnisse für „{ $query }“

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Das eine Ergebnis für „{ $query }“ zeigen
search-see-count =
    { $n ->
        [one] { $count } Ergebnis für „{ $query }“ zeigen
       *[other] Alle { $count } Ergebnisse für „{ $query }“ zeigen
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Etwa { $count } Ergebnis für „{ $query }“ zeigen
       *[other] Alle etwa { $count } Ergebnisse für „{ $query }“ zeigen
    }
search-see-all = Alle Ergebnisse für „{ $query }“ zeigen

search-nothing-yet = Noch nichts hier. Drück die Eingabetaste, um alle Ergebnisse zu sehen.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Alle Konten
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Alle E-Mails durchsuchen
search-searching = Durchsucht E-Mails
search-clear = Löschen

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Navigieren
search-hint-open = Öffnen
search-hint-account = Konto
search-hint-close = Schließen
search-trash-and-spam = Papierkorb und Spam
search-trash-and-spam-tip = Auch Papierkorb und Spam durchsuchen

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = E-Mails durchsuchen
search-results-a11y = Ergebnisse
search-count-a11y =
    { $n ->
        [one] { $n } Konversation gefunden
       *[other] { $n } Konversationen gefunden
    }
