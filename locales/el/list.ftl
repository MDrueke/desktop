# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Επιλέχθηκαν και τα { $n }
# Some threads are picked; { $n } is how many.
list-selected = Επιλεγμένα: { $n }
list-select-all = Επιλογή όλων
list-clear-selection = Καθαρισμός επιλογής
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Επιλέχθηκε η πρώτη { $count } συζήτηση.
       *[other] Επιλέχθηκαν οι πρώτες { $count } συζητήσεις.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } συζήτηση επιλεγμένη
       *[other] { $n } συζητήσεις επιλεγμένες
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Ολοκλήρωση
list-move-to-inbox = Μετακίνηση στα Εισερχόμενα
list-read-or-unread = Αναγνωσμένο ή μη
list-star = Αστέρι
list-label = Ετικέτα
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Λήψη
list-move-to = Μετακίνηση σε
list-snooze = Αναβολή
list-spam = Ανεπιθύμητο
list-trash = Κάδος
list-select = Επιλογή
list-deselect = Αποεπιλογή
list-saving-to-drafts = Αποθήκευση στα Πρόχειρα
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Αποθηκεύτηκε τοπικά, αναμένει συγχρονισμό
list-scheduled-to-send = Προγραμματισμένο για αποστολή
list-remind-if-no-reply = Υπενθύμιση αν δεν απαντήσουν σε 3 ημέρες

## Pull to refresh

list-pull-to-refresh = Τραβήξτε για ανανέωση
list-release-to-refresh = Αφήστε για ανανέωση
list-checking-for-mail = Έλεγχος για νέα μηνύματα…
# Shown when a refresh has finished.
list-pull-done = Έτοιμο

## The list's header

# Filter: every thread.
list-filter-all = Όλα
# Filter: unread threads only.
list-filter-unread = Μη αναγνωσμένα
list-filter-needs-reply = Χρειάζονται απάντηση
list-compose = Σύνταξη
list-new-message = Νέο μήνυμα

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = { $mailbox }: κανένα μη αναγνωσμένο
list-empty-unread-line = Όσα έχετε διαβάσει βρίσκονται ακόμη εδώ.
list-empty-search-title = Κανένα αποτέλεσμα
# { $query } is what was searched for.
list-empty-search-line = Τίποτα δεν ταιριάζει με «{ $query }».
list-search-for = Αποτελέσματα για «{ $query }»
list-create-filter = Δημιουργία φίλτρου
list-search-count =
    { $n ->
        [one] { $count } αποτέλεσμα
       *[other] { $count } αποτελέσματα
    }
list-search-about =
    { $n ->
        [one] Περίπου { $count } αποτέλεσμα
       *[other] Περίπου { $count } αποτελέσματα
    }
list-empty-unlisted-title = Δεν είναι όλα εδώ ακόμη
list-empty-unlisted-line = Δεν ήταν δυνατός ο έλεγχος των υπολοίπων. Κάντε ανανέωση για να δοκιμάσετε ξανά.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = { $mailbox }: κανένα μήνυμα
list-empty-snoozed-line = Πατήστε H σε μια συζήτηση για να την παραμερίσετε για αργότερα.
new-senders-show-all = Εμφάνιση όλων ({ $n })
list-empty-screener-title = Κανείς δεν περιμένει
list-empty-screener-line = Τα μηνύματα από άτομα που δεν γνωρίζετε περιμένουν εδώ την απάντησή σας.
list-empty-scheduled-line = Τα μηνύματα με «Αποστολή αργότερα» περιμένουν εδώ μέχρι να σταλούν.
list-empty-reminders-line = Πατήστε H και επιλέξτε «Υπενθύμιση αν δεν απαντήσουν» για να ενημερωθείτε όταν δεν απαντά κανείς.
list-empty-line = Οι συζητήσεις θα εμφανίζονται εδώ.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Καμία μη αναγνωσμένη συζήτηση.
        [one] { $count } μη αναγνωσμένη συζήτηση.
       *[other] { $count } μη αναγνωσμένες συζητήσεις.
    }
list-idle-drafts-line = Τα μηνύματα που ξεκινήσατε περιμένουν εδώ μέχρι να τα στείλετε.
# Beside the J and K keys: they move through the list.
list-idle-move = Πλοήγηση
# Beside the Return key: it opens the conversation.
list-idle-open = Άνοιγμα

## Inbox Zero

list-inbox-zero = Inbox Zero.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Πατήστε
list-undo-after = για αναίρεση
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Προγραμματισμένα
list-mailbox-trash = Κάδος
list-mailbox-spam = Ανεπιθύμητα
list-mailbox-inbox = Εισερχόμενα
list-mailbox-drafts = Πρόχειρα
list-mailbox-sent = Απεσταλμένα
list-mailbox-done = Ολοκληρωμένα

## The list's sections

list-section-senders = ΝΕΟΙ ΑΠΟΣΤΟΛΕΙΣ
list-section-starred = ΜΕ ΑΣΤΕΡΙ
list-section-rest = ΟΛΑ ΤΑ ΥΠΟΛΟΙΠΑ

## Dragging threads

list-drag-other-account = Αυτές οι συζητήσεις ανήκουν σε άλλον λογαριασμό, και αυτός δεν μπορεί να τις δεχτεί.
list-drag-already-in-inbox = Βρίσκεται ήδη στα Εισερχόμενα.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Εγώ

## Screen readers

list-filters-a11y = Φίλτρο
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Μη αναγνωσμένο
list-row-starred-a11y = Με αστέρι
list-row-draft = Πρόχειρο
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } και { $n } ακόμη
       *[other] { $sender } και { $n } ακόμη
    }
list-row-snoozed-a11y = Σε αναβολή έως { $when }
list-row-reminder-a11y = Επιστρέφει { $when } αν δεν απαντήσει κανείς
list-row-messages-a11y =
    { $n ->
        [one] { $n } μήνυμα
       *[other] { $n } μηνύματα
    }
list-row-group-a11y = Ομάδα
list-group-count-more-a11y = { $n } ή περισσότερες
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Πίσω στα Εισερχόμενα
list-group-done-title =
    { $n ->
        [one] Ολοκλήρωση { $n } συζήτησης;
       *[other] Ολοκλήρωση { $n } συζητήσεων;
    }
list-group-trash-title =
    { $n ->
        [one] Μετακίνηση { $n } συζήτησης στον Κάδο;
       *[other] Μετακίνηση { $n } συζητήσεων στον Κάδο;
    }
list-group-ask-starred = Με αστέρι: { $n }.
list-group-ask-older = Οι παλαιότερες συζητήσεις με αυτόν τον αποστολέα παραμένουν.
list-row-invite-a11y = Πρόσκληση
list-row-attachments-a11y = Συνημμένα
list-row-note-a11y = Σημείωση: { $note }
list-loading-a11y = Φόρτωση αλληλογραφίας
list-loading-more-a11y = Φόρτωση περισσότερων συζητήσεων

list-duplicate-also-in = Επίσης σε { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Όλα τα αρχεία
files-kind-image = Εικόνες
files-kind-pdf = PDF
files-kind-document = Έγγραφα
files-kind-sheet = Υπολογιστικά φύλλα
files-kind-slides = Παρουσιάσεις
files-kind-video = Βίντεο
files-kind-audio = Ήχος
files-kind-archive = Αρχεία ZIP
files-kind-invite = Προσκλήσεις
files-kind-code = Κώδικας
files-kind-other = Άλλα αρχεία
files-anyone = Οποιοσδήποτε
files-you = Εγώ
files-find = Εύρεση αρχείου
files-kinds-a11y = Τύπος αρχείου
files-senders-a11y = Αποστολέας
files-since = Αρχεία από { $date }
files-everything = Όλα τα αρχεία
files-kept = Αρχεία από τα φυλαγμένα μηνύματα κάθε λογαριασμού
files-keep-more = Διατήρηση παλαιότερων μηνυμάτων
files-downloading = Τα παλαιότερα μηνύματα λαμβάνονται ακόμα.
files-empty = Δεν υπάρχουν αρχεία ακόμα
files-empty-line = Αρχεία που έχετε στείλει και λάβει.
files-empty-match = Κανένα αρχείο δεν ταιριάζει
files-show-all = Εμφάνιση όλων των αρχείων
files-save-all = Αποθήκευση όλων
files-clear = Καθαρισμός
files-picked = { $n ->
    [one] Επιλέχθηκε 1 αρχείο
   *[other] Επιλέχθηκαν { $n } αρχεία
}
files-saved = { $n ->
    [one] Αποθηκεύτηκε 1 αρχείο στο { $folder }.
   *[other] Αποθηκεύτηκαν { $n } αρχεία στο { $folder }.
}
