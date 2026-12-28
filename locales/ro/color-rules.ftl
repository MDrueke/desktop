# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Culoare: { $color }

## The colors

color-rules-red = roșu
color-rules-orange = portocaliu
color-rules-yellow = galben
color-rules-green = verde
color-rules-teal = verde-albăstrui
color-rules-blue = albastru
color-rules-purple = mov
color-rules-pink = roz

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Colorează e-mailurile ca acesta…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Colorează e-mailurile
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Ce e-mailuri se colorează
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = De la { $address }
color-rules-from-domain = De la oricine din { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = Cu acest subiect…
# The name of that field, and its hint while it is empty.
color-rules-subject = Cuvinte din subiect
# Over the eight colors.
color-rules-color = Culoare
# Opens the full form for a rule.
color-rules-more = Mai multe opțiuni…
color-rules-add = Adaugă regula
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Actualizează regula
color-rules-update-note = Aceasta actualizează o regulă pe care o aveți deja, o activează și o mută prima.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Cum se aleg e-mailurile
color-rules-form = Formular
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Regulă de culoare nouă
color-rules-title-edit = Editează regula de culoare
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Sintaxă de căutare
# Over the conditions: mail has to meet every one of them.
color-rules-all = Îndeplinește toate aceste condiții
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Condiția { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Ce se verifică
color-rules-match-a11y = Cum trebuie să se potrivească
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Domeniul expeditorului
color-rules-field-sender = Expeditor
color-rules-field-subject = Subiect
color-rules-field-label = Etichetă
color-rules-field-attachment = Atașament
# Whether the mail is unread or read.
color-rules-field-status = Stare
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = este
color-rules-is-not = nu este
# Between "Subject" and words in it.
color-rules-contains = conține
color-rules-contains-not = nu conține
# After "Attachment": the mail has one, or has none.
color-rules-has = există
color-rules-has-none = nu există
# After "Status": the mail is unread, or is read.
color-rules-unread = necitit
color-rules-read = citit
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = nume@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Alegeți o etichetă
color-rules-no-labels = Încă nu există etichete
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Scrieți o adresă completă, precum nume@example.com. Pentru toți cei dintr-un domeniu, alegeți „Domeniul expeditorului”.
# Under a domain that is not one.
color-rules-not-a-domain = Scrieți un singur domeniu, precum example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Elimină condiția { $n }
color-rules-add-condition = Adaugă o condiție
# Over the field for search text, and its name.
color-rules-same-syntax = Aceeași sintaxă ca la căutare
# Under that field.
color-rules-search-unread = Textul nu poate fi citit ca o căutare, așa că nu poate fi salvat.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Textul de căutare se potrivește cu părți din nume și adrese, așa că poate colora mai multe e-mailuri decât formularul.
color-rules-search-never = O parte din text nu poate fi verificată din listă, așa că această regulă nu va colora nimic.
color-rules-search-later = Unele rânduri își primesc culoarea abia după ce li se încarcă mesajele.
color-rules-search-partial = Cuvintele simple sunt căutate în persoane, subiecte și previzualizări, nu în tot mesajul.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Previzualizare, cu e-mailuri aflate deja în listă
# In their place when no conversation in the list matches.
color-rules-preview-none = Încă nu se potrivește nimic din această listă.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Aceasta înlocuiește o altă regulă care se potrivește cu aceleași e-mailuri.
color-rules-save = Salvează regula

## Settings › Appearance › Color rules

settings-color-rules = Reguli de culoare
# Over the list of rules. The highest is the first in the list.
color-rules-order = Când se potrivesc mai multe reguli, se aplică cea mai de sus.
# In place of the list while there are no rules.
color-rules-empty = Dați e-mailurilor o culoare de fundal după cine le-a trimis sau despre ce sunt.
color-rules-new = Regulă nouă
# The button on a rule in the list, which opens the full form.
color-rules-edit = Editează
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Șterge…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Ștergeți această regulă de culoare?
color-rules-delete-confirm = Șterge regula

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] Domeniul expeditorului este { $domain }
       *[later] domeniul expeditorului este { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] Domeniul expeditorului nu este { $domain }
       *[later] domeniul expeditorului nu este { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] Expeditorul este { $address }
       *[later] expeditorul este { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] Expeditorul nu este { $address }
       *[later] expeditorul nu este { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] Subiectul conține „{ $text }”
       *[later] subiectul conține „{ $text }”
    }
color-rules-words-subject-not =
    { $place ->
        [first] Subiectul nu conține „{ $text }”
       *[later] subiectul nu conține „{ $text }”
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] Eticheta este { $label }
       *[later] eticheta este { $label }
    }
color-rules-words-label-not =
    { $place ->
        [first] Eticheta nu este { $label }
       *[later] eticheta nu este { $label }
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Are un atașament
       *[later] are un atașament
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Nu are atașamente
       *[later] nu are atașamente
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] Este necitit
       *[later] este necitit
    }
color-rules-words-read =
    { $place ->
        [first] Este citit
       *[later] este citit
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } și { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
