# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Αποστολή…
sending-recovery-incomplete = Το Nimbra δεν μπόρεσε να ελέγξει όλα τα μηνύματα σε αναμονή. Δείτε τα Απεσταλμένα και τα Πρόχειρα πριν στείλετε ξανά.
sending-sent = Το μήνυμα στάλθηκε.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = Στάλθηκε το «{ $subject }», που περίμενε.
sending-copy-later = Ένα αντίγραφο φυλάσσεται και θα μπει στα Απεσταλμένα όταν το επιτρέψει ο διακομιστής.
sending-copy-unconfirmed = Δεν ήταν δυνατό να ελεγχθεί αν υπάρχει αντίγραφο στα Απεσταλμένα.
sending-copy-no-sent = Αυτός ο λογαριασμός δεν έχει φάκελο Απεσταλμένα, οπότε φυλάσσεται ένα αντίγραφο. Επιλέξτε έναν στις Ρυθμίσεις › Λογαριασμοί και το αντίγραφο θα μπει εκεί.
sending-choose-sent = Επιλογή φακέλου Απεσταλμένα

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Τα συνημμένα μεταφέρονται ακόμη στον λογαριασμό που επιλέξατε. Δοκιμάστε ξανά σε λίγο.
sending-empty = Γράψτε πρώτα θέμα ή μήνυμα.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = Το «{ $address }» δεν είναι έγκυρη διεύθυνση email.
sending-no-recipient = Προσθέστε τουλάχιστον έναν παραλήπτη.
sending-too-large = Τα συνημμένα μπορούν να είναι έως 25 MB συνολικά.
sending-sample-mode = Λειτουργία δείγματος: το μήνυμα δεν στάλθηκε πουθενά.
sending-not-connected = Αυτός ο λογαριασμός δεν είναι συνδεδεμένος. Δοκιμάστε ξανά σε λίγο.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Δεν στάλθηκε: { $error }

# Offline
sending-offline-queued = Είστε εκτός σύνδεσης. Το μήνυμα θα σταλεί μόλις επανέλθει η σύνδεση.
sending-offline-not-kept = Είστε εκτός σύνδεσης και το μήνυμα δεν μπορεί να φυλαχτεί σε αυτόν τον { -device }. Μην κλείσετε την εφαρμογή μέχρι να σταλεί.
sending-busy-queued = Ο διακομιστής αλληλογραφίας είναι απασχολημένος. Το μήνυμα θα σταλεί σε λίγο.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Η σύνδεση επανήλθε.
sending-back-online-kept =
    Η σύνδεση επανήλθε. Το «{ $subject }» { $unsure ->
        [yes] ίσως έχει ήδη σταλεί: ελέγξτε τα Απεσταλμένα
       *[no] δεν ήταν δυνατό να σταλεί
    }. { $saved ->
        [yes] Βρίσκεται στα Πρόχειρα.
       *[no] Φυλάσσεται σε αυτόν τον { -device }.
    }
sending-back-online-sent =
    { $n ->
        [one] Η σύνδεση επανήλθε. Στάλθηκε { $n } μήνυμα σε αναμονή.
       *[other] Η σύνδεση επανήλθε. Στάλθηκαν { $n } μηνύματα σε αναμονή.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] Η σύνδεση επανήλθε. Μία αλλαγή δεν ήταν δυνατό να γίνει στον διακομιστή.
       *[other] Η σύνδεση επανήλθε. { $n } αλλαγές δεν ήταν δυνατό να γίνουν στον διακομιστή.
    }

# A message that could not be sent.
sending-maybe-sent = Το «{ $subject }» ίσως έχει ήδη σταλεί: ελέγξτε τα Απεσταλμένα πριν το στείλετε ξανά.
sending-not-sent = Το «{ $subject }» δεν στάλθηκε.
sending-forwarded-gone = Το «{ $subject }» δεν στάλθηκε: το μήνυμα που προωθείται δεν υπάρχει πλέον στον διακομιστή, οπότε τα συνημμένα του αφαιρέθηκαν.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Βρίσκεται στα Πρόχειρα.
sending-why-kept = { $why } Φυλάσσεται σε αυτόν τον { -device }.
sending-why-lost = { $why } Δεν ήταν δυνατό να αποθηκευτεί πουθενά, οπότε θα χαθεί αν κλείσετε την εφαρμογή.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } Αυτό που γράφατε θα βρίσκεται στα Πρόχειρα μόλις συνδεθείτε.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] Το μήνυμα δεν θα σταλεί. Θα μπει στα Πρόχειρα μόλις επανέλθει η σύνδεση.
       *[other] Τα μηνύματα δεν θα σταλούν. Θα μπουν στα Πρόχειρα μόλις επανέλθει η σύνδεση.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Ένα μήνυμα
sending-quoted-subject = «{ $subject }»
sending-quit-writing = { $what } έμεινε ημιτελές.
sending-quit-unscheduled = { $what } δεν είχε προγραμματιστεί πριν κλείσει το Nimbra.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Αποθηκεύτηκε τοπικά και θα μπει στα Πρόχειρα μόλις απαντήσει ο διακομιστής.
