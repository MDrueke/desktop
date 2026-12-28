# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Kleur: { $color }

## The colors

color-rules-red = rood
color-rules-orange = oranje
color-rules-yellow = geel
color-rules-green = groen
color-rules-teal = groenblauw
color-rules-blue = blauw
color-rules-purple = paars
color-rules-pink = roze

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Kleur mail zoals deze…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Kleur mail
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Welke mail kleuren
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = Van { $address }
color-rules-from-domain = Van iedereen bij { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = Met dit onderwerp…
# The name of that field, and its hint while it is empty.
color-rules-subject = Woorden in het onderwerp
# Over the eight colors.
color-rules-color = Kleur
# Opens the full form for a rule.
color-rules-more = Meer opties…
color-rules-add = Voeg regel toe
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Werk regel bij
color-rules-update-note = Dit werkt een regel bij die je al hebt, zet hem aan en zet hem bovenaan.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Hoe je de mail kiest
color-rules-form = Formulier
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Nieuwe kleurregel
color-rules-title-edit = Wijzig kleurregel
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Zoeksyntaxis
# Over the conditions: mail has to meet every one of them.
color-rules-all = Voldoet aan al deze voorwaarden
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Voorwaarde { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Wat wordt gecontroleerd
color-rules-match-a11y = Hoe het moet overeenkomen
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Domein van afzender
color-rules-field-sender = Afzender
color-rules-field-subject = Onderwerp
color-rules-field-label = Label
color-rules-field-attachment = Bijlage
# Whether the mail is unread or read.
color-rules-field-status = Status
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = is
color-rules-is-not = is niet
# Between "Subject" and words in it.
color-rules-contains = bevat
color-rules-contains-not = bevat niet
# After "Attachment": the mail has one, or has none.
color-rules-has = aanwezig
color-rules-has-none = afwezig
# After "Status": the mail is unread, or is read.
color-rules-unread = ongelezen
color-rules-read = gelezen
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = naam@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Kies een label
color-rules-no-labels = Nog geen labels
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Typ een volledig adres, zoals naam@example.com. Kies ‘Domein van afzender’ voor iedereen bij een domein.
# Under a domain that is not one.
color-rules-not-a-domain = Typ één domein, zoals example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Verwijder voorwaarde { $n }
color-rules-add-condition = Voeg voorwaarde toe
# Over the field for search text, and its name.
color-rules-same-syntax = Zelfde syntaxis als bij zoeken
# Under that field.
color-rules-search-unread = Dit kan niet als zoekopdracht worden gelezen en dus niet worden bewaard.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Zoektekst komt ook overeen met delen van namen en adressen en kan daardoor meer mail kleuren dan het formulier.
color-rules-search-never = Een deel hiervan kan niet vanuit de lijst worden gecontroleerd, dus deze regel kleurt niets.
color-rules-search-later = Sommige rijen krijgen hun kleur pas als hun berichten zijn geladen.
color-rules-search-partial = Gewone woorden worden gezocht in personen, onderwerpen en voorbeelden, niet in het hele bericht.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Voorbeeld, met mail die al in je lijst staat
# In their place when no conversation in the list matches.
color-rules-preview-none = Er komt nog niets in deze lijst overeen.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Dit vervangt een andere regel voor dezelfde mail.
color-rules-save = Bewaar regel

## Settings › Appearance › Color rules

settings-color-rules = Kleurregels
# Over the list of rules. The highest is the first in the list.
color-rules-order = Als meerdere regels overeenkomen, geldt de bovenste.
# In place of the list while there are no rules.
color-rules-empty = Geef mail een achtergrondkleur op basis van wie die stuurde of waar die over gaat.
color-rules-new = Nieuwe regel
# The button on a rule in the list, which opens the full form.
color-rules-edit = Wijzig
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Verwijder…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Deze kleurregel verwijderen?
color-rules-delete-confirm = Verwijder regel

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] Domein van afzender is { $domain }
       *[later] domein van afzender is { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] Domein van afzender is niet { $domain }
       *[later] domein van afzender is niet { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] Afzender is { $address }
       *[later] afzender is { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] Afzender is niet { $address }
       *[later] afzender is niet { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] Onderwerp bevat “{ $text }”
       *[later] onderwerp bevat “{ $text }”
    }
color-rules-words-subject-not =
    { $place ->
        [first] Onderwerp bevat niet “{ $text }”
       *[later] onderwerp bevat niet “{ $text }”
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] Label is { $label }
       *[later] label is { $label }
    }
color-rules-words-label-not =
    { $place ->
        [first] Label is niet { $label }
       *[later] label is niet { $label }
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Heeft een bijlage
       *[later] heeft een bijlage
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Heeft geen bijlage
       *[later] heeft geen bijlage
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] Is ongelezen
       *[later] is ongelezen
    }
color-rules-words-read =
    { $place ->
        [first] Is gelezen
       *[later] is gelezen
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } en { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
