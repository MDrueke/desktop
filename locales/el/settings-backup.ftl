# Settings › General › Backup

settings-backup = Αντίγραφο ασφαλείας
settings-backup-title = Αντίγραφο ασφαλείας ρυθμίσεων
# Shown under the buttons until one is used.
settings-backup-detail = Προτιμήσεις, λογαριασμοί, υπογραφές, πρότυπα, φίλτρα, διευθύνσεις, σημειώσεις, χρώματα ετικετών, κανόνες χρωμάτων, έξυπνα γραμματοκιβώτια, συντομεύσεις, γρήγορες ενέργειες και ενέργειες σάρωσης, σε ένα αρχείο. Οι κανόνες χρωμάτων και τα έξυπνα γραμματοκιβώτια περιέχουν τις διευθύνσεις και τις λέξεις που τους δώσατε. Οι κωδικοί, οι συνδέσεις και τα μηνύματα δεν περιλαμβάνονται. Το αρχείο δεν είναι κρυπτογραφημένο.
settings-backup-export = Εξαγωγή…

# The settings as a file someone edits by hand.
settings-file-title = Αρχείο ρυθμίσεων
settings-file-detail = Οι προτιμήσεις και οι συντομεύσεις σας σε μορφή JSON, για επεξεργασία ή για να τις έχετε μαζί με τα άλλα αρχεία διαμόρφωσής σας. Ό,τι αλλάζετε σε αυτό ισχύει μόλις επιστρέψετε στο Nimbra. Οι λογαριασμοί δεν περιλαμβάνονται.
settings-file-open = Άνοιγμα αρχείου
settings-file-not-an-object = δεν περιέχει ρυθμίσεις
settings-file-not-read = Δεν ήταν δυνατή η ανάγνωση του αρχείου ρυθμίσεων και δεν άλλαξε τίποτα: { $error }
settings-file-not-made = Δεν ήταν δυνατή η δημιουργία του αρχείου ρυθμίσεων: { $error }
settings-file-not-saved = Δεν ήταν δυνατή η αποθήκευση του αρχείου ρυθμίσεων, οπότε δεν περιέχει όσα αλλάξατε στις Ρυθμίσεις: { $error }
settings-backup-import = Εισαγωγή…
# The button of the system's Open dialog.
settings-backup-import-prompt = Εισαγωγή
# { $error } is the system's reason, in English.
settings-backup-not-made = Δεν ήταν δυνατή η δημιουργία του αντιγράφου ασφαλείας: { $error }
# { $name } is the file's name.
settings-backup-saved = Αποθηκεύτηκε ως «{ $name }». Φυλάξτε το κάπου ασφαλές.
settings-backup-saved-without-filters = Τα φίλτρα των { $accounts } δεν ήταν δυνατό να διαβαστούν, οπότε δεν περιλαμβάνονται.
settings-backup-not-saved = Δεν ήταν δυνατή η αποθήκευση του «{ $name }»: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Δεν ήταν δυνατό το άνοιγμά του: { $error }
settings-backup-not-read = Δεν ήταν δυνατή η ανάγνωσή του: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Εισήχθη από το «{ $name }».
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Συνδεθείτε στα { $accounts } από την πλαϊνή στήλη.
settings-backup-imported-templates-skipped =
    { $n ->
        [one] { $n } πρότυπο δεν ήταν δυνατό να προστεθεί.
       *[other] { $n } πρότυπα δεν ήταν δυνατό να προστεθούν.
    }
settings-backup-imported-filters-skipped =
    { $n ->
        [one] { $n } φίλτρο δεν ήταν δυνατό να προστεθεί.
       *[other] { $n } φίλτρα δεν ήταν δυνατό να προστεθούν.
    }
settings-backup-imported-filters-failed = Τα φίλτρα των { $accounts } δεν ήταν δυνατό να προστεθούν.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] Εισήχθη από το «{ $name }». Προσθέστε το { $accounts } και κάντε ξανά εισαγωγή για να επανέλθουν οι υπογραφές του.
       *[other] Εισήχθη από το «{ $name }». Προσθέστε τα { $accounts } και κάντε ξανά εισαγωγή για να επανέλθουν οι υπογραφές τους.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by the
# separator below.
settings-backup-list = { $rest } και { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Αντικατάσταση των ρυθμίσεών σας;
settings-backup-replace = Αντικατάσταση
# { $name } is the file's name.
settings-backup-replace-detail = Οι προτιμήσεις, οι κανόνες χρωμάτων, τα έξυπνα γραμματοκιβώτια, οι συντομεύσεις, οι γρήγορες ενέργειες και οι ενέργειες σάρωσης γίνονται αυτές του «{ $name }».
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Οι προτιμήσεις, οι κανόνες χρωμάτων, τα έξυπνα γραμματοκιβώτια, οι συντομεύσεις, οι γρήγορες ενέργειες και οι ενέργειες σάρωσης γίνονται αυτές του «{ $name }», όπως και οι υπογραφές, οι διευθύνσεις και τα χρώματα ετικετών για: { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] Το { $accounts } δεν υπάρχει σε αυτόν τον { -device }: προσθέστε το και κάντε ξανά εισαγωγή για να επανέλθουν οι υπογραφές του.
       *[other] Τα { $accounts } δεν υπάρχουν σε αυτόν τον { -device }: προσθέστε τα και κάντε ξανά εισαγωγή για να επανέλθουν οι υπογραφές τους.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Προσθέτει επίσης τα { $accounts }, αποσυνδεδεμένα: συνδεθείτε μόλις ολοκληρωθεί.
settings-backup-replace-spaces =
    { $n ->
        [one] Ο { $n } χώρος του αντικαθιστά τους δικούς σας.
       *[other] Οι { $n } χώροι του αντικαθιστούν τους δικούς σας.
    }
settings-backup-replace-templates =
    { $n ->
        [one] Προσθέτει { $n } πρότυπο στα δικά σας.
       *[other] Προσθέτει { $n } πρότυπα στα δικά σας.
    }
settings-backup-replace-filters =
    { $n ->
        [one] Προσθέτει { $n } φίλτρο στα δικά σας.
       *[other] Προσθέτει { $n } φίλτρα στα δικά σας.
    }
settings-backup-replace-filters-trash =
    { $n ->
        [one] { $n } από αυτά μετακινεί μηνύματα στον κάδο.
       *[other] { $n } από αυτά μετακινούν μηνύματα στον κάδο.
    }
