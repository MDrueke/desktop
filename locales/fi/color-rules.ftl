# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Väri: { $color }

## The colors

color-rules-red = punainen
color-rules-orange = oranssi
color-rules-yellow = keltainen
color-rules-green = vihreä
color-rules-teal = sinivihreä
color-rules-blue = sininen
color-rules-purple = violetti
color-rules-pink = pinkki

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Väritä tällaiset viestit…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Väritä viestit
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Mitkä viestit väritetään
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = Lähettäjältä { $address }
color-rules-from-domain = Kaikilta verkkotunnuksessa { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = Tällä aiheella…
# The name of that field, and its hint while it is empty.
color-rules-subject = Aiheen sanat
# Over the eight colors.
color-rules-color = Väri
# Opens the full form for a rule.
color-rules-more = Lisää valintoja…
color-rules-add = Lisää sääntö
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Päivitä sääntö
color-rules-update-note = Tämä päivittää säännön, joka sinulla jo on, ottaa sen käyttöön ja siirtää sen ylimmäksi.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Miten viestit valitaan
color-rules-form = Lomake
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Uusi värisääntö
color-rules-title-edit = Muokkaa värisääntöä
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Hakusyntaksi
# Over the conditions: mail has to meet every one of them.
color-rules-all = Kaikkien näiden on täytyttävä
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Ehto { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Mitä tarkistetaan
color-rules-match-a11y = Miten sen on vastattava
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Lähettäjän verkkotunnus
color-rules-field-sender = Lähettäjä
color-rules-field-subject = Aihe
color-rules-field-label = Tunniste
color-rules-field-attachment = Liite
# Whether the mail is unread or read.
color-rules-field-status = Tila
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = on
color-rules-is-not = ei ole
# Between "Subject" and words in it.
color-rules-contains = sisältää
color-rules-contains-not = ei sisällä
# After "Attachment": the mail has one, or has none.
color-rules-has = on
color-rules-has-none = ei ole
# After "Status": the mail is unread, or is read.
color-rules-unread = lukematon
color-rules-read = luettu
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = nimi@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Valitse tunniste
color-rules-no-labels = Ei vielä tunnisteita
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Kirjoita koko osoite, kuten nimi@example.com. Jos haluat kaikki verkkotunnuksen lähettäjät, valitse ”Lähettäjän verkkotunnus”.
# Under a domain that is not one.
color-rules-not-a-domain = Kirjoita yksi verkkotunnus, kuten example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Poista ehto { $n }
color-rules-add-condition = Lisää ehto
# Over the field for search text, and its name.
color-rules-same-syntax = Sama syntaksi kuin haussa
# Under that field.
color-rules-search-unread = Tätä ei voi lukea hakuna, joten sitä ei voi tallentaa.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Hakuteksti vastaa myös nimien ja osoitteiden osia, joten se voi värittää enemmän viestejä kuin lomake.
color-rules-search-never = Osaa tästä ei voi tarkistaa listasta, joten tämä sääntö ei väritä mitään.
color-rules-search-later = Jotkin rivit saavat värinsä vasta, kun niiden viestit on ladattu.
color-rules-search-partial = Tavallisia sanoja haetaan henkilöistä, aiheista ja esikatseluista, ei koko viestistä.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Esikatselu listassasi jo olevista viesteistä
# In their place when no conversation in the list matches.
color-rules-preview-none = Mikään tässä listassa ei vielä vastaa sääntöä.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Tämä korvaa toisen säännön, joka vastaa samoja viestejä.
color-rules-save = Tallenna sääntö

## Settings › Appearance › Color rules

settings-color-rules = Värisäännöt
# Over the list of rules. The highest is the first in the list.
color-rules-order = Kun useampi sääntö täsmää, ylin niistä pätee.
# In place of the list while there are no rules.
color-rules-empty = Anna viesteille taustaväri lähettäjän tai aiheen mukaan.
color-rules-new = Uusi sääntö
# The button on a rule in the list, which opens the full form.
color-rules-edit = Muokkaa
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Poista…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Poistetaanko tämä värisääntö?
color-rules-delete-confirm = Poista sääntö

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] Lähettäjän verkkotunnus on { $domain }
       *[later] lähettäjän verkkotunnus on { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] Lähettäjän verkkotunnus ei ole { $domain }
       *[later] lähettäjän verkkotunnus ei ole { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] Lähettäjä on { $address }
       *[later] lähettäjä on { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] Lähettäjä ei ole { $address }
       *[later] lähettäjä ei ole { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] Aihe sisältää ”{ $text }”
       *[later] aihe sisältää ”{ $text }”
    }
color-rules-words-subject-not =
    { $place ->
        [first] Aihe ei sisällä ”{ $text }”
       *[later] aihe ei sisällä ”{ $text }”
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] Tunniste on { $label }
       *[later] tunniste on { $label }
    }
color-rules-words-label-not =
    { $place ->
        [first] Tunniste ei ole { $label }
       *[later] tunniste ei ole { $label }
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Sisältää liitteen
       *[later] sisältää liitteen
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Ei sisällä liitettä
       *[later] ei sisällä liitettä
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] On lukematon
       *[later] on lukematon
    }
color-rules-words-read =
    { $place ->
        [first] On luettu
       *[later] on luettu
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } ja { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
