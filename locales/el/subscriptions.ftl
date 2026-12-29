# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Συνδρομές
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Διαχείριση συνδρομών
subscriptions-reading = Γίνεται έλεγχος της αλληλογραφίας σας…
subscriptions-none = Δεν υπάρχουν ενημερωτικά δελτία στην αλληλογραφία που διατηρείται σε αυτόν τον υπολογιστή.
subscriptions-counted-since = Μετρά όσα ανοίγετε στο Nimbra σε αυτόν τον υπολογιστή, από { $date }. Ένα email που σημειώθηκε ως αναγνωσμένο χωρίς να ανοιχτεί δεν μετρά.

## The page's parts

subscriptions-by-hand = Για ολοκλήρωση με το χέρι
subscriptions-waiting = Σε εξέλιξη
subscriptions-left = Η εγγραφή καταργήθηκε
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } από { $n }
subscriptions-still = Ακόμη εγγεγραμμένοι
subscriptions-left-before = Καταργήθηκαν νωρίτερα
subscriptions-senders =
    { $n ->
        [one] { $n } αποστολέας
       *[other] { $n } αποστολείς
    }

## The senders, to tick

subscriptions-pick = Επιλέξτε όσους θέλετε να αφήσετε.
subscriptions-picked = Επιλεγμένα: { $n }
subscriptions-pick-none = Αποεπιλογή όλων
# A button: ticks every sender with no email opened in Nimbra on this computer.
subscriptions-pick-unopened =
    { $n ->
        [one] Επιλογή του { $n } που δεν ανοίχτηκε εδώ
       *[other] Επιλογή των { $n } που δεν ανοίχτηκαν εδώ
    }
# Under a sender's name: how many emails, and the account they come to.
subscriptions-row = { $n } email · { $account }
# How many of a sender's emails were opened, under a bar.
subscriptions-never = Δεν ανοίχτηκε ποτέ
subscriptions-some = { $opened } από { $n }
subscriptions-not-counted = Δεν μετρήθηκε ακόμη
subscriptions-keep = Διατήρηση
subscriptions-kept = Διατηρήθηκε

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } επιλεγμένος αποστολέας
       *[other] { $n } επιλεγμένοι αποστολείς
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
