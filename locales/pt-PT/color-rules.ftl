# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Cor: { $color }

## The colors

color-rules-red = vermelho
color-rules-orange = laranja
color-rules-yellow = amarelo
color-rules-green = verde
color-rules-teal = azul-petróleo
color-rules-blue = azul
color-rules-purple = roxo
color-rules-pink = rosa

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Colorir e-mails como este…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Colorir e-mails
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Que e-mails colorir
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = De { $address }
color-rules-from-domain = De qualquer pessoa em { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = Com este assunto…
# The name of that field, and its hint while it is empty.
color-rules-subject = Palavras no assunto
# Over the eight colors.
color-rules-color = Cor
# Opens the full form for a rule.
color-rules-more = Mais opções…
color-rules-add = Adicionar regra
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Atualizar regra
color-rules-update-note = Isto atualiza uma regra que já tem, ativa-a e move-a para o topo.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Como escolher os e-mails
color-rules-form = Formulário
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Nova regra de cor
color-rules-title-edit = Editar regra de cor
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Sintaxe de pesquisa
# Over the conditions: mail has to meet every one of them.
color-rules-all = Cumprir todas estas condições
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Condição { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = O que verificar
color-rules-match-a11y = Como deve corresponder
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Domínio do remetente
color-rules-field-sender = Remetente
color-rules-field-subject = Assunto
color-rules-field-label = Etiqueta
color-rules-field-attachment = Anexo
# Whether the mail is unread or read.
color-rules-field-status = Estado
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = é
color-rules-is-not = não é
# Between "Subject" and words in it.
color-rules-contains = contém
color-rules-contains-not = não contém
# After "Attachment": the mail has one, or has none.
color-rules-has = presente
color-rules-has-none = ausente
# After "Status": the mail is unread, or is read.
color-rules-unread = não lida
color-rules-read = lida
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = nome@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Escolha uma etiqueta
color-rules-no-labels = Ainda não há etiquetas
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Escreva um endereço completo, como nome@example.com. Para todas as pessoas de um domínio, escolha “Domínio do remetente”.
# Under a domain that is not one.
color-rules-not-a-domain = Escreva um só domínio, como example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Remover condição { $n }
color-rules-add-condition = Adicionar condição
# Over the field for search text, and its name.
color-rules-same-syntax = A mesma sintaxe da pesquisa
# Under that field.
color-rules-search-unread = Isto não pode ser lido como uma pesquisa, por isso não pode ser guardado.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = O texto de pesquisa corresponde a partes de nomes e endereços, por isso pode colorir mais e-mails do que o formulário.
color-rules-search-never = Parte disto não pode ser verificada a partir da lista, por isso esta regra não vai colorir nada.
color-rules-search-later = Algumas linhas só recebem a cor depois de as mensagens serem carregadas.
color-rules-search-partial = As palavras simples são procuradas em pessoas, assuntos e pré-visualizações, não na mensagem inteira.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Pré-visualização, com e-mails que já estão na sua lista
# In their place when no conversation in the list matches.
color-rules-preview-none = Ainda nada corresponde nesta lista.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Isto substitui outra regra que corresponde aos mesmos e-mails.
color-rules-save = Guardar regra

## Settings › Appearance › Color rules

settings-color-rules = Regras de cor
# Over the list of rules. The highest is the first in the list.
color-rules-order = Quando várias regras correspondem, vale a que está mais acima.
# In place of the list while there are no rules.
color-rules-empty = Dê aos e-mails uma cor de fundo conforme quem os enviou ou o assunto.
color-rules-new = Nova regra
# The button on a rule in the list, which opens the full form.
color-rules-edit = Editar
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Eliminar…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Eliminar esta regra de cor?
color-rules-delete-confirm = Eliminar regra

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] O domínio do remetente é { $domain }
       *[later] o domínio do remetente é { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] O domínio do remetente não é { $domain }
       *[later] o domínio do remetente não é { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] O remetente é { $address }
       *[later] o remetente é { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] O remetente não é { $address }
       *[later] o remetente não é { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] O assunto contém “{ $text }”
       *[later] o assunto contém “{ $text }”
    }
color-rules-words-subject-not =
    { $place ->
        [first] O assunto não contém “{ $text }”
       *[later] o assunto não contém “{ $text }”
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] A etiqueta é { $label }
       *[later] a etiqueta é { $label }
    }
color-rules-words-label-not =
    { $place ->
        [first] A etiqueta não é { $label }
       *[later] a etiqueta não é { $label }
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Tem anexo
       *[later] tem anexo
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Não tem anexo
       *[later] não tem anexo
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] Não foi lida
       *[later] não foi lida
    }
color-rules-words-read =
    { $place ->
        [first] Foi lida
       *[later] foi lida
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } e { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
