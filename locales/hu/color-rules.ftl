# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Szín: { $color }

## The colors

color-rules-red = piros
color-rules-orange = narancs
color-rules-yellow = sárga
color-rules-green = zöld
color-rules-teal = kékeszöld
color-rules-blue = kék
color-rules-purple = lila
color-rules-pink = rózsaszín

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Hasonló levelek színezése…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Levelek színezése
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Mely levelek legyenek színesek
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = Feladó: { $address }
color-rules-from-domain = Bárkitől innen: { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = Ezzel a tárggyal…
# The name of that field, and its hint while it is empty.
color-rules-subject = Szavak a tárgyban
# Over the eight colors.
color-rules-color = Szín
# Opens the full form for a rule.
color-rules-more = További beállítások…
color-rules-add = Szabály hozzáadása
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Szabály frissítése
color-rules-update-note = Ez egy már meglévő szabályt frissít, bekapcsolja, és a lista elejére helyezi.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = A levelek kiválasztásának módja
color-rules-form = Űrlap
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Új színszabály
color-rules-title-edit = Színszabály szerkesztése
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Keresési szintaxis
# Over the conditions: mail has to meet every one of them.
color-rules-all = Mindegyiknek teljesülnie kell
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = { $n }. feltétel
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Mit vizsgáljon
color-rules-match-a11y = Hogyan egyezzen
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Feladó domainje
color-rules-field-sender = Feladó
color-rules-field-subject = Tárgy
color-rules-field-label = Címke
color-rules-field-attachment = Melléklet
# Whether the mail is unread or read.
color-rules-field-status = Állapot
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = ez
color-rules-is-not = nem ez
# Between "Subject" and words in it.
color-rules-contains = tartalmazza ezt
color-rules-contains-not = nem tartalmazza ezt
# After "Attachment": the mail has one, or has none.
color-rules-has = van
color-rules-has-none = nincs
# After "Status": the mail is unread, or is read.
color-rules-unread = olvasatlan
color-rules-read = olvasott
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = nev@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Válasszon címkét
color-rules-no-labels = Még nincsenek címkék
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Írjon be egy teljes címet, például: nev@example.com. Ha egy domain minden feladóját szeretné, válassza a „Feladó domainje” lehetőséget.
# Under a domain that is not one.
color-rules-not-a-domain = Írjon be egyetlen domaint, például: example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = { $n }. feltétel eltávolítása
color-rules-add-condition = Feltétel hozzáadása
# Over the field for search text, and its name.
color-rules-same-syntax = Ugyanaz a szintaxis, mint a keresésben
# Under that field.
color-rules-search-unread = Ez nem értelmezhető keresésként, ezért nem menthető.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = A keresőszöveg a nevek és címek részleteire is illik, ezért több levelet színezhet, mint az űrlap.
color-rules-search-never = Ennek egy része a listából nem ellenőrizhető, ezért ez a szabály semmit sem színez.
color-rules-search-later = Egyes sorok csak akkor kapnak színt, amikor az üzeneteik betöltődtek.
color-rules-search-partial = Az egyszerű szavakat a személyekben, a tárgyakban és az előnézetekben keresi, nem a teljes üzenetben.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Előnézet a listában már szereplő levelekkel
# In their place when no conversation in the list matches.
color-rules-preview-none = Ebben a listában még semmi sem felel meg.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Ez egy másik szabály helyébe lép, amely ugyanezekre a levelekre illik.
color-rules-save = Szabály mentése

## Settings › Appearance › Color rules

settings-color-rules = Színszabályok
# Over the list of rules. The highest is the first in the list.
color-rules-order = Ha több szabály is illik, a legfelső érvényes.
# In place of the list while there are no rules.
color-rules-empty = Adjon háttérszínt a leveleknek a feladójuk vagy a témájuk szerint.
color-rules-new = Új szabály
# The button on a rule in the list, which opens the full form.
color-rules-edit = Szerkesztés
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Törlés…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Törli ezt a színszabályt?
color-rules-delete-confirm = Szabály törlése

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] A feladó domainje: { $domain }
       *[later] a feladó domainje: { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] A feladó domainje nem { $domain }
       *[later] a feladó domainje nem { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] A feladó: { $address }
       *[later] a feladó: { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] A feladó nem { $address }
       *[later] a feladó nem { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] A tárgy tartalmazza ezt: „{ $text }”
       *[later] a tárgy tartalmazza ezt: „{ $text }”
    }
color-rules-words-subject-not =
    { $place ->
        [first] A tárgy nem tartalmazza ezt: „{ $text }”
       *[later] a tárgy nem tartalmazza ezt: „{ $text }”
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] A címke: { $label }
       *[later] a címke: { $label }
    }
color-rules-words-label-not =
    { $place ->
        [first] A címke nem { $label }
       *[later] a címke nem { $label }
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Van melléklete
       *[later] van melléklete
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Nincs melléklete
       *[later] nincs melléklete
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] Olvasatlan
       *[later] olvasatlan
    }
color-rules-words-read =
    { $place ->
        [first] Olvasott
       *[later] olvasott
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } és { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
