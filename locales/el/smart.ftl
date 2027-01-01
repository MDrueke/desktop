# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = ΕΞΥΠΝΑ ΓΡΑΜΜΑΤΟΚΙΒΩΤΙΑ
smart-new = Νέο έξυπνο γραμματοκιβώτιο
smart-edit = Επεξεργασία έξυπνου γραμματοκιβωτίου…
smart-delete = Διαγραφή έξυπνου γραμματοκιβωτίου

smart-title-new = Νέο έξυπνο γραμματοκιβώτιο
smart-title-edit = Επεξεργασία έξυπνου γραμματοκιβωτίου
smart-name = Όνομα
smart-name-hint = Όνομα έξυπνου γραμματοκιβωτίου
# Before and after the choice between any and all.
smart-match-before = Περιέχει μηνύματα που πληρούν
smart-match-after = τις ακόλουθες συνθήκες:
smart-match = Πόσες από τις συνθήκες πρέπει να ισχύουν
smart-any = τουλάχιστον μία από
smart-all = όλες
smart-field = Τι ελέγχεται
smart-how = Πώς πρέπει να ταιριάζει
smart-value = Τιμή
smart-value-hint = Τιμή
smart-choose = Επιλογή…
# After a number of days.
smart-days = ημέρες
smart-condition-a11y = Συνθήκη { $n }
smart-remove = Αφαίρεση συνθήκης { $n }
smart-add = Προσθήκη συνθήκης
smart-include-trash = Να περιλαμβάνονται μηνύματα από τον Κάδο
smart-include-sent = Να περιλαμβάνονται μηνύματα από τα Απεσταλμένα
smart-save = Αποθήκευση
smart-too-long = Αυτό είναι πάρα πολύ για μία αναζήτηση. Αφαιρέστε μια συνθήκη ή συντομεύστε μία.

## Settings › Smart mailboxes

settings-tab-smart = Έξυπνα γραμματοκιβώτια
settings-smart-what = Εμφανίζει τα μηνύματα που πληρούν τις συνθήκες του, όπου κι αν βρίσκονται. Τίποτα δεν μετακινείται.
settings-smart-none = Κανένα έξυπνο γραμματοκιβώτιο
settings-smart-how = Για να δημιουργήσετε ένα, επιλέξτε Νέο έξυπνο γραμματοκιβώτιο ή πατήστε το + στην πλαϊνή στήλη.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Τουλάχιστον μία από: { $conditions }
settings-smart-all = Όλες: { $conditions }
settings-smart-delete-detail = Τα μηνύματα που εμφανίζει μένουν εκεί που είναι.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Εισαγωγή από το Apple Mail
smart-import-what = Φέρνει τα έξυπνα γραμματοκιβώτια που έχετε στο Mail σε αυτό το Mac.
smart-import-choose = Εισαγωγή…
# The button of the window a file is chosen in.
smart-import-prompt = Εισαγωγή
smart-imported = { $n ->
    [one] Εισήχθη ένα έξυπνο γραμματοκιβώτιο από το Apple Mail.
   *[other] Εισήχθησαν { $n } έξυπνα γραμματοκιβώτια από το Apple Mail.
}
smart-import-none = Το Apple Mail δεν έχει έξυπνο γραμματοκιβώτιο που να μην υπάρχει ήδη εδώ.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Παραλείφθηκαν, λόγω συνθήκης που δεν έχει το Nimbra: { $names }.
smart-import-unreadable = Αυτό το αρχείο δεν περιέχει τα έξυπνα γραμματοκιβώτια του Apple Mail. Επιλέξτε το SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Επιλέξτε το SyncedSmartMailboxes.plist στο ~/Library/Mail/V10/MailData. Ο φάκελος Library είναι κρυφός: πατήστε ⇧⌘G και πληκτρολογήστε τη διαδρομή.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = Αυτό είναι το αντίγραφο που διατηρεί το iCloud και μπορεί να είναι λίγο παλιότερο. Επιλέξτε το αρχείο του ίδιου του Mail για να χρησιμοποιηθεί εκείνο.
smart-import-file = Επιλογή αρχείου…

## What a condition looks at

smart-field-message = Ολόκληρο το μήνυμα
smart-field-from = Από
smart-field-recipient = Οποιοσδήποτε παραλήπτης
smart-field-subject = Θέμα
smart-field-received = Ημερομηνία λήψης
smart-field-account = Λογαριασμός
smart-field-flagged = Μήνυμα με αστέρι
smart-field-unflagged = Μήνυμα χωρίς αστέρι
smart-field-read = Αναγνωσμένο μήνυμα
smart-field-unread = Μη αναγνωσμένο μήνυμα
smart-field-in-mailbox = Μήνυμα στο γραμματοκιβώτιο
smart-field-not-in-mailbox = Μήνυμα εκτός γραμματοκιβωτίου
smart-field-attachments = Περιέχει συνημμένα
smart-field-attachment-name = Όνομα συνημμένου

## How it matches

smart-how-contains = περιέχει
smart-how-contains-not = δεν περιέχει
smart-how-begins = αρχίζει με
smart-how-ends = τελειώνει με
smart-how-is = ισούται με
smart-how-is-not = δεν είναι
smart-how-today = είναι σήμερα
smart-how-within = είναι στις τελευταίες
smart-how-not-within = δεν είναι στις τελευταίες
