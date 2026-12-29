# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Γίνεται έλεγχος της αλληλογραφίας σας…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Αρχειοθέτηση όλων
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Άνοιγμα { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others = { $n } ακόμη:
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Γραμματοκιβώτιο
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Νέοι αποστολείς
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
        [one] και { $n } ακόμη μήνυμα
       *[other] και { $n } ακόμη μηνύματα
    }
# { $name } is a person or a company.
mcp-view-blocked = Αποκλείστηκε: { $name }
mcp-view-left-list = Η εγγραφή καταργήθηκε: { $name }
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Απαντήστε στο παράθυρο του Nimbra.
# The user said no there.
mcp-view-nothing-changed = Δεν άλλαξε τίποτα.
mcp-view-mailbox-empty = Δεν έμεινε τίποτα σε αυτό το γραμματοκιβώτιο.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Όλα έτοιμα
mcp-view-nothing-left = Δεν έμεινε τίποτα εδώ.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
        [one] { $n } μήνυμα επιστρέφει αργότερα.
       *[other] { $n } μηνύματα επιστρέφουν αργότερα.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Αρχειοθετήθηκε: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name }: επιστρέφει { $when }
mcp-view-archived-all =
    { $n ->
        [one] Αρχειοθετήθηκε { $n } μήνυμα
       *[other] Αρχειοθετήθηκαν { $n } μηνύματα
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Ορισμένα μηνύματα δεν ήταν δυνατό να αρχειοθετηθούν.
mcp-view-file-opened = Το { $file } είναι ανοιχτό στον υπολογιστή σας.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Απάντησε στο μήνυμα που επέλεξα στη λίστα του Nimbra
# The assistant's app can't take that message.
mcp-view-ask-yourself = Ζητήστε στη συζήτηση να απαντηθεί αυτό το μήνυμα.
mcp-view-opening = Άνοιγμα…
mcp-view-cut = Το υπόλοιπο μήνυμα βρίσκεται στο Nimbra.

## The draft

mcp-view-writing = Γράφεται το πρόχειρο…
mcp-view-no-subject = Χωρίς θέμα
# For screen readers: the text field.
mcp-view-draft-text = Κείμενο του πρόχειρου
# { $address } is the account it is sent from.
mcp-view-from = Από { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Αφαίρεση { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Άνοιγμα στο Nimbra
mcp-view-opened-in-nimbra = Ανοιχτό στη σύνταξη του Nimbra.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Επεξεργασία εδώ
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = Η υπογραφή και το μήνυμα σε παράθεση μπαίνουν από κάτω.
mcp-view-signed = Η υπογραφή μπαίνει από κάτω.
mcp-view-quoted = Το μήνυμα σε παράθεση μπαίνει από κάτω.
# What became of the draft.
mcp-view-made = Το πρόχειρο δημιουργήθηκε και βρίσκεται στο Nimbra.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Το πρόχειρο δημιουργήθηκε. Στείλτε το από το Nimbra.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Το πρόχειρο δημιουργήθηκε. Στείλτε το από το Nimbra στον υπολογιστή σας.
mcp-view-edits = Οι αλλαγές σας στέλνονται μαζί με το μήνυμα. Αν το ανοίξετε, διατηρούνται στο Nimbra.
mcp-view-edited = Άλλαξε εδώ
mcp-view-confirm-there = Αναμονή για την επιβεβαίωσή σας στο Nimbra…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Επιβεβαιώθηκε: το Nimbra το στέλνει.
mcp-view-sent = Στάλθηκε.
mcp-view-not-sent = Δεν στάλθηκε.
mcp-view-deleted = Το πρόχειρο διαγράφηκε.
mcp-view-gone = Αυτό το πρόχειρο έχει σταλεί, διαγραφεί ή ανοιχτεί στο Nimbra.
mcp-view-scheduled = Προγραμματίστηκε στο Nimbra: ακυρώστε το εκεί για να το αλλάξετε.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Στο μεταξύ, αυτό το πρόχειρο άλλαξε αλλού.
mcp-view-see-theirs = Εμφάνιση του νέου
mcp-view-keep-mine = Διατήρηση του δικού μου

## When something doesn't work

mcp-view-failed = Δεν πέτυχε. Δοκιμάστε ξανά σε λίγο ή κάντε το στο Nimbra.
mcp-view-error-level = Αυτός ο λογαριασμός δεν το επιτρέπει. Μπορείτε να το αλλάξετε στις Ρυθμίσεις › Βοηθοί MCP.
mcp-view-error-busy = Το Nimbra είναι απασχολημένο. Δοκιμάστε ξανά σε λίγο.
mcp-view-error-too-many = Πάρα πολλά αιτήματα ταυτόχρονα. Δοκιμάστε ξανά σε ένα λεπτό.
mcp-view-error-asking = Το Nimbra σάς ρωτά κάτι άλλο. Απαντήστε πρώτα σε αυτό.
mcp-view-error-open = Κάτι άλλο είναι ανοιχτό στο Nimbra. Ολοκληρώστε το ή κλείστε το πρώτα.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Κανείς δεν περιμένει πια απάντηση εκεί.
