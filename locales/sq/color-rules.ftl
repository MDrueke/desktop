# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Ngjyra: { $color }

## The colors

color-rules-red = e kuqe
color-rules-orange = portokalli
color-rules-yellow = e verdhë
color-rules-green = e gjelbër
color-rules-teal = gurkali
color-rules-blue = blu
color-rules-purple = vjollcë
color-rules-pink = rozë

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Ngjyros postën si kjo…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Ngjyros postën
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Cila postë të ngjyroset
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = Nga { $address }
color-rules-from-domain = Nga kushdo te { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = Me këtë subjekt…
# The name of that field, and its hint while it is empty.
color-rules-subject = Fjalë në subjekt
# Over the eight colors.
color-rules-color = Ngjyra
# Opens the full form for a rule.
color-rules-more = Më shumë opsione…
color-rules-add = Shto rregullin
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Përditëso rregullin
color-rules-update-note = Kjo përditëson një rregull që e keni tashmë, e aktivizon dhe e çon në krye.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Si të zgjidhet posta
color-rules-form = Formular
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Rregull i ri ngjyre
color-rules-title-edit = Redakto rregullin e ngjyrës
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Sintaksë kërkimi
# Over the conditions: mail has to meet every one of them.
color-rules-all = Të plotësohen të gjitha këto
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Kushti { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Çfarë të kontrollohet
color-rules-match-a11y = Si duhet të përputhet
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Domeni i dërguesit
color-rules-field-sender = Dërguesi
color-rules-field-subject = Subjekti
color-rules-field-label = Etiketa
color-rules-field-attachment = Bashkëngjitje
# Whether the mail is unread or read.
color-rules-field-status = Gjendja
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = është
color-rules-is-not = nuk është
# Between "Subject" and words in it.
color-rules-contains = përmban
color-rules-contains-not = nuk përmban
# After "Attachment": the mail has one, or has none.
color-rules-has = ka
color-rules-has-none = nuk ka
# After "Status": the mail is unread, or is read.
color-rules-unread = e palexuar
color-rules-read = e lexuar
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = emri@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Zgjidhni një etiketë
color-rules-no-labels = Ende pa etiketa
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Shkruani një adresë të plotë, si emri@example.com. Për këdo në një domen, zgjidhni “Domeni i dërguesit”.
# Under a domain that is not one.
color-rules-not-a-domain = Shkruani një domen të vetëm, si example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Hiq kushtin { $n }
color-rules-add-condition = Shto kusht
# Over the field for search text, and its name.
color-rules-same-syntax = E njëjta sintaksë si te kërkimi
# Under that field.
color-rules-search-unread = Kjo nuk lexohet dot si kërkim, prandaj nuk ruhet dot.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Teksti i kërkimit përputhet me pjesë të emrave dhe adresave, prandaj mund të ngjyrosë më shumë postë se formulari.
color-rules-search-never = Një pjesë e kësaj nuk kontrollohet dot nga lista, prandaj ky rregull nuk do të ngjyrosë asgjë.
color-rules-search-later = Disa rreshta e marrin ngjyrën vetëm pasi të ngarkohen mesazhet e tyre.
color-rules-search-partial = Fjalët e thjeshta kërkohen te personat, subjektet dhe parapamjet, jo në gjithë mesazhin.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Parapamje, nga posta që është tashmë në listën tuaj
# In their place when no conversation in the list matches.
color-rules-preview-none = Asgjë në këtë listë nuk përputhet ende.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Kjo zëvendëson një rregull tjetër që përputhet me të njëjtën postë.
color-rules-save = Ruaj rregullin

## Settings › Appearance › Color rules

settings-color-rules = Rregullat e ngjyrave
# Over the list of rules. The highest is the first in the list.
color-rules-order = Kur përputhen disa rregulla, fiton ai më lart.
# In place of the list while there are no rules.
color-rules-empty = Jepini postës një ngjyrë sfondi sipas dërguesit ose temës.
color-rules-new = Rregull i ri
# The button on a rule in the list, which opens the full form.
color-rules-edit = Redakto
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Fshi…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Të fshihet ky rregull ngjyre?
color-rules-delete-confirm = Fshi rregullin

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] Domeni i dërguesit është { $domain }
       *[later] domeni i dërguesit është { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] Domeni i dërguesit nuk është { $domain }
       *[later] domeni i dërguesit nuk është { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] Dërguesi është { $address }
       *[later] dërguesi është { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] Dërguesi nuk është { $address }
       *[later] dërguesi nuk është { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] Subjekti përmban “{ $text }”
       *[later] subjekti përmban “{ $text }”
    }
color-rules-words-subject-not =
    { $place ->
        [first] Subjekti nuk përmban “{ $text }”
       *[later] subjekti nuk përmban “{ $text }”
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] Etiketa është { $label }
       *[later] etiketa është { $label }
    }
color-rules-words-label-not =
    { $place ->
        [first] Etiketa nuk është { $label }
       *[later] etiketa nuk është { $label }
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Ka bashkëngjitje
       *[later] ka bashkëngjitje
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Nuk ka bashkëngjitje
       *[later] nuk ka bashkëngjitje
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] Është e palexuar
       *[later] është e palexuar
    }
color-rules-words-read =
    { $place ->
        [first] Është e lexuar
       *[later] është e lexuar
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } dhe { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
