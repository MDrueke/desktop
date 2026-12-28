# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Αυτή η έκδοση δεν ενημερώνεται μόνη της.
system-update-not-here-notice = Αυτή η έκδοση δεν ενημερώνεται μόνη της. Κατεβάστε το Nimbra από το nimbra.me για ενημερώσεις.
system-update-checking = Έλεγχος για ενημερώσεις…
# Linux: while the system installs the newer version.
system-update-installing = Ενημέρωση…
# $version is the new version's number, as "1.4.0".
system-update-ready = Το Nimbra { $version } είναι έτοιμο.
system-update-available = Το Nimbra { $version } είναι διαθέσιμο.
system-update-current = Το Nimbra είναι ενημερωμένο.
system-update-check-failed = Δεν ήταν δυνατός ο έλεγχος για ενημερώσεις.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Δεν ήταν δυνατός ο έλεγχος για ενημερώσεις: { $error }.
system-update-install-failed = Δεν ήταν δυνατή η ενημέρωση.
system-update-install-failed-notice = Δεν ήταν δυνατή η ενημέρωση του Nimbra: { $error }.
# The update's card.
system-update-card-checking = Έλεγχος για ενημερώσεις…
system-update-card-current = Ήδη ενημερωμένο
system-update-card-ready = Το Nimbra { $version } είναι έτοιμο. Κάντε επανεκκίνηση για ενημέρωση.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = η έκδοση της ενημέρωσης δεν είναι έγκυρη
system-update-error-not-ours = η ενημέρωση δεν προέρχεται από τις εκδόσεις του Nimbra
system-update-error-no-checksum = η ενημέρωση δεν έχει έγκυρο άθροισμα ελέγχου
system-update-error-not-here = αυτή η έκδοση δεν ενημερώνεται μόνη της
system-update-error-not-bundle = δεν εκτελείται από το Nimbra.app
system-update-error-asking = ερώτηση για την πιο πρόσφατη έκδοση
system-update-error-reading = ανάγνωση της πιο πρόσφατης έκδοσης
system-update-error-no-folder = δεν υπάρχει φάκελος
system-update-error-folder = το Nimbra δεν μπορεί να ενημερωθεί στον φάκελο { $folder }
system-update-error-no-home = δεν υπάρχει αρχικός φάκελος
system-update-error-making-folder = δημιουργία του φακέλου ενημέρωσης
system-update-error-too-large = η ενημέρωση είναι πολύ μεγάλη
system-update-error-damaged = η ενημέρωση είναι κατεστραμμένη (το άθροισμα ελέγχου δεν ταιριάζει)
system-update-error-not-signed = η ενημέρωση δεν είναι υπογεγραμμένη από το Nimbra
system-update-error-not-notarized = η ενημέρωση δεν έχει επικυρωθεί (notarized)
system-update-error-wrong-version = η ενημέρωση δεν είναι η έκδοση { $version }
system-update-error-quarantine = άρση της καραντίνας της ενημέρωσης
system-update-error-system-installs = αυτό το σύστημα εγκαθιστά τις ενημερώσεις μόνο του
system-update-error-downloading = λήψη της ενημέρωσης
system-update-error-saving = αποθήκευση της ενημέρωσης
system-update-error-not-deb = μόνο το Nimbra από πακέτο .deb μπορεί να εγκαταστήσει ενημερώσεις
system-update-error-reaching-system = επικοινωνία με το σύστημα
system-update-error-not-in-source = το Nimbra { $version } δεν υπάρχει ακόμη στην πηγή πακέτων. Δοκιμάστε ξανά σε λίγα λεπτά
system-update-error-not-installed = το σύστημα δεν εγκατέστησε το Nimbra { $version }
system-update-error-no-packagekit = το PackageKit δεν είναι διαθέσιμο ({ $error }). Ενημερώστε το Nimbra από την Ενημέρωση λογισμικού
system-update-error-asking-packagekit = ερώτηση στο PackageKit
system-update-error-listening-packagekit = ακρόαση του PackageKit
system-update-error-asking-packagekit-to = αίτημα στο PackageKit για { $method }
system-update-error-reading-packagekit = ανάγνωση του PackageKit
system-update-error-unfinished = το σύστημα δεν ολοκλήρωσε την ενημέρωση
system-update-error-packagekit-stopped = το PackageKit σταμάτησε πριν ολοκληρωθεί η ενημέρωση
system-update-error-reaching-packagekit = επικοινωνία με το PackageKit

# A mailto: link opened from another app.
system-mailto-invalid = Αυτός ο σύνδεσμος email δεν είναι έγκυρος.
system-mailto-busy = Ολοκληρώστε ή κλείστε το μήνυμα που γράφετε και ανοίξτε ξανά τον σύνδεσμο.
system-link-not-found = Το Nimbra δεν βρήκε αυτό το email στους λογαριασμούς σας.
system-link-not-understood = Το Nimbra δεν μπορεί να ανοίξει αυτόν τον σύνδεσμο.
system-eml-unreadable = Το Nimbra δεν μπορεί να ανοίξει το { $name }: δεν είναι email που μπορεί να διαβάσει.
system-eml-too-big = Το { $name } είναι πολύ μεγάλο για να ανοίξει ως email.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Άνοιγμα
system-notification-archive = Αρχειοθέτηση
system-notification-mark-read = Σήμανση ως αναγνωσμένου
system-notification-trash = Διαγραφή
system-notification-mark-read-failed = Δεν ήταν δυνατή η σήμανση του μηνύματος ως αναγνωσμένου.
system-notification-archive-failed = Δεν ήταν δυνατή η αρχειοθέτηση του μηνύματος.
system-notification-trash-failed = Δεν ήταν δυνατή η διαγραφή του μηνύματος.
system-notification-code-copied = Ο κωδικός επαλήθευσης αντιγράφηκε
system-notification-code-failed = Δεν ήταν δυνατή η αντιγραφή του κωδικού.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Το Nimbra δεν μπορεί να κρατήσει τα μη απεσταλμένα μηνύματά σας: δεν μπορεί να διαβάσει το κλειδί του στην Κλειδοθήκη. Κάντε ξανά έξοδο για να κλείσει και να χαθούν.
        [windows] Το Nimbra δεν μπορεί να κρατήσει τα μη απεσταλμένα μηνύματά σας: δεν μπορεί να διαβάσει το κλειδί του στη Διαχείριση διαπιστευτηρίων. Κάντε ξανά έξοδο για να κλείσει και να χαθούν.
       *[linux] Το Nimbra δεν μπορεί να κρατήσει τα μη απεσταλμένα μηνύματά σας: δεν μπορεί να διαβάσει το κλειδί του στην κλειδοθήκη. Κάντε ξανά έξοδο για να κλείσει και να χαθούν.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Το άνοιγμα κατά τη σύνδεση λειτουργεί από το Nimbra.app.
system-login-item-needs-macos-13 = Το άνοιγμα κατά τη σύνδεση χρειάζεται macOS 13 ή νεότερο.
system-login-item-unavailable = Το άνοιγμα κατά τη σύνδεση δεν είναι διαθέσιμο.
system-login-item-refused-macos = Το macOS δεν επέτρεψε στο Nimbra να ανοίγει κατά τη σύνδεση. Ελέγξτε τις Ρυθμίσεις συστήματος › Γενικά › Στοιχεία σύνδεσης.
system-login-item-off-failed = Δεν ήταν δυνατή η απενεργοποίηση του ανοίγματος κατά τη σύνδεση.
system-login-item-macos-only = Το άνοιγμα κατά τη σύνδεση είναι διαθέσιμο μόνο στο macOS προς το παρόν.
# Linux.
system-login-item-no-settings-folder = Δεν βρέθηκε ο φάκελος ρυθμίσεών σας.
system-login-item-no-program = Δεν βρέθηκε το αρχείο προγράμματος του Nimbra.
system-login-item-save-failed = Δεν ήταν δυνατή η αποθήκευση του στοιχείου σύνδεσης.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Το Nimbra δεν είναι εγκατεστημένο για αυτή την επιφάνεια εργασίας.
system-mail-app-failed = Δεν ήταν δυνατό να οριστεί το Nimbra ως προεπιλεγμένη εφαρμογή αλληλογραφίας.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = { $n } μη αναγνωσμένα

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Το Nimbra είναι ελεύθερο λογισμικό με την άδεια GNU General Public License v3.0 ή νεότερη, ΧΩΡΙΣ ΚΑΜΙΑ ΑΠΟΛΥΤΩΣ ΕΓΓΥΗΣΗ. Ο πηγαίος κώδικάς του βρίσκεται στον παρακάτω σύνδεσμο. Βασίζεται στο GPUI και σε άλλες βιβλιοθήκες ανοιχτού κώδικα, η καθεμία με τη δική της άδεια.
system-about-source-code = Πηγαίος κώδικας
system-about-license = Άδεια
system-about-changelog = Αρχείο αλλαγών

# A mailbox that took more than a minute to load.
system-checking-too-slow = Ο διακομιστής αλληλογραφίας άργησε πολύ να απαντήσει. Κάντε ανανέωση για να δοκιμάσετε ξανά.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Άνοιγμα του Nimbra
tray-check = Έλεγχος για νέα μηνύματα
tray-quit = Έξοδος από το Nimbra
tray-still-running = Το Nimbra εκτελείται ακόμη
tray-still-running-detail = Ελέγχει για νέα μηνύματα και σας ειδοποιεί. Ανοίξτε ξανά το Nimbra για να επανέλθει το παράθυρο ή πατήστε { -mod }Q σε αυτό για έξοδο.
