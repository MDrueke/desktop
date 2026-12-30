# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Είστε εκτός σύνδεσης. Το Nimbra θα ενημερωθεί μόλις επανέλθει η σύνδεση.
errors-no-answer = Ο { $host } άργησε πολύ να απαντήσει. Δοκιμάστε ξανά σε λίγο.
errors-signed-out = Η σύνδεσή σας έληξε
errors-rate-limited = Το Gmail είναι απασχολημένο αυτή τη στιγμή (πάρα πολλά αιτήματα). Δοκιμάστε ξανά σε ένα λεπτό.
errors-busy = Ο διακομιστής αλληλογραφίας είναι απασχολημένος. Δοκιμάστε ξανά σε λίγο.
errors-other-mailbox = Δεν είναι ακόμη δυνατή η μετακίνηση μηνυμάτων μεταξύ ενός κοινόχρηστου γραμματοκιβωτίου και άλλου γραμματοκιβωτίου.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Αυτό το μήνυμα δεν έχει Message-ID, οπότε δεν μπορεί να μπει σε άλλον λογαριασμό.
errors-not-kept = Ο διακομιστής δέχτηκε αυτό το μήνυμα, αλλά δεν βρίσκεται σε αυτόν τον φάκελο.
errors-all-mail-hidden = Το Gmail δεν μπορεί να βγάλει μηνύματα από ένα γραμματοκιβώτιο όσο τα Όλα τα μηνύματα είναι κρυμμένα από το IMAP. Στις ρυθμίσεις του Gmail, στις Ετικέτες, ενεργοποιήστε την Εμφάνιση σε IMAP για τα Όλα τα μηνύματα.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Η Microsoft δεν σας επέτρεψε να ανοίξετε το { $address }. Ελέγξτε ότι έχετε πλήρη πρόσβαση σε αυτό και ότι το IMAP είναι ενεργό για αυτό (ο διαχειριστής σας μπορεί να ελέγξει και τα δύο). Μια νέα άδεια μπορεί να χρειαστεί έως μία ώρα για να λειτουργήσει.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Αυτή δεν είναι διεύθυνση email.
errors-shared-mailbox-own-address = Αυτή είναι η διεύθυνση του ίδιου του λογαριασμού. Προσθέστε ένα γραμματοκιβώτιο κοινόχρηστο με αυτόν.
errors-shared-mailbox-already-there = Αυτό το κοινόχρηστο γραμματοκιβώτιο υπάρχει ήδη.
errors-shared-mailbox-not-microsoft = Μόνο ένας λογαριασμός Microsoft μπορεί να ανοίξει κοινόχρηστο γραμματοκιβώτιο με αυτόν τον τρόπο.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Ένας λογαριασμός μπορεί να ανοίξει έως { $most } κοινόχρηστα γραμματοκιβώτια.
errors-shared-mailbox-no-id = Το Nimbra δεν μπόρεσε να το προσθέσει. Δοκιμάστε ξανά.
errors-may-have-arrived = Η απάντηση του Gmail δεν έφτασε. Ελέγξτε τη σύνδεσή σας.
errors-too-large = Αυτή η συνομιλία είναι πολύ μεγάλη για να ανοίξει στο Nimbra.
errors-draft-gone = Αυτό το πρόχειρο δεν υπάρχει πια στο Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] Το iCloud χρειάζεται εδώ συνθηματικό για συγκεκριμένη εφαρμογή, όχι το συνθηματικό του Λογαριασμού Apple σας.
       *[other] Το { $name } χρειάζεται εδώ συνθηματικό εφαρμογής, όχι το συνθηματικό του ίδιου του λογαριασμού.
    }
errors-auth-failed = Ο διακομιστής δεν δέχτηκε το όνομα χρήστη ή το συνθηματικό.
errors-smtp-turned-off = Συνδεθείτε ξανά στη Microsoft για να στέλνετε την αλληλογραφία αυτού του λογαριασμού: ο οργανισμός του έχει απενεργοποιήσει την αποστολή μέσω SMTP.
errors-needs-full-access = Η οριστική διαγραφή χρειάζεται μία ακόμη άδεια από την Google.
errors-needs-consent = Συνδεθείτε ξανά στη Microsoft για να εμφανιστεί η φωτογραφία του λογαριασμού.
errors-alias-not-an-address = Αυτή δεν είναι διεύθυνση email.
errors-alias-own-address = Αυτή είναι η διεύθυνση του ίδιου του λογαριασμού.
errors-alias-already-there = Αυτή η διεύθυνση υπάρχει ήδη.
# A background request stopped because what started it was paused.
errors-held = ένα αίτημα στο παρασκήνιο υποχώρησε
