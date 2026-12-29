# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Συνδρομές
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Διαχείριση συνδρομών
subscriptions-reading = Γίνεται έλεγχος της αλληλογραφίας σας…
subscriptions-none = Δεν υπάρχουν ενημερωτικά δελτία στην αλληλογραφία που διατηρείται σε αυτόν τον υπολογιστή.

## The page's parts

subscriptions-by-hand = Για ολοκλήρωση με το χέρι
subscriptions-waiting = Σε εξέλιξη
subscriptions-left = Η εγγραφή καταργήθηκε
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } από { $n }
subscriptions-left-before = Καταργήθηκαν νωρίτερα
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = Δεν ανοίχτηκαν ποτέ
subscriptions-part-others = Οι υπόλοιποι
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = Εμφανιζόμενο γραμματοκιβώτιο

## The senders, to tick

subscriptions-picked = Επιλεγμένα: { $n }
subscriptions-pick-none = Αποεπιλογή όλων
# Beside a sender: how many emails it sent, how many of them were opened, or how many were
# already read when Nimbra began to count.
subscriptions-emails = { $n } email
subscriptions-opened = Ανοίχτηκαν { $opened } από { $n }
subscriptions-marked-read = Επισημάνθηκαν ως αναγνωσμένα { $read } από { $n }
subscriptions-keep = Διατήρηση
subscriptions-kept = Διατηρήθηκε

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } επιλεγμένος αποστολέας
       *[other] { $n } επιλεγμένοι αποστολείς
    }
# Under the one above: how many of them write to a mailbox ("2 in Work"), or to how many
# mailboxes.
subscriptions-in = { $account }: { $n }
subscriptions-in-mailboxes =
    { $n ->
        [one] σε { $n } γραμματοκιβώτιο
       *[other] σε { $n } γραμματοκιβώτια
    }
subscriptions-ask =
    { $n ->
        [one] Κατάργηση εγγραφής από { $n } αποστολέα;
       *[other] Κατάργηση εγγραφής από { $n } αποστολείς;
    }
subscriptions-ask-now =
    { $n ->
        [one] { $n } αίτημα φεύγει αμέσως.
       *[other] { $n } αιτήματα φεύγουν αμέσως.
    }
# Those that only take it on their website or by email.
subscriptions-ask-hand =
    { $n ->
        [one] { $n } μένει να ολοκληρώσετε με το χέρι.
       *[other] { $n } μένουν να ολοκληρώσετε με το χέρι.
    }
subscriptions-archive =
    { $n ->
        [one] Αρχειοθέτηση και { $n } συζήτησής τους στα εισερχόμενα
       *[other] Αρχειοθέτηση και { $n } συζητήσεών τους στα εισερχόμενα
    }
# How many senders have answered, of all those asked.
subscriptions-answers =
    { $n ->
        [one] { $n } απάντηση από { $all }
       *[other] { $n } απαντήσεις από { $all }
    }

## What came of it, beside a sender

subscriptions-sent = Το αίτημα στάλθηκε
subscriptions-accepted = Το αίτημα έγινε δεκτό
subscriptions-done-by-hand = Έγινε με το χέρι
subscriptions-watch = Ένας αποστολέας που σας γράφει ακόμη μετά από τρεις ημέρες επιστρέφει στην κορυφή.

## To finish by hand: why, and the buttons

subscriptions-why-page = Το δέχεται μόνο στον ιστότοπό του
subscriptions-why-email = Το δέχεται μόνο με email
subscriptions-why-refused = Απέρριψε το αυτόματο αίτημα
subscriptions-why-unreached = Το Nimbra δεν μπόρεσε να συνδεθεί
subscriptions-why-unsure = Το Nimbra έκλεισε πριν από την απάντηση
subscriptions-why-still-writes = Σας γράφει ακόμη μετά την κατάργηση
subscriptions-opened-page = Ανοίξατε τη σελίδα του. Ολοκληρώθηκε;
subscriptions-opened-email = Ετοιμάσατε το email. Στάλθηκε;
subscriptions-open-page = Άνοιγμα της σελίδας
subscriptions-reopen-page = Άνοιγμα ξανά
subscriptions-prepare-email = Προετοιμασία του email
subscriptions-again = Δοκιμάστε ξανά
subscriptions-done = Ολοκληρώθηκε
subscriptions-stay = Διατήρηση εγγραφής: { $name }

## Once all have answered, when the page is closed

subscriptions-left-many =
    { $n ->
        [one] { $n } αποστολέας δέχτηκε το αίτημά σας.
       *[other] { $n } αποστολείς δέχτηκαν το αίτημά σας.
    }
subscriptions-not-left-many =
    { $n ->
        [one] { $n } αποστολέας μένει να ολοκληρωθεί με το χέρι, στις Συνδρομές.
       *[other] { $n } αποστολείς μένουν να ολοκληρωθούν με το χέρι, στις Συνδρομές.
    }
