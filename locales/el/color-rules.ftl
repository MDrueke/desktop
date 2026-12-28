# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Χρώμα: { $color }

## The colors

color-rules-red = κόκκινο
color-rules-orange = πορτοκαλί
color-rules-yellow = κίτρινο
color-rules-green = πράσινο
color-rules-teal = γαλαζοπράσινο
color-rules-blue = μπλε
color-rules-purple = μωβ
color-rules-pink = ροζ

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Χρωματισμός παρόμοιων μηνυμάτων…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Χρωματισμός μηνυμάτων
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Ποια μηνύματα να χρωματιστούν
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = Από { $address }
color-rules-from-domain = Από οποιονδήποτε στο { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = Με αυτό το θέμα…
# The name of that field, and its hint while it is empty.
color-rules-subject = Λέξεις στο θέμα
# Over the eight colors.
color-rules-color = Χρώμα
# Opens the full form for a rule.
color-rules-more = Περισσότερες επιλογές…
color-rules-add = Προσθήκη κανόνα
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Ενημέρωση κανόνα
color-rules-update-note = Ενημερώνει έναν κανόνα που έχετε ήδη, τον ενεργοποιεί και τον μεταφέρει στην κορυφή.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Πώς επιλέγονται τα μηνύματα
color-rules-form = Φόρμα
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Νέος κανόνας χρώματος
color-rules-title-edit = Επεξεργασία κανόνα χρώματος
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Σύνταξη αναζήτησης
# Over the conditions: mail has to meet every one of them.
color-rules-all = Να ισχύουν όλα αυτά
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Συνθήκη { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Τι ελέγχεται
color-rules-match-a11y = Πώς πρέπει να ταιριάζει
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Τομέας αποστολέα
color-rules-field-sender = Αποστολέας
color-rules-field-subject = Θέμα
color-rules-field-label = Ετικέτα
color-rules-field-attachment = Συνημμένο
# Whether the mail is unread or read.
color-rules-field-status = Κατάσταση
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = είναι
color-rules-is-not = δεν είναι
# Between "Subject" and words in it.
color-rules-contains = περιέχει
color-rules-contains-not = δεν περιέχει
# After "Attachment": the mail has one, or has none.
color-rules-has = υπάρχει
color-rules-has-none = δεν υπάρχει
# After "Status": the mail is unread, or is read.
color-rules-unread = μη αναγνωσμένο
color-rules-read = αναγνωσμένο
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = onoma@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Επιλέξτε ετικέτα
color-rules-no-labels = Δεν υπάρχουν ακόμη ετικέτες
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Πληκτρολογήστε ολόκληρη διεύθυνση, όπως onoma@example.com. Για όλους σε έναν τομέα, επιλέξτε «Τομέας αποστολέα».
# Under a domain that is not one.
color-rules-not-a-domain = Πληκτρολογήστε έναν τομέα, όπως example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Αφαίρεση συνθήκης { $n }
color-rules-add-condition = Προσθήκη συνθήκης
# Over the field for search text, and its name.
color-rules-same-syntax = Ίδια σύνταξη με την αναζήτηση
# Under that field.
color-rules-search-unread = Αυτό δεν διαβάζεται ως αναζήτηση, οπότε δεν μπορεί να αποθηκευτεί.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Το κείμενο αναζήτησης ταιριάζει και με τμήματα ονομάτων και διευθύνσεων, οπότε μπορεί να χρωματίσει περισσότερα μηνύματα από τη φόρμα.
color-rules-search-never = Ένα μέρος του δεν μπορεί να ελεγχθεί από τη λίστα, οπότε ο κανόνας δεν θα χρωματίσει τίποτα.
color-rules-search-later = Ορισμένες γραμμές παίρνουν χρώμα μόνο αφού φορτωθούν τα μηνύματά τους.
color-rules-search-partial = Οι απλές λέξεις αναζητούνται σε άτομα, θέματα και προεπισκοπήσεις, όχι σε ολόκληρο το μήνυμα.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Προεπισκόπηση, από μηνύματα που είναι ήδη στη λίστα σας
# In their place when no conversation in the list matches.
color-rules-preview-none = Τίποτα σε αυτή τη λίστα δεν ταιριάζει ακόμη.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Αντικαθιστά έναν άλλον κανόνα που ταιριάζει με τα ίδια μηνύματα.
color-rules-save = Αποθήκευση κανόνα

## Settings › Appearance › Color rules

settings-color-rules = Κανόνες χρωμάτων
# Over the list of rules. The highest is the first in the list.
color-rules-order = Όταν ταιριάζουν πολλοί κανόνες, ισχύει ο πιο ψηλός στη λίστα.
# In place of the list while there are no rules.
color-rules-empty = Δώστε στα μηνύματα χρώμα φόντου ανάλογα με το ποιος τα έστειλε ή τι αφορούν.
color-rules-new = Νέος κανόνας
# The button on a rule in the list, which opens the full form.
color-rules-edit = Επεξεργασία
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Διαγραφή…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Διαγραφή αυτού του κανόνα χρώματος;
color-rules-delete-confirm = Διαγραφή κανόνα

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] Ο τομέας του αποστολέα είναι { $domain }
       *[later] ο τομέας του αποστολέα είναι { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] Ο τομέας του αποστολέα δεν είναι { $domain }
       *[later] ο τομέας του αποστολέα δεν είναι { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] Ο αποστολέας είναι { $address }
       *[later] ο αποστολέας είναι { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] Ο αποστολέας δεν είναι { $address }
       *[later] ο αποστολέας δεν είναι { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] Το θέμα περιέχει «{ $text }»
       *[later] το θέμα περιέχει «{ $text }»
    }
color-rules-words-subject-not =
    { $place ->
        [first] Το θέμα δεν περιέχει «{ $text }»
       *[later] το θέμα δεν περιέχει «{ $text }»
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] Η ετικέτα είναι { $label }
       *[later] η ετικέτα είναι { $label }
    }
color-rules-words-label-not =
    { $place ->
        [first] Η ετικέτα δεν είναι { $label }
       *[later] η ετικέτα δεν είναι { $label }
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Έχει συνημμένο
       *[later] έχει συνημμένο
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Δεν έχει συνημμένο
       *[later] δεν έχει συνημμένο
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] Είναι μη αναγνωσμένο
       *[later] είναι μη αναγνωσμένο
    }
color-rules-words-read =
    { $place ->
        [first] Είναι αναγνωσμένο
       *[later] είναι αναγνωσμένο
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } και { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
