# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Kolor: { $color }

## The colors

color-rules-red = czerwony
color-rules-orange = pomarańczowy
color-rules-yellow = żółty
color-rules-green = zielony
color-rules-teal = morski
color-rules-blue = niebieski
color-rules-purple = fioletowy
color-rules-pink = różowy

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Koloruj podobną pocztę…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Koloruj pocztę
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Którą pocztę kolorować
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = Od { $address }
color-rules-from-domain = Od wszystkich z { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = Z tym tematem…
# The name of that field, and its hint while it is empty.
color-rules-subject = Słowa w temacie
# Over the eight colors.
color-rules-color = Kolor
# Opens the full form for a rule.
color-rules-more = Więcej opcji…
color-rules-add = Dodaj regułę
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Zaktualizuj regułę
color-rules-update-note = To aktualizuje istniejącą regułę, włącza ją i przenosi na samą górę.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Jak wybrać pocztę
color-rules-form = Formularz
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Nowa reguła kolorów
color-rules-title-edit = Edytuj regułę kolorów
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Składnia wyszukiwania
# Over the conditions: mail has to meet every one of them.
color-rules-all = Spełnia wszystkie te warunki
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Warunek { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Co sprawdzić
color-rules-match-a11y = Jak ma pasować
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Domena nadawcy
color-rules-field-sender = Nadawca
color-rules-field-subject = Temat
color-rules-field-label = Etykieta
color-rules-field-attachment = Załącznik
# Whether the mail is unread or read.
color-rules-field-status = Stan
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = to
color-rules-is-not = to nie
# Between "Subject" and words in it.
color-rules-contains = zawiera
color-rules-contains-not = nie zawiera
# After "Attachment": the mail has one, or has none.
color-rules-has = jest
color-rules-has-none = brak
# After "Status": the mail is unread, or is read.
color-rules-unread = nieprzeczytane
color-rules-read = przeczytane
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = nazwa@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Wybierz etykietę
color-rules-no-labels = Nie ma jeszcze etykiet
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Wpisz pełny adres, np. nazwa@example.com. Dla wszystkich z danej domeny wybierz „Domena nadawcy”.
# Under a domain that is not one.
color-rules-not-a-domain = Wpisz jedną domenę, np. example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Usuń warunek { $n }
color-rules-add-condition = Dodaj warunek
# Over the field for search text, and its name.
color-rules-same-syntax = Ta sama składnia co w wyszukiwaniu
# Under that field.
color-rules-search-unread = Tego nie da się odczytać jako wyszukiwania, więc nie można tego zapisać.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Tekst wyszukiwania pasuje do części nazw i adresów, więc może pokolorować więcej poczty niż formularz.
color-rules-search-never = Części tego nie da się sprawdzić na liście, więc ta reguła niczego nie pokoloruje.
color-rules-search-later = Niektóre wiersze dostaną kolor dopiero po wczytaniu ich wiadomości.
color-rules-search-partial = Zwykłe słowa są szukane w osobach, tematach i podglądach, a nie w całej wiadomości.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Podgląd na poczcie, która już jest na liście
# In their place when no conversation in the list matches.
color-rules-preview-none = Na tej liście nic jeszcze nie pasuje.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = To zastępuje inną regułę, która pasuje do tej samej poczty.
color-rules-save = Zapisz regułę

## Settings › Appearance › Color rules

settings-color-rules = Reguły kolorów
# Over the list of rules. The highest is the first in the list.
color-rules-order = Gdy pasuje kilka reguł, obowiązuje najwyższa.
# In place of the list while there are no rules.
color-rules-empty = Nadaj poczcie kolor tła zależnie od tego, kto ją wysłał lub czego dotyczy.
color-rules-new = Nowa reguła
# The button on a rule in the list, which opens the full form.
color-rules-edit = Edytuj
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Usuń…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Usunąć tę regułę kolorów?
color-rules-delete-confirm = Usuń regułę

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] Domena nadawcy to { $domain }
       *[later] domena nadawcy to { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] Domena nadawcy to nie { $domain }
       *[later] domena nadawcy to nie { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] Nadawca to { $address }
       *[later] nadawca to { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] Nadawca to nie { $address }
       *[later] nadawca to nie { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] Temat zawiera „{ $text }”
       *[later] temat zawiera „{ $text }”
    }
color-rules-words-subject-not =
    { $place ->
        [first] Temat nie zawiera „{ $text }”
       *[later] temat nie zawiera „{ $text }”
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] Etykieta to { $label }
       *[later] etykieta to { $label }
    }
color-rules-words-label-not =
    { $place ->
        [first] Etykieta to nie { $label }
       *[later] etykieta to nie { $label }
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Ma załącznik
       *[later] ma załącznik
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Nie ma załącznika
       *[later] nie ma załącznika
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] Jest nieprzeczytane
       *[later] jest nieprzeczytane
    }
color-rules-words-read =
    { $place ->
        [first] Jest przeczytane
       *[later] jest przeczytane
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } i { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
