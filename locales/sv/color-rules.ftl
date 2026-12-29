# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Färg: { $color }

## The colors

color-rules-red = röd
color-rules-orange = orange
color-rules-yellow = gul
color-rules-green = grön
color-rules-teal = blågrön
color-rules-blue = blå
color-rules-purple = lila
color-rules-pink = rosa

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Färga mejl som detta…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Färga mejl
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Vilka mejl som ska färgas
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = Från { $address }
color-rules-from-domain = Från alla på { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = Med det här ämnet…
# The name of that field, and its hint while it is empty.
color-rules-subject = Ord i ämnet
# Over the eight colors.
color-rules-color = Färg
# Opens the full form for a rule.
color-rules-more = Fler alternativ…
color-rules-add = Lägg till regel
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Uppdatera regel
color-rules-update-note = Det här uppdaterar en regel du redan har, slår på den och flyttar den överst.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Hur mejlen väljs
color-rules-form = Formulär
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Ny färgregel
color-rules-title-edit = Redigera färgregel
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Söksyntax
# Over the conditions: mail has to meet every one of them.
color-rules-all = Uppfyller alla dessa
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Villkor { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Vad som kontrolleras
color-rules-match-a11y = Hur det ska stämma
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Avsändarens domän
color-rules-field-sender = Avsändare
color-rules-field-subject = Ämne
color-rules-field-label = Etikett
color-rules-field-attachment = Bilaga
# Whether the mail is unread or read.
color-rules-field-status = Status
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = är
color-rules-is-not = är inte
# Between "Subject" and words in it.
color-rules-contains = innehåller
color-rules-contains-not = innehåller inte
# After "Attachment": the mail has one, or has none.
color-rules-has = finns
color-rules-has-none = finns inte
# After "Status": the mail is unread, or is read.
color-rules-unread = oläst
color-rules-read = läst
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = namn@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Välj en etikett
color-rules-no-labels = Inga etiketter än
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Skriv en hel adress, till exempel namn@example.com. Välj ”Avsändarens domän” för alla på en domän.
# Under a domain that is not one.
color-rules-not-a-domain = Skriv en enda domän, till exempel example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Ta bort villkor { $n }
color-rules-add-condition = Lägg till villkor
# Over the field for search text, and its name.
color-rules-same-syntax = Samma syntax som i sökningen
# Under that field.
color-rules-search-unread = Det här går inte att läsa som en sökning, så det kan inte sparas.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Söktext matchar delar av namn och adresser, så den kan färga fler mejl än formuläret.
color-rules-search-never = En del av det här går inte att kontrollera från listan, så regeln färgar ingenting.
color-rules-search-later = Vissa rader får sin färg först när deras meddelanden har lästs in.
color-rules-search-partial = Vanliga ord söks i personer, ämnen och förhandsvisningar, inte i hela meddelandet.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Förhandsvisning med mejl som redan finns i din lista
# In their place when no conversation in the list matches.
color-rules-preview-none = Inget i den här listan matchar än.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Det här ersätter en annan regel som matchar samma mejl.
color-rules-save = Spara regel

## Settings › Appearance › Color rules

settings-color-rules = Färgregler
# Over the list of rules. The highest is the first in the list.
color-rules-order = När flera regler matchar gäller den översta.
# In place of the list while there are no rules.
color-rules-empty = Ge mejl en bakgrundsfärg efter vem som skickade dem eller vad de handlar om.
color-rules-new = Ny regel
# The button on a rule in the list, which opens the full form.
color-rules-edit = Redigera
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Radera…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Radera den här färgregeln?
color-rules-delete-confirm = Radera regel

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] Avsändarens domän är { $domain }
       *[later] avsändarens domän är { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] Avsändarens domän är inte { $domain }
       *[later] avsändarens domän är inte { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] Avsändaren är { $address }
       *[later] avsändaren är { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] Avsändaren är inte { $address }
       *[later] avsändaren är inte { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] Ämnet innehåller ”{ $text }”
       *[later] ämnet innehåller ”{ $text }”
    }
color-rules-words-subject-not =
    { $place ->
        [first] Ämnet innehåller inte ”{ $text }”
       *[later] ämnet innehåller inte ”{ $text }”
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] Etiketten är { $label }
       *[later] etiketten är { $label }
    }
color-rules-words-label-not =
    { $place ->
        [first] Etiketten är inte { $label }
       *[later] etiketten är inte { $label }
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Har en bilaga
       *[later] har en bilaga
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Har ingen bilaga
       *[later] har ingen bilaga
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] Är oläst
       *[later] är oläst
    }
color-rules-words-read =
    { $place ->
        [first] Är läst
       *[later] är läst
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } och { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
