# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Farge: { $color }

## The colors

color-rules-red = rød
color-rules-orange = oransje
color-rules-yellow = gul
color-rules-green = grønn
color-rules-teal = blågrønn
color-rules-blue = blå
color-rules-purple = lilla
color-rules-pink = rosa

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Fargelegg e-post som denne…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Fargelegg e-post
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Hvilken e-post som skal fargelegges
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = Fra { $address }
color-rules-from-domain = Fra alle hos { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = Med dette emnet…
# The name of that field, and its hint while it is empty.
color-rules-subject = Ord i emnet
# Over the eight colors.
color-rules-color = Farge
# Opens the full form for a rule.
color-rules-more = Flere valg…
color-rules-add = Legg til regel
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Oppdater regel
color-rules-update-note = Dette oppdaterer en regel du allerede har, slår den på og flytter den øverst.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Hvordan e-posten velges
color-rules-form = Skjema
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Ny fargeregel
color-rules-title-edit = Rediger fargeregel
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Søkesyntaks
# Over the conditions: mail has to meet every one of them.
color-rules-all = Oppfyller alle disse
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Vilkår { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Hva som skal sjekkes
color-rules-match-a11y = Hvordan det skal stemme
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Avsenderens domene
color-rules-field-sender = Avsender
color-rules-field-subject = Emne
color-rules-field-label = Etikett
color-rules-field-attachment = Vedlegg
# Whether the mail is unread or read.
color-rules-field-status = Status
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = er
color-rules-is-not = er ikke
# Between "Subject" and words in it.
color-rules-contains = inneholder
color-rules-contains-not = inneholder ikke
# After "Attachment": the mail has one, or has none.
color-rules-has = finnes
color-rules-has-none = finnes ikke
# After "Status": the mail is unread, or is read.
color-rules-unread = ulest
color-rules-read = lest
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = navn@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Velg en etikett
color-rules-no-labels = Ingen etiketter ennå
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Skriv inn en hel adresse, for eksempel navn@example.com. Velg «Avsenderens domene» for alle på et domene.
# Under a domain that is not one.
color-rules-not-a-domain = Skriv inn ett domene, for eksempel example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Fjern vilkår { $n }
color-rules-add-condition = Legg til vilkår
# Over the field for search text, and its name.
color-rules-same-syntax = Samme syntaks som i søk
# Under that field.
color-rules-search-unread = Dette kan ikke leses som et søk, så det kan ikke lagres.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Søketekst samsvarer med deler av navn og adresser, så den kan fargelegge mer e-post enn skjemaet.
color-rules-search-never = En del av dette kan ikke sjekkes fra listen, så regelen fargelegger ingenting.
color-rules-search-later = Noen rader får fargen først når meldingene deres er lastet inn.
color-rules-search-partial = Det søkes etter vanlige ord i personer, emner og forhåndsvisninger, ikke i hele meldingen.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Forhåndsvisning med e-post som allerede er i listen din
# In their place when no conversation in the list matches.
color-rules-preview-none = Ingenting i denne listen samsvarer ennå.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Dette erstatter en annen regel som samsvarer med samme e-post.
color-rules-save = Lagre regel

## Settings › Appearance › Color rules

settings-color-rules = Fargeregler
# Over the list of rules. The highest is the first in the list.
color-rules-order = Når flere regler samsvarer, gjelder den øverste.
# In place of the list while there are no rules.
color-rules-empty = Gi e-post en bakgrunnsfarge etter hvem som sendte den, eller hva den handler om.
color-rules-new = Ny regel
# The button on a rule in the list, which opens the full form.
color-rules-edit = Rediger
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Slett…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Vil du slette denne fargeregelen?
color-rules-delete-confirm = Slett regel

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] Avsenderens domene er { $domain }
       *[later] avsenderens domene er { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] Avsenderens domene er ikke { $domain }
       *[later] avsenderens domene er ikke { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] Avsenderen er { $address }
       *[later] avsenderen er { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] Avsenderen er ikke { $address }
       *[later] avsenderen er ikke { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] Emnet inneholder «{ $text }»
       *[later] emnet inneholder «{ $text }»
    }
color-rules-words-subject-not =
    { $place ->
        [first] Emnet inneholder ikke «{ $text }»
       *[later] emnet inneholder ikke «{ $text }»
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
        [first] Har vedlegg
       *[later] har vedlegg
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Har ikke vedlegg
       *[later] har ikke vedlegg
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] Er ulest
       *[later] er ulest
    }
color-rules-words-read =
    { $place ->
        [first] Er lest
       *[later] er lest
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } og { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
