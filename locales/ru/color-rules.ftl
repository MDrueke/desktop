# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Цвет: { $color }

## The colors

color-rules-red = красный
color-rules-orange = оранжевый
color-rules-yellow = жёлтый
color-rules-green = зелёный
color-rules-teal = бирюзовый
color-rules-blue = синий
color-rules-purple = фиолетовый
color-rules-pink = розовый

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Выделять такие письма цветом…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Выделять письма цветом
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Какие письма выделять
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = От { $address }
color-rules-from-domain = От всех с домена { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = С этой темой…
# The name of that field, and its hint while it is empty.
color-rules-subject = Слова в теме
# Over the eight colors.
color-rules-color = Цвет
# Opens the full form for a rule.
color-rules-more = Другие параметры…
color-rules-add = Добавить правило
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Обновить правило
color-rules-update-note = Это обновит уже имеющееся у вас правило, включит его и переместит на самый верх.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Как выбирать письма
color-rules-form = Форма
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Новое правило цвета
color-rules-title-edit = Изменить правило цвета
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Синтаксис поиска
# Over the conditions: mail has to meet every one of them.
color-rules-all = Должны выполняться все условия
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Условие { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Что проверять
color-rules-match-a11y = Как должно совпадать
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Домен отправителя
color-rules-field-sender = Отправитель
color-rules-field-subject = Тема
color-rules-field-label = Ярлык
color-rules-field-attachment = Вложение
# Whether the mail is unread or read.
color-rules-field-status = Состояние
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = совпадает с
color-rules-is-not = не совпадает с
# Between "Subject" and words in it.
color-rules-contains = содержит
color-rules-contains-not = не содержит
# After "Attachment": the mail has one, or has none.
color-rules-has = есть
color-rules-has-none = нет
# After "Status": the mail is unread, or is read.
color-rules-unread = не прочитано
color-rules-read = прочитано
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = name@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Выберите ярлык
color-rules-no-labels = Ярлыков пока нет
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Введите адрес полностью, например name@example.com. Чтобы охватить всех на домене, выберите «Домен отправителя».
# Under a domain that is not one.
color-rules-not-a-domain = Введите один домен, например example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Удалить условие { $n }
color-rules-add-condition = Добавить условие
# Over the field for search text, and its name.
color-rules-same-syntax = Тот же синтаксис, что и в поиске
# Under that field.
color-rules-search-unread = Это нельзя прочитать как поисковый запрос, поэтому сохранить не получится.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Текст поиска совпадает и с частями имён и адресов, поэтому может выделить больше писем, чем форма.
color-rules-search-never = Часть этого нельзя проверить по списку, поэтому правило ничего не выделит.
color-rules-search-later = Некоторые строки получат цвет только после загрузки их писем.
color-rules-search-partial = Обычные слова ищутся в именах, темах и превью, а не во всём письме.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Превью на письмах, которые уже есть в списке
# In their place when no conversation in the list matches.
color-rules-preview-none = В этом списке пока нет совпадений.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Это заменит другое правило, которое подходит к тем же письмам.
color-rules-save = Сохранить правило

## Settings › Appearance › Color rules

settings-color-rules = Правила цветов
# Over the list of rules. The highest is the first in the list.
color-rules-order = Если подходит несколько правил, действует самое верхнее.
# In place of the list while there are no rules.
color-rules-empty = Задайте письмам цвет фона в зависимости от отправителя или темы.
color-rules-new = Новое правило
# The button on a rule in the list, which opens the full form.
color-rules-edit = Изменить
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Удалить…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Удалить это правило цвета?
color-rules-delete-confirm = Удалить правило

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] Домен отправителя совпадает с { $domain }
       *[later] домен отправителя совпадает с { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] Домен отправителя не совпадает с { $domain }
       *[later] домен отправителя не совпадает с { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] Отправитель совпадает с { $address }
       *[later] отправитель совпадает с { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] Отправитель не совпадает с { $address }
       *[later] отправитель не совпадает с { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] Тема содержит «{ $text }»
       *[later] тема содержит «{ $text }»
    }
color-rules-words-subject-not =
    { $place ->
        [first] Тема не содержит «{ $text }»
       *[later] тема не содержит «{ $text }»
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] Есть ярлык «{ $label }»
       *[later] есть ярлык «{ $label }»
    }
color-rules-words-label-not =
    { $place ->
        [first] Нет ярлыка «{ $label }»
       *[later] нет ярлыка «{ $label }»
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Есть вложение
       *[later] есть вложение
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Нет вложений
       *[later] нет вложений
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] Не прочитано
       *[later] не прочитано
    }
color-rules-words-read =
    { $place ->
        [first] Прочитано
       *[later] прочитано
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } и { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
