# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Couleur : { $color }

## The colors

color-rules-red = rouge
color-rules-orange = orange
color-rules-yellow = jaune
color-rules-green = vert
color-rules-teal = bleu canard
color-rules-blue = bleu
color-rules-purple = violet
color-rules-pink = rose

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Colorer les e-mails similaires…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Colorer les e-mails
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Quels e-mails colorer
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = De { $address }
color-rules-from-domain = De toute personne chez { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = Avec cet objet…
# The name of that field, and its hint while it is empty.
color-rules-subject = Mots dans l’objet
# Over the eight colors.
color-rules-color = Couleur
# Opens the full form for a rule.
color-rules-more = Plus d’options…
color-rules-add = Ajouter la règle
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Mettre à jour la règle
color-rules-update-note = Cela met à jour une règle que vous avez déjà, l’active et la place en haut.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Comment choisir les e-mails
color-rules-form = Formulaire
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Nouvelle règle de couleur
color-rules-title-edit = Modifier la règle de couleur
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Syntaxe de recherche
# Over the conditions: mail has to meet every one of them.
color-rules-all = Remplir toutes ces conditions
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Condition { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Élément à vérifier
color-rules-match-a11y = Type de correspondance
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Domaine de l’expéditeur
color-rules-field-sender = Expéditeur
color-rules-field-subject = Objet
color-rules-field-label = Libellé
color-rules-field-attachment = Pièce jointe
# Whether the mail is unread or read.
color-rules-field-status = État
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = est
color-rules-is-not = n’est pas
# Between "Subject" and words in it.
color-rules-contains = contient
color-rules-contains-not = ne contient pas
# After "Attachment": the mail has one, or has none.
color-rules-has = présente
color-rules-has-none = absente
# After "Status": the mail is unread, or is read.
color-rules-unread = non lue
color-rules-read = lue
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = nom@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Choisir un libellé
color-rules-no-labels = Aucun libellé pour l’instant
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Saisissez une adresse complète, comme nom@example.com. Pour toutes les personnes d’un domaine, choisissez « Domaine de l’expéditeur ».
# Under a domain that is not one.
color-rules-not-a-domain = Saisissez un seul domaine, comme example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Retirer la condition { $n }
color-rules-add-condition = Ajouter une condition
# Over the field for search text, and its name.
color-rules-same-syntax = Même syntaxe que la recherche
# Under that field.
color-rules-search-unread = Ce texte ne peut pas être lu comme une recherche : impossible de l’enregistrer.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Le texte de recherche correspond aussi à des parties de noms et d’adresses : il peut colorer plus d’e-mails que le formulaire.
color-rules-search-never = Une partie de ce texte ne peut pas être vérifiée depuis la liste : cette règle ne colorera rien.
color-rules-search-later = Certaines lignes ne prennent leur couleur qu’une fois leurs messages chargés.
color-rules-search-partial = Les mots simples sont cherchés dans les personnes, les objets et les aperçus, pas dans le message entier.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Aperçu, avec des e-mails déjà dans votre liste
# In their place when no conversation in the list matches.
color-rules-preview-none = Rien ne correspond pour l’instant dans cette liste.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Cela remplace une autre règle qui correspond aux mêmes e-mails.
color-rules-save = Enregistrer la règle

## Settings › Appearance › Color rules

settings-color-rules = Règles de couleur
# Over the list of rules. The highest is the first in the list.
color-rules-order = Quand plusieurs règles correspondent, la plus haute l’emporte.
# In place of the list while there are no rules.
color-rules-empty = Donnez aux e-mails une couleur de fond selon leur expéditeur ou leur sujet.
color-rules-new = Nouvelle règle
# The button on a rule in the list, which opens the full form.
color-rules-edit = Modifier
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Supprimer…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Supprimer cette règle de couleur ?
color-rules-delete-confirm = Supprimer la règle

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] Le domaine de l’expéditeur est { $domain }
       *[later] le domaine de l’expéditeur est { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] Le domaine de l’expéditeur n’est pas { $domain }
       *[later] le domaine de l’expéditeur n’est pas { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] L’expéditeur est { $address }
       *[later] l’expéditeur est { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] L’expéditeur n’est pas { $address }
       *[later] l’expéditeur n’est pas { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] L’objet contient « { $text } »
       *[later] l’objet contient « { $text } »
    }
color-rules-words-subject-not =
    { $place ->
        [first] L’objet ne contient pas « { $text } »
       *[later] l’objet ne contient pas « { $text } »
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] Le libellé est { $label }
       *[later] le libellé est { $label }
    }
color-rules-words-label-not =
    { $place ->
        [first] Le libellé n’est pas { $label }
       *[later] le libellé n’est pas { $label }
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] A une pièce jointe
       *[later] a une pièce jointe
    }
color-rules-words-attachment-not =
    { $place ->
        [first] N’a pas de pièce jointe
       *[later] n’a pas de pièce jointe
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] Est non lue
       *[later] est non lue
    }
color-rules-words-read =
    { $place ->
        [first] Est lue
       *[later] est lue
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } et { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
