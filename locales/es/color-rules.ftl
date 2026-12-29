# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Color: { $color }

## The colors

color-rules-red = rojo
color-rules-orange = naranja
color-rules-yellow = amarillo
color-rules-green = verde
color-rules-teal = verde azulado
color-rules-blue = azul
color-rules-purple = morado
color-rules-pink = rosa

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Colorear correo como este…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Colorear correo
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Qué correo colorear
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = De { $address }
color-rules-from-domain = De cualquiera en { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = Con este asunto…
# The name of that field, and its hint while it is empty.
color-rules-subject = Palabras del asunto
# Over the eight colors.
color-rules-color = Color
# Opens the full form for a rule.
color-rules-more = Más opciones…
color-rules-add = Añadir regla
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Actualizar regla
color-rules-update-note = Esto actualiza una regla que ya tienes, la activa y la pone la primera.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Cómo elegir el correo
color-rules-form = Formulario
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Nueva regla de color
color-rules-title-edit = Editar regla de color
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Sintaxis de búsqueda
# Over the conditions: mail has to meet every one of them.
color-rules-all = Debe cumplir todo esto
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Condición { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Qué comprobar
color-rules-match-a11y = Cómo debe coincidir
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Dominio del remitente
color-rules-field-sender = Remitente
color-rules-field-subject = Asunto
color-rules-field-label = Etiqueta
color-rules-field-attachment = Adjuntos
# Whether the mail is unread or read.
color-rules-field-status = Estado
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = es
color-rules-is-not = no es
# Between "Subject" and words in it.
color-rules-contains = contiene
color-rules-contains-not = no contiene
# After "Attachment": the mail has one, or has none.
color-rules-has = hay
color-rules-has-none = no hay
# After "Status": the mail is unread, or is read.
color-rules-unread = no leída
color-rules-read = leída
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = nombre@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Elige una etiqueta
color-rules-no-labels = Aún no hay etiquetas
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Escribe una dirección completa, como nombre@example.com. Para todas las personas de un dominio, elige «Dominio del remitente».
# Under a domain that is not one.
color-rules-not-a-domain = Escribe un solo dominio, como example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Quitar condición { $n }
color-rules-add-condition = Añadir condición
# Over the field for search text, and its name.
color-rules-same-syntax = La misma sintaxis que la búsqueda
# Under that field.
color-rules-search-unread = Esto no se puede leer como una búsqueda, así que no se puede guardar.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = El texto de búsqueda coincide con partes de nombres y direcciones, así que puede colorear más correo que el formulario.
color-rules-search-never = Una parte de esto no se puede comprobar desde la lista, así que esta regla no coloreará nada.
color-rules-search-later = Algunas filas solo reciben su color cuando se cargan sus mensajes.
color-rules-search-partial = Las palabras sueltas se buscan en personas, asuntos y vistas previas, no en el mensaje completo.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Vista previa con correo que ya está en tu lista
# In their place when no conversation in the list matches.
color-rules-preview-none = Aún no coincide nada en esta lista.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Esto sustituye a otra regla que coincide con el mismo correo.
color-rules-save = Guardar regla

## Settings › Appearance › Color rules

settings-color-rules = Reglas de color
# Over the list of rules. The highest is the first in the list.
color-rules-order = Cuando coinciden varias reglas, gana la que está más arriba.
# In place of the list while there are no rules.
color-rules-empty = Da al correo un color de fondo según quién lo envió o de qué trata.
color-rules-new = Nueva regla
# The button on a rule in the list, which opens the full form.
color-rules-edit = Editar
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Eliminar…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = ¿Eliminar esta regla de color?
color-rules-delete-confirm = Eliminar regla

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] El dominio del remitente es { $domain }
       *[later] el dominio del remitente es { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] El dominio del remitente no es { $domain }
       *[later] el dominio del remitente no es { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] El remitente es { $address }
       *[later] el remitente es { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] El remitente no es { $address }
       *[later] el remitente no es { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] El asunto contiene «{ $text }»
       *[later] el asunto contiene «{ $text }»
    }
color-rules-words-subject-not =
    { $place ->
        [first] El asunto no contiene «{ $text }»
       *[later] el asunto no contiene «{ $text }»
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] La etiqueta es { $label }
       *[later] la etiqueta es { $label }
    }
color-rules-words-label-not =
    { $place ->
        [first] La etiqueta no es { $label }
       *[later] la etiqueta no es { $label }
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Tiene adjuntos
       *[later] tiene adjuntos
    }
color-rules-words-attachment-not =
    { $place ->
        [first] No tiene adjuntos
       *[later] no tiene adjuntos
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] No está leída
       *[later] no está leída
    }
color-rules-words-read =
    { $place ->
        [first] Está leída
       *[later] está leída
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } y { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
