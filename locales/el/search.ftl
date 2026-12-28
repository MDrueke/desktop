# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = ΠΡΟΣΦΑΤΑ
search-tips = ΣΥΜΒΟΥΛΕΣ ΑΝΑΖΗΤΗΣΗΣ
search-people = ΑΤΟΜΑ
search-conversations = ΣΥΖΗΤΗΣΕΙΣ
search-places = ΦΑΚΕΛΟΙ ΚΑΙ ΕΤΙΚΕΤΕΣ

# Empties the list of recent searches.
search-clear-recent = Απαλοιφή όλων
search-forget-recent = Αφαίρεση από τα πρόσφατα

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Από κάποιον
search-tip-subject = Στο θέμα
search-tip-in = Σε φάκελο ή ετικέτα
search-tip-attachment = Με συνημμένα
search-tip-note = Με σημείωση
search-tip-unread = Μόνο μη αναγνωσμένα
search-tip-after = Από μια ημερομηνία: 2026, 2026-03-15, Μάρτιος 2026
search-tip-combine = Εξαίρεση λέξης ή εύρεση ενός από τα δύο
search-tip-combine-words = -λέξη  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Όλα τα αποτελέσματα για «{ $query }»
# Tooltip on a person found.
search-person-tip = Όλα τα μηνύματα που έχετε ανταλλάξει μαζί του

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = Κανένα αποτέλεσμα για «{ $query }»

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Δείτε το 1 αποτέλεσμα για «{ $query }»
search-see-count =
    { $n ->
        [one] Δείτε { $count } αποτέλεσμα για «{ $query }»
       *[other] Δείτε και τα { $count } αποτελέσματα για «{ $query }»
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Δείτε περίπου { $count } αποτέλεσμα για «{ $query }»
       *[other] Δείτε και τα περίπου { $count } αποτελέσματα για «{ $query }»
    }
search-see-all = Δείτε όλα τα αποτελέσματα για «{ $query }»

search-nothing-yet = Τίποτα εδώ ακόμη. Πατήστε Return για να δείτε όλα τα αποτελέσματα.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Όλοι οι λογαριασμοί
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Αναζήτηση σε όλη την αλληλογραφία
search-searching = Αναζήτηση στην αλληλογραφία
search-clear = Απαλοιφή

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Πλοήγηση
search-hint-open = Άνοιγμα
search-hint-account = Λογαριασμός
search-hint-close = Κλείσιμο
search-trash-and-spam = Κάδος και ανεπιθύμητα
search-trash-and-spam-tip = Αναζήτηση και στον κάδο και στα ανεπιθύμητα

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Αναζήτηση αλληλογραφίας
search-results-a11y = Αποτελέσματα
search-count-a11y =
    { $n ->
        [one] Βρέθηκε { $n } συζήτηση
       *[other] Βρέθηκαν { $n } συζητήσεις
    }
