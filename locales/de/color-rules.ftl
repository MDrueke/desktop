# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Farbe: { $color }

## The colors

color-rules-red = rot
color-rules-orange = orange
color-rules-yellow = gelb
color-rules-green = grün
color-rules-teal = türkis
color-rules-blue = blau
color-rules-purple = lila
color-rules-pink = rosa

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Ähnliche E-Mails einfärben …
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = E-Mails einfärben
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Welche E-Mails eingefärbt werden
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = Von { $address }
color-rules-from-domain = Von allen bei { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = Mit diesem Betreff …
# The name of that field, and its hint while it is empty.
color-rules-subject = Wörter im Betreff
# Over the eight colors.
color-rules-color = Farbe
# Opens the full form for a rule.
color-rules-more = Weitere Optionen …
color-rules-add = Regel hinzufügen
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Regel aktualisieren
color-rules-update-note = Das aktualisiert eine Regel, die du schon hast, schaltet sie ein und setzt sie an die erste Stelle.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Wie die E-Mails ausgewählt werden
color-rules-form = Formular
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Neue Farbregel
color-rules-title-edit = Farbregel bearbeiten
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Suchsyntax
# Over the conditions: mail has to meet every one of them.
color-rules-all = Alles davon muss zutreffen
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Bedingung { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Was geprüft wird
color-rules-match-a11y = Wie es passen muss
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Absenderdomain
color-rules-field-sender = Absender
color-rules-field-subject = Betreff
color-rules-field-label = Label
color-rules-field-attachment = Anhang
# Whether the mail is unread or read.
color-rules-field-status = Status
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = ist
color-rules-is-not = ist nicht
# Between "Subject" and words in it.
color-rules-contains = enthält
color-rules-contains-not = enthält nicht
# After "Attachment": the mail has one, or has none.
color-rules-has = vorhanden
color-rules-has-none = nicht vorhanden
# After "Status": the mail is unread, or is read.
color-rules-unread = ungelesen
color-rules-read = gelesen
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = name@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Label auswählen
color-rules-no-labels = Noch keine Labels
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Gib eine vollständige Adresse ein, etwa name@example.com. Für alle bei einer Domain wähle „Absenderdomain“.
# Under a domain that is not one.
color-rules-not-a-domain = Gib eine einzelne Domain ein, etwa example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Bedingung { $n } entfernen
color-rules-add-condition = Bedingung hinzufügen
# Over the field for search text, and its name.
color-rules-same-syntax = Gleiche Syntax wie in der Suche
# Under that field.
color-rules-search-unread = Das lässt sich nicht als Suche lesen und deshalb nicht speichern.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Suchtext passt auch auf Teile von Namen und Adressen und kann daher mehr E-Mails einfärben als das Formular.
color-rules-search-never = Ein Teil davon lässt sich in der Liste nicht prüfen, daher färbt diese Regel nichts ein.
color-rules-search-later = Einige Zeilen bekommen ihre Farbe erst, wenn ihre Nachrichten geladen sind.
color-rules-search-partial = Einfache Wörter werden in Personen, Betreffs und Vorschauen gesucht, nicht in der ganzen Nachricht.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Vorschau mit E-Mails aus deiner Liste
# In their place when no conversation in the list matches.
color-rules-preview-none = In dieser Liste passt noch nichts.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Das ersetzt eine andere Regel, die auf dieselben E-Mails passt.
color-rules-save = Regel speichern

## Settings › Appearance › Color rules

settings-color-rules = Farbregeln
# Over the list of rules. The highest is the first in the list.
color-rules-order = Wenn mehrere Regeln passen, gilt die oberste.
# In place of the list while there are no rules.
color-rules-empty = Gib E-Mails eine Hintergrundfarbe, je nachdem, von wem sie sind oder worum es geht.
color-rules-new = Neue Regel
# The button on a rule in the list, which opens the full form.
color-rules-edit = Bearbeiten
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Löschen …
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Diese Farbregel löschen?
color-rules-delete-confirm = Regel löschen

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
       *[later] Absenderdomain ist { $domain }
    }
color-rules-words-domain-not =
    { $place ->
       *[later] Absenderdomain ist nicht { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
       *[later] Absender ist { $address }
    }
color-rules-words-sender-not =
    { $place ->
       *[later] Absender ist nicht { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
       *[later] Betreff enthält „{ $text }“
    }
color-rules-words-subject-not =
    { $place ->
       *[later] Betreff enthält nicht „{ $text }“
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
       *[later] Label ist { $label }
    }
color-rules-words-label-not =
    { $place ->
       *[later] Label ist nicht { $label }
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Hat einen Anhang
       *[later] hat einen Anhang
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Hat keinen Anhang
       *[later] hat keinen Anhang
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] Ist ungelesen
       *[later] ist ungelesen
    }
color-rules-words-read =
    { $place ->
        [first] Ist gelesen
       *[later] ist gelesen
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } und { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
