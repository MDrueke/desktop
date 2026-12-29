# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Barva: { $color }

## The colors

color-rules-red = červená
color-rules-orange = oranžová
color-rules-yellow = žlutá
color-rules-green = zelená
color-rules-teal = modrozelená
color-rules-blue = modrá
color-rules-purple = fialová
color-rules-pink = růžová

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Obarvit podobnou poštu…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Obarvit poštu
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Kterou poštu obarvit
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = Od { $address }
color-rules-from-domain = Od kohokoli z { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = S tímto předmětem…
# The name of that field, and its hint while it is empty.
color-rules-subject = Slova v předmětu
# Over the eight colors.
color-rules-color = Barva
# Opens the full form for a rule.
color-rules-more = Další možnosti…
color-rules-add = Přidat pravidlo
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Aktualizovat pravidlo
color-rules-update-note = Tím se aktualizuje pravidlo, které už máš, zapne se a přesune nahoru.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Jak poštu vybrat
color-rules-form = Formulář
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Nové pravidlo barvy
color-rules-title-edit = Upravit pravidlo barvy
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Syntaxe hledání
# Over the conditions: mail has to meet every one of them.
color-rules-all = Musí platit všechny podmínky
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Podmínka { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Co se kontroluje
color-rules-match-a11y = Jak se to má shodovat
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Doména odesílatele
color-rules-field-sender = Odesílatel
color-rules-field-subject = Předmět
color-rules-field-label = Štítek
color-rules-field-attachment = Příloha
# Whether the mail is unread or read.
color-rules-field-status = Stav
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = je
color-rules-is-not = není
# Between "Subject" and words in it.
color-rules-contains = obsahuje
color-rules-contains-not = neobsahuje
# After "Attachment": the mail has one, or has none.
color-rules-has = je přiložena
color-rules-has-none = není přiložena
# After "Status": the mail is unread, or is read.
color-rules-unread = nepřečtené
color-rules-read = přečtené
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = jmeno@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Vyber štítek
color-rules-no-labels = Zatím žádné štítky
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Zadej celou adresu, například jmeno@example.com. Pro všechny z jedné domény vyber „Doména odesílatele“.
# Under a domain that is not one.
color-rules-not-a-domain = Zadej jednu doménu, například example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Odebrat podmínku { $n }
color-rules-add-condition = Přidat podmínku
# Over the field for search text, and its name.
color-rules-same-syntax = Stejná syntaxe jako při hledání
# Under that field.
color-rules-search-unread = Tohle nejde přečíst jako hledání, takže to nejde uložit.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Hledaný text odpovídá i částem jmen a adres, takže může obarvit víc pošty než formulář.
color-rules-search-never = Část z toho nejde ověřit ze seznamu, takže toto pravidlo nic neobarví.
color-rules-search-later = Některé řádky dostanou barvu, až když se načtou jejich zprávy.
color-rules-search-partial = Obyčejná slova se hledají v lidech, předmětech a náhledech, ne v celé zprávě.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Náhled na poště, kterou už máš v seznamu
# In their place when no conversation in the list matches.
color-rules-preview-none = V tomto seznamu zatím nic neodpovídá.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Nahradí se tím jiné pravidlo, které odpovídá stejné poště.
color-rules-save = Uložit pravidlo

## Settings › Appearance › Color rules

settings-color-rules = Pravidla barev
# Over the list of rules. The highest is the first in the list.
color-rules-order = Když odpovídá víc pravidel, platí to nejvýš.
# In place of the list while there are no rules.
color-rules-empty = Dej poště barvu pozadí podle toho, kdo ji poslal nebo čeho se týká.
color-rules-new = Nové pravidlo
# The button on a rule in the list, which opens the full form.
color-rules-edit = Upravit
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Smazat…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Smazat toto pravidlo barvy?
color-rules-delete-confirm = Smazat pravidlo

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] Doména odesílatele je { $domain }
       *[later] doména odesílatele je { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] Doména odesílatele není { $domain }
       *[later] doména odesílatele není { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] Odesílatel je { $address }
       *[later] odesílatel je { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] Odesílatel není { $address }
       *[later] odesílatel není { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] Předmět obsahuje „{ $text }“
       *[later] předmět obsahuje „{ $text }“
    }
color-rules-words-subject-not =
    { $place ->
        [first] Předmět neobsahuje „{ $text }“
       *[later] předmět neobsahuje „{ $text }“
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] Štítek je { $label }
       *[later] štítek je { $label }
    }
color-rules-words-label-not =
    { $place ->
        [first] Štítek není { $label }
       *[later] štítek není { $label }
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Má přílohu
       *[later] má přílohu
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Nemá přílohu
       *[later] nemá přílohu
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] Je nepřečtené
       *[later] je nepřečtené
    }
color-rules-words-read =
    { $place ->
        [first] Je přečtené
       *[later] je přečtené
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } a { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
