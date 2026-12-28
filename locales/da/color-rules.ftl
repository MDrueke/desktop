# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Farve: { $color }

## The colors

color-rules-red = rød
color-rules-orange = orange
color-rules-yellow = gul
color-rules-green = grøn
color-rules-teal = blågrøn
color-rules-blue = blå
color-rules-purple = lilla
color-rules-pink = lyserød

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Farv mail som denne…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Farv mail
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Hvilken mail der skal farves
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = Fra { $address }
color-rules-from-domain = Fra alle hos { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = Med dette emne…
# The name of that field, and its hint while it is empty.
color-rules-subject = Ord i emnet
# Over the eight colors.
color-rules-color = Farve
# Opens the full form for a rule.
color-rules-more = Flere muligheder…
color-rules-add = Tilføj regel
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Opdater regel
color-rules-update-note = Det opdaterer en regel, du allerede har, slår den til og flytter den øverst.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Sådan vælges mailen
color-rules-form = Formular
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Ny farveregel
color-rules-title-edit = Rediger farveregel
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Søgesyntaks
# Over the conditions: mail has to meet every one of them.
color-rules-all = Opfylder alle disse
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Betingelse { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Hvad der skal tjekkes
color-rules-match-a11y = Hvordan det skal passe
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Afsenderens domæne
color-rules-field-sender = Afsender
color-rules-field-subject = Emne
color-rules-field-label = Etiket
color-rules-field-attachment = Vedhæftet fil
# Whether the mail is unread or read.
color-rules-field-status = Status
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = er
color-rules-is-not = er ikke
# Between "Subject" and words in it.
color-rules-contains = indeholder
color-rules-contains-not = indeholder ikke
# After "Attachment": the mail has one, or has none.
color-rules-has = findes
color-rules-has-none = findes ikke
# After "Status": the mail is unread, or is read.
color-rules-unread = ulæst
color-rules-read = læst
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = navn@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Vælg en etiket
color-rules-no-labels = Ingen etiketter endnu
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Skriv en hel adresse, f.eks. navn@example.com. Vælg “Afsenderens domæne” for alle på et domæne.
# Under a domain that is not one.
color-rules-not-a-domain = Skriv ét domæne, f.eks. example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Fjern betingelse { $n }
color-rules-add-condition = Tilføj betingelse
# Over the field for search text, and its name.
color-rules-same-syntax = Samme syntaks som i søgning
# Under that field.
color-rules-search-unread = Det kan ikke læses som en søgning, så det kan ikke gemmes.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Søgetekst matcher dele af navne og adresser, så den kan farve mere mail end formularen.
color-rules-search-never = En del af det kan ikke tjekkes fra listen, så reglen farver ikke noget.
color-rules-search-later = Nogle rækker får først deres farve, når deres beskeder er indlæst.
color-rules-search-partial = Almindelige ord søges i personer, emner og forhåndsvisninger, ikke i hele beskeden.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Eksempel med mail, der allerede er på din liste
# In their place when no conversation in the list matches.
color-rules-preview-none = Intet på listen matcher endnu.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Det erstatter en anden regel, der matcher den samme mail.
color-rules-save = Gem regel

## Settings › Appearance › Color rules

settings-color-rules = Farveregler
# Over the list of rules. The highest is the first in the list.
color-rules-order = Når flere regler matcher, gælder den øverste.
# In place of the list while there are no rules.
color-rules-empty = Giv mail en baggrundsfarve efter, hvem der har sendt den, eller hvad den handler om.
color-rules-new = Ny regel
# The button on a rule in the list, which opens the full form.
color-rules-edit = Rediger
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Slet…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Slet denne farveregel?
color-rules-delete-confirm = Slet regel

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] Afsenderens domæne er { $domain }
       *[later] afsenderens domæne er { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] Afsenderens domæne er ikke { $domain }
       *[later] afsenderens domæne er ikke { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] Afsenderen er { $address }
       *[later] afsenderen er { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] Afsenderen er ikke { $address }
       *[later] afsenderen er ikke { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] Emnet indeholder “{ $text }”
       *[later] emnet indeholder “{ $text }”
    }
color-rules-words-subject-not =
    { $place ->
        [first] Emnet indeholder ikke “{ $text }”
       *[later] emnet indeholder ikke “{ $text }”
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] Etiketten er { $label }
       *[later] etiketten er { $label }
    }
color-rules-words-label-not =
    { $place ->
        [first] Etiketten er ikke { $label }
       *[later] etiketten er ikke { $label }
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Har en vedhæftet fil
       *[later] har en vedhæftet fil
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Har ingen vedhæftet fil
       *[later] har ingen vedhæftet fil
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] Er ulæst
       *[later] er ulæst
    }
color-rules-words-read =
    { $place ->
        [first] Er læst
       *[later] er læst
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } og { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
