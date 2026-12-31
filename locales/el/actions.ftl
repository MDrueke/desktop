# A row's right-click menu in the message list.

actions-menu-mark-read = Σήμανση ως αναγνωσμένου
actions-menu-mark-unread = Σήμανση ως μη αναγνωσμένου
actions-menu-star = Αστέρι
actions-menu-unstar = Αφαίρεση αστεριού
actions-menu-mark-done = Ολοκλήρωση
actions-menu-move-to-inbox = Μετακίνηση στα Εισερχόμενα
actions-menu-move-to-trash = Μετακίνηση στον Κάδο
actions-menu-delete-forever = Οριστική διαγραφή
actions-menu-report-spam = Αναφορά ως ανεπιθύμητου
actions-menu-open-in-gmail = Άνοιγμα στο Gmail
actions-menu-find-from = Μηνύματα από { $address }
actions-menu-find-with = Όλα τα μηνύματα με { $address }
actions-menu-find-subject = Μηνύματα με αυτό το θέμα

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Πρώτη φόρτωση του { $service }…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Πρώτη φόρτωση της αλληλογραφίας…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } συζήτηση
       *[other] { $n } συζητήσεις
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Επανεκκίνηση
actions-menu-update = Ενημέρωση
actions-menu-updating = Ενημέρωση σε Nimbra { $version }…
actions-menu-checking = Έλεγχος Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Παράβλεψη
actions-notice-in-palette-a11y = Το { $action } υπάρχει και στην παλέτα εντολών, { $key }.
actions-menu-undo = Αναίρεση
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Εστάλη

# The composer's From menu.
actions-menu-edit-addresses = Επεξεργασία διευθύνσεων…

# The label picker.
actions-menu-search = Αναζήτηση
actions-menu-no-matches = Κανένα αποτέλεσμα
actions-menu-labels-need-account = Οι ετικέτες χρειάζονται συνδεδεμένο λογαριασμό.
actions-menu-one-account = Επιλέξτε συζητήσεις από έναν λογαριασμό.
actions-menu-no-labels = Δεν έχετε ακόμη ετικέτες.
actions-menu-no-tags = Δεν έχετε ακόμη σημάνσεις.
actions-menu-create-new = Δημιουργία νέας…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Εισερχόμενα
actions-menu-spam = Ανεπιθύμητα
actions-menu-nowhere = Δεν υπάρχει ακόμη πού να μετακινηθεί.

actions-menu-copy = Αντιγραφή
actions-menu-open-link = Άνοιγμα συνδέσμου
actions-menu-copy-link = Αντιγραφή συνδέσμου
actions-menu-save-image = Αποθήκευση εικόνας ως…
actions-menu-copy-image = Αντιγραφή εικόνας
actions-menu-open-image = Άνοιγμα εικόνας
actions-menu-copy-nimbra-link = Αντιγραφή συνδέσμου Nimbra
actions-link-copied = Ο σύνδεσμος αντιγράφηκε
actions-address-copied = Η διεύθυνση αντιγράφηκε

# The composer's signature menu.
actions-menu-no-signature = Χωρίς υπογραφή
actions-menu-edit-signatures = Επεξεργασία υπογραφών…
actions-menu-reset-signature = Επαναφορά αποθηκευμένης υπογραφής
# A signature saved without a name.
actions-menu-untitled-signature = Χωρίς τίτλο

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Επεξεργασία…
actions-menu-new-folder-inside = Νέος φάκελος μέσα…
actions-menu-delete-folder = Διαγραφή φακέλου…
actions-menu-new-label-inside = Νέα ετικέτα μέσα…
actions-menu-delete-label = Διαγραφή ετικέτας…
actions-menu-delete-tag = Διαγραφή σήμανσης…
actions-menu-move-up = Μετακίνηση πάνω
actions-menu-move-down = Μετακίνηση κάτω
actions-menu-mute-notifications = Σίγαση ειδοποιήσεων
actions-menu-unmute-notifications = Κατάργηση σίγασης ειδοποιήσεων

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Εμφάνιση στην πλαϊνή στήλη
actions-menu-show-mailbox = Εμφάνιση { $name }
actions-menu-show-all-hidden = Εμφάνιση όλων
actions-menu-sidebar-settings = Ρυθμίσεις πλαϊνής στήλης…
actions-menu-hide-from-sidebar = Απόκρυψη από την πλαϊνή στήλη
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Επαναφορά σειράς κατηγοριών εισερχομένων
        [labels] Επαναφορά σειράς ετικετών
        [folders] Επαναφορά σειράς φακέλων
       *[other] Επαναφορά σειράς γραμματοκιβωτίων
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Άδειασμα ανεπιθύμητων…
       *[trash] Άδειασμα κάδου…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Προβολή ανάγνωσης
actions-menu-original = Αρχική προβολή
actions-menu-forward-attachment = Προώθηση ως συνημμένο
actions-menu-print-conversation = Εκτύπωση συζήτησης
actions-menu-print = Εκτύπωση
actions-menu-save-all-attachments = Αποθήκευση όλων των συνημμένων
actions-menu-avatar-color = Χρώμα avatar
actions-menu-always-show-in = Εμφάνιση πάντα σε…
actions-menu-category-automatic = Αυτόματα
actions-menu-category-put = { $name }: εμφάνιση πάντα σε { $category }
actions-menu-category-put-automatic = { $name }: ξανά αυτόματη ταξινόμηση
actions-menu-filter-like-this = Φιλτράρισμα παρόμοιων μηνυμάτων
actions-menu-block-name = Αποκλεισμός { $name }
actions-menu-unblock-name = Άρση αποκλεισμού { $name }
actions-menu-delete-message = Διαγραφή αυτού του μηνύματος
actions-menu-restore-message = Επαναφορά αυτού του μηνύματος
actions-menu-mark-unread-from-here = Σήμανση ως μη αναγνωσμένων από εδώ
actions-menu-translate = Μετάφραση
actions-menu-remind-if-no-reply = Υπενθύμιση αν δεν υπάρξει απάντηση

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Άδειασμα «{ $name }»…
actions-empty-already = Ο φάκελος «{ $name }» ήταν ήδη άδειος.
actions-emptied =
    { $n ->
        [one] Διαγράφηκε οριστικά { $n } μήνυμα από τον φάκελο «{ $name }».
       *[other] Διαγράφηκαν οριστικά { $n } μηνύματα από τον φάκελο «{ $name }».
    }
# Shown with the error that stopped it.
actions-empty-failed = Ο φάκελος «{ $name }» δεν άδειασε
# { $email } is another account's address.
actions-empty-other-account = Για να αδειάσετε τον φάκελο «{ $name }» στο { $email }, ανοίξτε αυτόν τον λογαριασμό και αδειάστε τον εκεί μία φορά.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Ανεπιθύμητα
actions-bin-trash = Κάδος

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] Διαγράφηκε οριστικά { $n } συζήτηση.
       *[other] Διαγράφηκαν οριστικά { $n } συζητήσεις.
    }
# { $email } is another account's address.
actions-delete-other-account = Για οριστική διαγραφή από το { $email }, ανοίξτε αυτόν τον λογαριασμό και διαγράψτε εκεί μία φορά.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = Απορρίφθηκαν: { $n }
actions-removed-many-trash = Στον Κάδο: { $n }
actions-removed-many-inbox = Στα Εισερχόμενα: { $n }
actions-removed-many-spam = Αναφέρθηκαν ως ανεπιθύμητα: { $n }
actions-removed-many-restored = Επαναφέρθηκαν: { $n }
actions-removed-many-done = Ολοκληρώθηκαν: { $n }

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Το πρόχειρο απορρίφθηκε
actions-removed-trash = Μετακινήθηκε στον Κάδο
actions-removed-inbox = Μετακινήθηκε στα Εισερχόμενα
actions-removed-spam = Αναφέρθηκε ως ανεπιθύμητο
actions-removed-restored = Επαναφέρθηκε
actions-removed-done = Ολοκληρώθηκε

# The times offered when snoozing.
actions-snooze-later-today = Αργότερα σήμερα
actions-snooze-in-three-hours = Σε τρεις ώρες
actions-snooze-tomorrow-morning = Αύριο το πρωί
actions-snooze-this-weekend = Αυτό το Σαββατοκύριακο
actions-snooze-next-week = Την επόμενη εβδομάδα
actions-snooze-no-reply-three-days = Υπενθύμιση αν δεν απαντήσουν σε 3 ημέρες
actions-snooze-no-reply-week = Υπενθύμιση αν δεν απαντήσουν σε μία εβδομάδα

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Θα επανέλθει { $when } αν δεν απαντήσει κανείς
actions-snoozed-until = Σε αναβολή έως { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] Δεν ήταν δυνατό να αλλάξει το «{ $subject }» και επέστρεψε στη λίστα: { $error }
       *[no] Δεν ήταν δυνατό να αλλάξει το «{ $subject }»: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Καμία απάντηση ακόμη
actions-woke-back = Επιστροφή από αναβολή
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Αυτός ο λογαριασμός δεν είναι συνδεδεμένος αυτή τη στιγμή.
actions-not-in-mailbox = Αυτή η συζήτηση δεν βρίσκεται πια στο ανοιχτό γραμματοκιβώτιο.

# Marking done what may be done already.
actions-marked-done = Ολοκληρώθηκε.
actions-done-already =
    { $n ->
        [one] Αυτή η συζήτηση έχει ήδη ολοκληρωθεί.
       *[other] Αυτές οι συζητήσεις έχουν ήδη ολοκληρωθεί.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Καμία
actions-swipe-done = Ολοκλήρωση
actions-swipe-snooze = Αναβολή
actions-swipe-trash = Κάδος
actions-swipe-read = Αναγνωσμένο
actions-swipe-star = Αστέρι

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Εισερχόμενα
actions-swipe-button-inbox-tip = Μετακίνηση στα Εισερχόμενα
actions-swipe-button-done = Ολοκλήρωση
actions-swipe-button-done-tip = Ολοκλήρωση
actions-swipe-button-snooze = Αναβολή
actions-swipe-button-snooze-tip = Αναβολή
actions-swipe-button-delete = Διαγραφή
actions-swipe-button-delete-tip = Οριστική διαγραφή
actions-swipe-button-trash = Κάδος
actions-swipe-button-trash-tip = Μετακίνηση στον Κάδο
actions-swipe-button-read = Αναγνωσμένο
actions-swipe-button-read-tip = Σήμανση ως αναγνωσμένου
actions-swipe-button-unread = Μη αναγνωσμένο
actions-swipe-button-unread-tip = Σήμανση ως μη αναγνωσμένου
actions-swipe-button-star = Αστέρι
actions-swipe-button-star-tip = Αστέρι
actions-swipe-button-unstar = Χωρίς αστέρι
actions-swipe-button-unstar-tip = Αφαίρεση αστεριού
actions-message-deleted = Το μήνυμα μετακινήθηκε στον Κάδο
actions-menu-send-now = Αποστολή τώρα

actions-menu-view-source = Προβολή πηγαίου κώδικα
actions-menu-appearance = Εμφάνιση

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Ενέργειες συζήτησης
actions-menu-mailbox-a11y = Ενέργειες γραμματοκιβωτίου
actions-menu-account-a11y = Ενέργειες λογαριασμού
actions-menu-label-a11y = Ενέργειες ετικέτας
actions-menu-image-a11y = Ενέργειες εικόνας
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Προηγούμενος μήνας
actions-snooze-next-month-a11y = Επόμενος μήνας
