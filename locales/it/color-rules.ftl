# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Colore: { $color }

## The colors

color-rules-red = rosso
color-rules-orange = arancione
color-rules-yellow = giallo
color-rules-green = verde
color-rules-teal = verde acqua
color-rules-blue = blu
color-rules-purple = viola
color-rules-pink = rosa

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Colora la posta come questa…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Colora la posta
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Quale posta colorare
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = Da { $address }
color-rules-from-domain = Da chiunque in { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = Con questo oggetto…
# The name of that field, and its hint while it is empty.
color-rules-subject = Parole nell’oggetto
# Over the eight colors.
color-rules-color = Colore
# Opens the full form for a rule.
color-rules-more = Altre opzioni…
color-rules-add = Aggiungi regola
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Aggiorna regola
color-rules-update-note = Aggiorna una regola che hai già, la attiva e la sposta in cima.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Come scegliere la posta
color-rules-form = Modulo
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Nuova regola di colore
color-rules-title-edit = Modifica regola di colore
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Sintassi di ricerca
# Over the conditions: mail has to meet every one of them.
color-rules-all = Deve soddisfare tutte queste condizioni
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Condizione { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Che cosa controllare
color-rules-match-a11y = Come deve corrispondere
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Dominio del mittente
color-rules-field-sender = Mittente
color-rules-field-subject = Oggetto
color-rules-field-label = Etichetta
color-rules-field-attachment = Allegato
# Whether the mail is unread or read.
color-rules-field-status = Stato
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = è
color-rules-is-not = non è
# Between "Subject" and words in it.
color-rules-contains = contiene
color-rules-contains-not = non contiene
# After "Attachment": the mail has one, or has none.
color-rules-has = presente
color-rules-has-none = assente
# After "Status": the mail is unread, or is read.
color-rules-unread = da leggere
color-rules-read = letta
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = nome@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Scegli un’etichetta
color-rules-no-labels = Ancora nessuna etichetta
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Scrivi un indirizzo completo, come nome@example.com. Per chiunque in un dominio, scegli «Dominio del mittente».
# Under a domain that is not one.
color-rules-not-a-domain = Scrivi un solo dominio, come example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Rimuovi condizione { $n }
color-rules-add-condition = Aggiungi condizione
# Over the field for search text, and its name.
color-rules-same-syntax = La stessa sintassi della ricerca
# Under that field.
color-rules-search-unread = Non si può leggere come una ricerca, quindi non si può salvare.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Il testo di ricerca trova anche parti di nomi e indirizzi, quindi può colorare più posta del modulo.
color-rules-search-never = Una parte non si può verificare dall’elenco, quindi questa regola non colorerà nulla.
color-rules-search-later = Alcune righe prendono il colore solo quando i loro messaggi sono caricati.
color-rules-search-partial = Le parole semplici si cercano in persone, oggetti e anteprime, non nell’intero messaggio.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Anteprima, con la posta già nel tuo elenco
# In their place when no conversation in the list matches.
color-rules-preview-none = In questo elenco non corrisponde ancora nulla.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Sostituisce un’altra regola che corrisponde alla stessa posta.
color-rules-save = Salva regola

## Settings › Appearance › Color rules

settings-color-rules = Regole di colore
# Over the list of rules. The highest is the first in the list.
color-rules-order = Quando corrispondono più regole, vale quella più in alto.
# In place of the list while there are no rules.
color-rules-empty = Dai alla posta un colore di sfondo in base a chi l’ha inviata o all’argomento.
color-rules-new = Nuova regola
# The button on a rule in the list, which opens the full form.
color-rules-edit = Modifica
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Elimina…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Eliminare questa regola di colore?
color-rules-delete-confirm = Elimina regola

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] Il dominio del mittente è { $domain }
       *[later] il dominio del mittente è { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] Il dominio del mittente non è { $domain }
       *[later] il dominio del mittente non è { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] Il mittente è { $address }
       *[later] il mittente è { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] Il mittente non è { $address }
       *[later] il mittente non è { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] L’oggetto contiene «{ $text }»
       *[later] l’oggetto contiene «{ $text }»
    }
color-rules-words-subject-not =
    { $place ->
        [first] L’oggetto non contiene «{ $text }»
       *[later] l’oggetto non contiene «{ $text }»
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] L’etichetta è { $label }
       *[later] l’etichetta è { $label }
    }
color-rules-words-label-not =
    { $place ->
        [first] L’etichetta non è { $label }
       *[later] l’etichetta non è { $label }
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Ha un allegato
       *[later] ha un allegato
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Non ha allegati
       *[later] non ha allegati
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] È da leggere
       *[later] è da leggere
    }
color-rules-words-read =
    { $place ->
        [first] È letta
       *[later] è letta
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } e { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
