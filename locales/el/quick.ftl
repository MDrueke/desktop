## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } συζήτηση
       *[other] { $n } συζητήσεις
    }
# Everything was as the action would set it.
quick-nothing = { $name }: δεν υπάρχει κάτι να αλλάξει.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } έμεινε όπως ήταν: { $why }.
       *[other] { $n } έμειναν όπως ήταν: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
        [one] ο λογαριασμός { $accounts } δεν έχει φάκελο «{ $folder }»
       *[other] οι λογαριασμοί { $accounts } δεν έχουν φάκελο «{ $folder }»
    }
quick-no-tag =
    { $count ->
        [one] ο λογαριασμός { $accounts } δεν έχει ετικέτα «{ $tag }»
       *[other] οι λογαριασμοί { $accounts } δεν έχουν ετικέτα «{ $tag }»
    }
quick-not-connected =
    { $count ->
        [one] ο λογαριασμός { $accounts } δεν είναι συνδεδεμένος
       *[other] οι λογαριασμοί { $accounts } δεν είναι συνδεδεμένοι
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] οι φάκελοι του λογαριασμού { $accounts } δεν είναι ακόμη γνωστοί, ανοίξτε τον μία φορά
       *[other] οι φάκελοι των λογαριασμών { $accounts } δεν είναι ακόμη γνωστοί, ανοίξτε τον καθένα μία φορά
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = στα Πρόχειρα, στα Ανεπιθύμητα ή στον Κάδο
# Reminders are kept with the mail on this computer.
quick-no-reminders = τα μηνύματα που φυλάσσονται σε αυτόν τον { -device } δεν ανοίγουν, οπότε τίποτα δεν θα τα έφερνε πίσω
# Several account names.
quick-two = { $one } και { $two }
quick-more = { $one }, { $two } και { $n } ακόμη

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Νέα
quick-edit = Επεξεργασία
quick-delete = Διαγραφή
quick-delete-question = Διαγραφή «{ $name }»;
# The page's title.
quick-title-new = Νέα γρήγορη ενέργεια
quick-title-edit = Επεξεργασία γρήγορης ενέργειας
quick-name = Όνομα
# An example of a name.
quick-name-placeholder = Ενημερωτικά δελτία
quick-key = Πλήκτρο
quick-key-detail = Εφαρμόζεται στην ανοιχτή συζήτηση ή στις επιλεγμένες.
quick-key-clear = Αφαίρεση του πλήκτρου
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = Το { $key } χρησιμοποιείται από: { $names }. Με την αποθήκευση περνά σε αυτή την ενέργεια.
# The heading over the steps below.
quick-steps = Βήματα
quick-step-read = Αναγνωσμένο ή μη αναγνωσμένο
quick-step-star = Αστέρι
quick-step-add-tags = Προσθήκη ετικετών
quick-step-remove-tags = Αφαίρεση ετικετών
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Υπενθύμιση
quick-no-reminder = Χωρίς υπενθύμιση
quick-remind-detail = Φεύγει από τα Εισερχόμενα και επιστρέφει τότε.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Αναβολή: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Έπειτα
# A step's options; the first leaves the conversation as it is.
quick-as-is = Καμία αλλαγή
quick-mark-read = Σήμανση ως αναγνωσμένου
quick-mark-unread = Σήμανση ως μη αναγνωσμένου
quick-star-on = Αστέρι
quick-star-off = Αφαίρεση αστεριού
quick-choose-tag = Επιλογή ετικέτας…
quick-no-tags = Δεν υπάρχουν ακόμη ετικέτες
quick-all-tags = Δεν υπάρχουν άλλες ετικέτες
# The ✕ on a tag in the list.
quick-tag-off = Αφαίρεση «{ $tag }» από τη λίστα
quick-then-stay = Παραμονή στη θέση της
quick-then-archive = Αρχειοθέτηση
quick-then-move = Μετακίνηση
quick-folder = Φάκελος
quick-folder-detail = Αναζητείται με το όνομά του στον λογαριασμό κάθε συζήτησης.
quick-choose-folder = Επιλογή φακέλου…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Δεν υπάρχει τώρα σε κανέναν λογαριασμό: { $names }
quick-save = Αποθήκευση
quick-needs = Χρειάζεται όνομα και τουλάχιστον ένα βήμα.
# Its steps in a line, under its name.
quick-sum-add = Προσθήκη: { $tags }
quick-sum-remove = Αφαίρεση: { $tags }
quick-sum-move = Μετακίνηση σε { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Περισσότερες: Ρυθμίσεις › Συντομεύσεις
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Επεξεργασία γρήγορων ενεργειών…

quick-step-copy = Αντιγραφή και σε
quick-copy-detail = Ένα δεύτερο αντίγραφο, όπου κι αν πάει η ίδια η συνομιλία.
quick-no-copy = Χωρίς αντίγραφο
quick-sum-copy = Αντιγραφή σε { $folder }
quick-one-folder = στο { $accounts } ένα email μπορεί να είναι μόνο σε έναν φάκελο, οπότε ένα αντίγραφο θα το μετακινούσε
quick-step-save = Αποθήκευση συνημμένων σε
quick-save-detail = Πριν από όλα· η αναίρεση αφήνει τα αρχεία εκεί.
quick-save-off = Χωρίς αποθήκευση
quick-save-gone = Δεν υπάρχει τώρα σε αυτόν τον υπολογιστή: { $folder }
quick-sum-save = Αποθήκευση συνημμένων σε { $folder }
quick-saving = { $name }: αποθήκευση συνημμένων…
quick-saved = Αρχεία που αποθηκεύτηκαν σε { $folder }: { $n }. Η αναίρεση τα αφήνει εκεί.
quick-saved-before = Τα συνημμένα είναι ήδη σε { $folder }.
quick-no-files = Δεν υπάρχουν συνημμένα για αποθήκευση.
quick-saved-only = Η λίστα άλλαξε στο μεταξύ, οπότε τα άλλα βήματα δεν έγιναν.
quick-no-save-folder = ο φάκελος «{ $folder }» δεν είναι προσβάσιμος
quick-not-saved = το «{ $file }» δεν αποθηκεύτηκε ({ $error })
quick-not-read = τα συνημμένα δεν διαβάστηκαν ({ $error })
quick-locked = κρυπτογραφημένο, δεν ανοίγει εδώ
