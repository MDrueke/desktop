# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Ολοκλήρωση
reading-delete = Διαγραφή
reading-mark-done = Ολοκλήρωση
reading-snooze = Αναβολή
reading-star = Αστέρι
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = Αναγνωσμένο
reading-word-unread = Μη αναγνωσμένο
reading-word-move = Μετακίνηση
reading-remove-star = Αφαίρεση αστεριού
reading-labels = Ετικέτες
reading-tags = Σημάνσεις
reading-move-to = Μετακίνηση σε
reading-move-to-trash = Μετακίνηση στον Κάδο
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Απόρριψη πρόχειρου
reading-more-actions = Περισσότερες ενέργειες
reading-back-to-list = Πίσω στη λίστα
reading-toggle-list = Εμφάνιση ή απόκρυψη της λίστας μηνυμάτων
reading-edit-draft = Επεξεργασία πρόχειρου
reading-edit-draft-tip = Άνοιγμα αυτού του πρόχειρου στον επεξεργαστή
reading-previous-thread = Προηγούμενη συζήτηση
reading-next-thread = Επόμενη συζήτηση

# The bar that finds words in the open conversation.
reading-find-placeholder = Εύρεση σε αυτήν τη συζήτηση
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } από { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } από { $total }+
reading-find-none = Κανένα αποτέλεσμα
reading-find-previous = Προηγούμενο αποτέλεσμα
reading-find-next = Επόμενο αποτέλεσμα
reading-find-close = Κλείσιμο
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = Εμφάνιση αποτελεσμάτων στο συμπτυγμένο κείμενο

## A message's header

reading-reply-to-message = Απάντηση σε αυτό το μήνυμα
reading-reply-all-to-message = Απάντηση σε όλους σε αυτό το μήνυμα
reading-forward-message = Προώθηση αυτού του μηνύματος
reading-text-size = Μέγεθος κειμένου
reading-message-actions = Περισσότερες ενέργειες για αυτό το μήνυμα
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Έως { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = προς { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = προς { $first }, { $second } και { $n } ακόμη
reading-to-you = προς εσάς
reading-to-undisclosed = προς μη γνωστοποιημένους παραλήπτες
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = εμένα
# The sender, when it is one of the user's own addresses without a name.
reading-me = Εγώ

## The details card under a message's header

reading-field-from = Από
reading-field-to = Προς
reading-field-cc = Κοιν.
reading-field-reply-to = Απάντηση σε
reading-field-date = Ημερομηνία
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Από: { $value }
reading-copied-to = Προς: { $value }
reading-copied-cc = Κοιν.: { $value }
reading-copied-reply-to = Απάντηση σε: { $value }
reading-copied-date = Ημερομηνία: { $value }
# A pill beside the user's own address.
reading-you = Εσείς
reading-copied = Αντιγράφηκε
reading-copy-all = Αντιγραφή όλων
reading-copy-address = Αντιγραφή διεύθυνσης
reading-copy-date = Αντιγραφή ημερομηνίας
reading-code = Κωδικός επαλήθευσης
reading-copy-code = Αντιγραφή κωδικού

## Attachments

reading-quick-look = Γρήγορη ματιά
reading-show-in-folder = Εμφάνιση σε φάκελο
reading-add-to-calendar = Προσθήκη στο ημερολόγιο
reading-event-all-day = Ολοήμερο
reading-event-range = { $start } – { $end }
reading-event-cancelled = Ακυρώθηκε
reading-event-join = Συμμετοχή
reading-event-copy-phone = Αντιγραφή αριθμού
reading-saved = Αποθηκεύτηκε
reading-save-ask = Αποθήκευση…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Αποθηκεύτηκε σε: { $folder }
reading-save-to = Αποθήκευση σε: { $folder }
reading-save-all = Αποθήκευση όλων
reading-save-picked = Αποθήκευση { $n }
reading-files-dragged = { $n ->
    [one] 1 αρχείο
   *[other] { $n } αρχεία
}
reading-save-all-to = Αποθήκευση όλων στο { $folder }
reading-drag-not-ready = Το { $name } κατεβαίνει ακόμα. Σύρετέ το ξανά σε λίγο.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = ΑΡΧΕΙΟ
reading-attachments-need-account = Τα συνημμένα χρειάζονται συνδεδεμένο λογαριασμό.
reading-preview-failed = Δεν ήταν δυνατή η προεπισκόπηση του αρχείου: { $error }
reading-save-failed = Δεν ήταν δυνατή η αποθήκευση του συνημμένου: { $error }
reading-ask-save-failed = Δεν ήταν δυνατή η ερώτηση για τη θέση αποθήκευσης: { $error }
reading-download-failed = Δεν ήταν δυνατή η λήψη του συνημμένου: { $error }
reading-image-failed = Δεν ήταν δυνατή η λήψη της εικόνας: { $error }
reading-open-not-what-it-says = Αυτό το συνημμένο δεν είναι αυτό που λέει το όνομά του, γι’ αυτό δεν άνοιξε.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = Ο φάκελος «{ $folder }» δεν υπάρχει, οπότε αποθηκεύτηκε στις Λήψεις.

## The thread

reading-remove-label = Αφαίρεση ετικέτας
reading-remove-tag = Αφαίρεση σήμανσης
reading-in-trash-own-server = Στον Κάδο. Ο διακομιστής αλληλογραφίας σας μπορεί να το διαγράψει μετά από λίγο καιρό.
reading-in-trash-gmail = Στον Κάδο. Το Gmail το διαγράφει οριστικά μετά από 30 ημέρες.
reading-restore = Επαναφορά
reading-in-spam = Αυτό το μήνυμα βρίσκεται στα Ανεπιθύμητα. Προσέξτε τους συνδέσμους και τα συνημμένα του.
reading-not-spam = Δεν είναι ανεπιθύμητο
reading-unsubscribe = Κατάργηση εγγραφής
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Ανοίγει το { $host } στο πρόγραμμα περιήγησης για κατάργηση εγγραφής
reading-unsubscribe-opens-page = Ανοίγει τη σελίδα της λίστας στο πρόγραμμα περιήγησης για κατάργηση εγγραφής
reading-unsubscribe-prepares = Ετοιμάζει ένα email κατάργησης εγγραφής για να το στείλετε
reading-unsubscribe-invalid = Η διεύθυνση κατάργησης εγγραφής αυτής της λίστας δεν είναι έγκυρη.
reading-unsubscribe-busy = Ολοκληρώστε ή κλείστε ό,τι γράφετε και κάντε ξανά κλικ στην «Κατάργηση εγγραφής».
reading-unsubscribe-asks = Ζητά από το { $host } να καταργήσει την εγγραφή σας, χωρίς να ανοίξει η σελίδα του
reading-unsubscribed = Η εγγραφή καταργήθηκε
reading-unsubscribe-sent = Ζητήθηκε από το { $host } να καταργήσει την εγγραφή σας.
reading-unsubscribe-refused = Το { $host } δεν δέχτηκε το αίτημα. Κάντε ξανά κλικ στην «Κατάργηση εγγραφής» για να ανοίξει η σελίδα του.
reading-expand-all = Ανάπτυξη όλων
reading-collapse-all = Σύμπτυξη όλων
# The button on a reply's quoted history.
reading-quoted-show = Εμφάνιση περικομμένου περιεχομένου
reading-quoted-hide = Απόκρυψη αναπτυγμένου περιεχομένου
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } μήνυμα εκτός Κάδου
       *[other] { $n } μηνύματα εκτός Κάδου
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } μήνυμα εκτός Ανεπιθύμητων
       *[other] { $n } μηνύματα εκτός Ανεπιθύμητων
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } διαγραμμένο μήνυμα
       *[other] { $n } διαγραμμένα μηνύματα
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } μήνυμα στα Ανεπιθύμητα
       *[other] { $n } μηνύματα στα Ανεπιθύμητα
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } μήνυμα στον Κάδο ή στα Ανεπιθύμητα
       *[other] { $n } μηνύματα στον Κάδο ή στα Ανεπιθύμητα
    }
reading-aside-show = Εμφάνιση
reading-message-deleted = Διαγράφηκε
reading-message-in-spam = Στα ανεπιθύμητα
reading-message-draft = Πρόχειρο
reading-aside-hide = Απόκρυψη
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } κρυμμένο μήνυμα
       *[other] { $n } κρυμμένα μηνύματα
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = από { $names }
reading-senders-two = { $a } και { $b }
reading-senders-three = { $a }, { $b } και { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } και { $n } ακόμη
       *[other] { $a }, { $b } και { $n } ακόμη
    }

## A message's body

reading-long-message = Αυτό το μήνυμα είναι μεγάλο, οπότε το υπόλοιπο δεν εμφανίζεται.
reading-show-whole-message = Εμφάνιση ολόκληρου του μηνύματος
reading-images-hidden = Οι απομακρυσμένες εικόνες αποκρύπτονται για την προστασία του απορρήτου σας.
reading-load-images = Φόρτωση εικόνων
reading-images-off = Οι εικόνες αποκρύπτονται στην προβολή ανάγνωσης.
reading-show-images = Εμφάνιση εικόνων
reading-images-shown = Οι εικόνες εμφανίζονται στην προβολή ανάγνωσης.
reading-hide-images = Απόκρυψη εικόνων
reading-images-always-from = Πάντα από { $sender }
reading-images-unverified = Το Nimbra δεν μπόρεσε να επαληθεύσει αυτόν τον αποστολέα.
reading-images-failed = Αυτό το email δεν πέρασε τον έλεγχο του αποστολέα του, οπότε οι εικόνες του δεν φορτώνονται αυτόματα.
# An image that is not shown, with its description.
reading-image-alt = Εικόνα: { $alt }
reading-no-content = Χωρίς περιεχόμενο
reading-load-failed = Δεν ήταν δυνατή η φόρτωση αυτού του μηνύματος.
reading-message-gone = Αυτό το μήνυμα δεν υπάρχει πλέον στον διακομιστή.
reading-show-failed = Δεν ήταν δυνατή η εμφάνιση αυτού του μηνύματος.
reading-try-again = Δοκιμάστε ξανά
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Σύνοψη
reading-brief-from =
    { $n ->
        [one] από { $n } μήνυμα
       *[other] από { $n } μηνύματα
    }

## Notices

reading-no-html = Αυτό το μήνυμα δεν έχει έκδοση HTML για εμφάνιση.
reading-original-unavailable = Η αρχική προβολή δεν είναι διαθέσιμη σε αυτό το σύστημα.
reading-still-loading = Το μήνυμα φορτώνεται ακόμη. Δοκιμάστε ξανά σε λίγο.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Εκτυπώθηκε από το Nimbra στις { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Συζήτηση · { $n } μήνυμα
       *[other] Συζήτηση · { $n } μηνύματα
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Μήνυμα { $place } από { $n }
reading-print-message = Μήνυμα
reading-print-no-subject = (χωρίς θέμα)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = προς { $names }
reading-print-cc = κοιν. { $names }
reading-print-opened-pdf = Αυτή η επιφάνεια εργασίας δεν έχει παράθυρο εκτύπωσης, οπότε άνοιξε ως PDF. Εκτυπώστε το από εκεί.
reading-print-failed = Οι σελίδες δεν ετοιμάστηκαν για εκτύπωση. Δοκιμάστε ξανά σε λίγο.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Αυτό το μήνυμα είναι πολύ μεγάλο για να εμφανιστεί εδώ.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Υπογεγραμμένο
reading-smime-signed-encrypted = Υπογεγραμμένο και κρυπτογραφημένο
reading-smime-unverified = Η υπογραφή δεν επαληθεύτηκε
reading-smime-mismatch = Ο υπογράφων δεν ταιριάζει
reading-smime-invalid = Μη έγκυρη υπογραφή
reading-smime-encrypted = Κρυπτογραφημένο
reading-smime-locked = Αδύνατη η αποκρυπτογράφηση
reading-smime-trusted-detail = Η υπογραφή είναι έγκυρη και το πιστοποιητικό της είναι αξιόπιστο. Το μήνυμα δεν έχει αλλάξει από τότε που υπογράφηκε.
reading-smime-unverified-detail = Η υπογραφή είναι έγκυρη, αλλά το πιστοποιητικό της προέρχεται από αρχή που δεν θεωρείται αξιόπιστη σε αυτόν τον { -device }.
reading-smime-mismatch-detail = Η υπογραφή είναι έγκυρη, αλλά το πιστοποιητικό της είναι για άλλη διεύθυνση από αυτή του αποστολέα.
reading-smime-invalid-detail = Το μήνυμα άλλαξε αφού υπογράφηκε ή η υπογραφή είναι κατεστραμμένη.
reading-smime-encrypted-detail = Αυτό το μήνυμα κρυπτογραφήθηκε για εσάς και αποκρυπτογραφήθηκε σε αυτόν τον { -device }.
reading-smime-locked-detail = Αυτό το μήνυμα είναι κρυπτογραφημένο για πιστοποιητικό που δεν υπάρχει σε αυτόν τον { -device }. Εισαγάγετέ το στις Ρυθμίσεις για να το διαβάσετε.
reading-openpgp-unverified = Υπογεγραμμένο, το κλειδί δεν έχει επαληθευτεί
reading-openpgp-trusted-detail = Η υπογραφή είναι έγκυρη και έχετε επαληθεύσει αυτό το κλειδί OpenPGP. Το μήνυμα δεν έχει αλλάξει από τότε που υπογράφηκε.
reading-openpgp-unverified-detail = Η υπογραφή είναι έγκυρη. Για να βεβαιωθείτε ότι το κλειδί ανήκει στον αποστολέα, συγκρίνετε μαζί του το αποτύπωμα του κλειδιού και, στη συνέχεια, επισημάνετέ το ως επαληθευμένο στις Ρυθμίσεις.
reading-openpgp-mismatch-detail = Η υπογραφή είναι έγκυρη, αλλά το κλειδί OpenPGP της είναι για άλλη διεύθυνση από αυτή του αποστολέα.
reading-openpgp-locked-detail = Αυτό το μήνυμα είναι κρυπτογραφημένο με OpenPGP. Προσθέστε το κλειδί OpenPGP σας στις Ρυθμίσεις για να το διαβάσετε.
reading-openpgp-changed = Το κλειδί OpenPGP για { $address } άλλαξε. Πριν το εμπιστευτείτε, επιβεβαιώστε με τον κάτοχό του ότι το νέο αποτύπωμα είναι δικό του.
reading-openpgp-changed-before = Πριν: { $fingerprint }
reading-openpgp-changed-now = Τώρα: { $fingerprint }
reading-openpgp-attached-key = Αυτό το μήνυμα έχει συνημμένο ένα κλειδί OpenPGP. Προσθέστε το για να γράφετε κρυπτογραφημένα στον κάτοχό του.
reading-openpgp-add-key = Προσθήκη κλειδιού
reading-openpgp-key-added = Προστέθηκε το κλειδί OpenPGP για { $address }.
reading-openpgp-key-not-added = Δεν ήταν δυνατή η προσθήκη αυτού του κλειδιού.

reading-view-eml = Προβολή πηγαίου κώδικα
reading-source-title = Πηγαίος κώδικας μηνύματος
reading-source-tab-full = Ολόκληρο το μήνυμα
reading-source-tab-headers = Κεφαλίδες
reading-source-copy-eml = Αντιγραφή πηγαίου κώδικα
reading-source-copy-headers = Αντιγραφή κεφαλίδων
reading-source-save-eml = Αποθήκευση πηγαίου κώδικα
reading-source-loading = Φόρτωση πηγαίου κώδικα…
reading-source-unavailable = Ο πηγαίος κώδικας δεν είναι διαθέσιμος για αυτό το μήνυμα.
reading-source-failed = Αδυναμία φόρτωσης πηγαίου κώδικα: { $error }
reading-source-truncated = Εμφανίζονται τα πρώτα 256 KB για ομαλή απόκριση. Χρησιμοποιήστε Αντιγραφή πηγαίου κώδικα ή Αποθήκευση πηγαίου κώδικα για ολόκληρο το μήνυμα.
reading-source-too-large = Αυτό το μήνυμα είναι μεγαλύτερο από 10 MB, οπότε δεν αντιγράφηκε στο πρόχειρο. Χρησιμοποιήστε Αποθήκευση πηγαίου κώδικα.
reading-source-copied = Ο πηγαίος κώδικας αντιγράφηκε
reading-source-saved = Αποθηκεύτηκε: { $name }
notes-add = Προσθήκη σημείωσης
notes-edit = Επεξεργασία σημείωσης
notes-placeholder = Γράψτε μια σημείωση για εσάς…
notes-save = Αποθήκευση σημείωσης
notes-delete = Διαγραφή σημείωσης
notes-deleted = Η σημείωση διαγράφηκε


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = Απάντηση αργότερα
reply-later-remove = Αφαίρεση από «Απάντηση αργότερα»
reply-later-added = { $n ->
    [one] Προστέθηκε στην «Απάντηση αργότερα»
   *[other] Προστέθηκαν { $n } στην «Απάντηση αργότερα»
}
reply-later-removed = { $n ->
    [one] Αφαιρέθηκε από την «Απάντηση αργότερα»
   *[other] Αφαιρέθηκαν { $n } από την «Απάντηση αργότερα»
}
# Over the pile's list.
reply-later-count = { $n ->
    [one] 1 προς απάντηση
   *[other] { $n } προς απάντηση
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = Απάντηση στη σειρά
reply-later-skip = Παράλειψη
reply-later-stop = Διακοπή
reply-later-all-answered = Απαντήθηκαν όλες
reply-later-empty-title = Τίποτα προς απάντηση
reply-later-empty-line = Οι συζητήσεις που βάζετε στην «Απάντηση αργότερα» περιμένουν εδώ.

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = Μήνυμα από { $sender }, { $when }
reading-message-draft-a11y = Πρόχειρο από { $sender }, { $when }
reading-attachments-a11y = Συνημμένα
reading-more-files = +{ $n } ακόμη
reading-more-files-a11y =
    { $n ->
        [one] Εμφάνιση { $n } ακόμη συνημμένου
       *[other] Εμφάνιση { $n } ακόμη συνημμένων
    }
reading-labels-a11y = Ετικέτες

reading-also-in = Επίσης σε { $accounts }

screener-ask = { $name }: σας γράφει για πρώτη φορά. Αποδοχή των μηνυμάτων;
screener-yes = Αποδοχή
screener-no = Αποκλεισμός
screener-yes-tip = Αποδοχή: τα μηνύματα θα πηγαίνουν στα Εισερχόμενα από εδώ και πέρα
screener-no-tip = Αποκλεισμός: τα μηνύματα θα πηγαίνουν στους «Αποκλεισμένους» από εδώ και πέρα
screener-let-in = { $name }: μπορεί πλέον να σας γράφει
screener-offline = Είστε εκτός σύνδεσης. Ο αποκλεισμός αποστολέα χρειάζεται σύνδεση.
screener-not-saved = Δεν ήταν δυνατή η αλλαγή αυτής της ρύθμισης.
scam-careful = Προσέξτε αυτό το email.
scam-title = Αυτό το μήνυμα μπορεί να είναι απάτη
scam-title-company = Αυτό ίσως δεν είναι από { $company }
scam-look-alike = Το μήνυμα ήρθε από { $domain }, που μοιάζει με { $like } αλλά είναι άλλος ιστότοπος.
scam-name-in-domain = Το μήνυμα ήρθε από { $domain }, που χρησιμοποιεί το όνομα του { $like } αλλά είναι άλλος ιστότοπος.
scam-other-ending = Το μήνυμα ήρθε από { $domain }, όχι από { $like }.
scam-claims-company = Το όνομα του αποστολέα είναι «{ $name }», αλλά το μήνυμα ήρθε από { $domain }.
scam-personal-mailbox = Το όνομα του αποστολέα είναι «{ $name }», αλλά το μήνυμα ήρθε από προσωπικό γραμματοκιβώτιο, { $address }.
scam-unreadable-sender = Το όνομα του αποστολέα είναι «{ $name }», αλλά η διεύθυνσή του δεν μπορεί να διαβαστεί.
scam-hosted-page = Ένας σύνδεσμος οδηγεί στο { $opens }, μια υπηρεσία όπου ο καθένας μπορεί να φτιάξει σελίδα.
scam-link-mismatch = Ένας σύνδεσμος δείχνει { $shown } αλλά ανοίγει { $opens }.
scam-link-look-alike = Ένας σύνδεσμος δείχνει { $shown } αλλά ανοίγει { $opens }, που απλώς μοιάζει με τον ίδιο ιστότοπο.
scam-opens-look-alike = Ένας σύνδεσμος ανοίγει { $opens }, φτιαγμένο να μοιάζει με { $like }.
scam-number-link = Ένας σύνδεσμος ανοίγει μια σκέτη αριθμητική διεύθυνση, { $opens }.
scam-known-name = { $name }: συνήθως γράφει από { $usual }, όχι από { $address }.
scam-failed-checks = Το μήνυμα ισχυρίζεται ότι είναι από { $domain }, αλλά απέτυχε στους ελέγχους που θα το αποδείκνυαν.
scam-address-in-name = Το όνομα του αποστολέα δείχνει μια διεύθυνση email που δεν είναι δική του: { $name }.
scam-risky-file = Το αρχείο { $name } μπορεί να βλάψει τον υπολογιστή σας.
scam-replies-elsewhere = Οι απαντήσεις πηγαίνουν σε άλλη διεύθυνση, { $address }.
scam-first-from-domain = Συνήθως δεν λαμβάνετε email από { $domain }.
scam-nameless = Το μήνυμα ήρθε από { $domain }, αλλά οι σύνδεσμοί του οδηγούν στο { $opens } και το κείμενο δεν αναφέρει κανένα από τα δύο.
scam-hidden-text = Το μήνυμα κρύβει πολύ κείμενο, ένα τέχνασμα για να περνά τα φίλτρα ανεπιθύμητων.
scam-impossible-address = Η διεύθυνση του αποστολέα, { $address }, δεν μπορεί να είναι πραγματική.
scam-odd-letters = Στο «{ $text }» κρύβονται αόρατα γράμματα ή γράμματα που μοιάζουν με άλλα.
scam-your-name = Το όνομα του αποστολέα δείχνει { $name }, που είναι δικό σας, αλλά το μήνυμα ήρθε από αλλού.
scam-mailbox-notice = Το μήνυμα αφορά το γραμματοκιβώτιό σας, αλλά τίποτα δεν δείχνει ότι το έστειλε ο πάροχος email σας.
scam-greets-by-address = Το μήνυμα σας προσφωνεί με τη διεύθυνση email σας, όχι με το όνομά σας.
scam-only-picture = Το μήνυμα είναι μόνο μια εικόνα και τίποτα δεν αποδεικνύει ποιος το έστειλε.
scam-to-spam = Μετακίνηση στα Ανεπιθύμητα
scam-trust = Εμπιστοσύνη στον αποστολέα
scam-link-title = Αυτός ο σύνδεσμος οδηγεί αλλού
scam-link-detail = Το κείμενο λέει { $shown }, αλλά ο σύνδεσμος ανοίγει { $opens }.
scam-link-stay = Να μην ανοίξει
scam-link-open = Άνοιγμα ούτως ή άλλως

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = Ιστορικό με { $name }
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = Εμφάνιση όλων
reading-person-none = Καμία άλλη συζήτηση
reading-person-about = Σχετικά με τον αποστολέα
reading-person-count =
    { $n ->
        [one] { $n } άλλη συζήτηση
       *[other] { $n } άλλες συζητήσεις
    }
reading-person-count-over = Πάνω από { $n } άλλες συζητήσεις
reading-person-show-in = Εμφάνιση πάντα σε
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }: { $text }
