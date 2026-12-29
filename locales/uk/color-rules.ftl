# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Колір: { $color }

## The colors

color-rules-red = червоний
color-rules-orange = помаранчевий
color-rules-yellow = жовтий
color-rules-green = зелений
color-rules-teal = бірюзовий
color-rules-blue = синій
color-rules-purple = фіолетовий
color-rules-pink = рожевий

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Виділяти такі листи кольором…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Виділяти листи кольором
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Які листи виділяти
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = Від { $address }
color-rules-from-domain = Від усіх із домену { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = З цією темою…
# The name of that field, and its hint while it is empty.
color-rules-subject = Слова в темі
# Over the eight colors.
color-rules-color = Колір
# Opens the full form for a rule.
color-rules-more = Інші параметри…
color-rules-add = Додати правило
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Оновити правило
color-rules-update-note = Це оновить правило, яке у вас уже є, увімкне його й перемістить на самий верх.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Як вибирати листи
color-rules-form = Форма
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Нове правило кольору
color-rules-title-edit = Змінити правило кольору
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Синтаксис пошуку
# Over the conditions: mail has to meet every one of them.
color-rules-all = Мають виконуватися всі умови
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Умова { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Що перевіряти
color-rules-match-a11y = Як має збігатися
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Домен відправника
color-rules-field-sender = Відправник
color-rules-field-subject = Тема
color-rules-field-label = Мітка
color-rules-field-attachment = Вкладення
# Whether the mail is unread or read.
color-rules-field-status = Стан
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = збігається з
color-rules-is-not = не збігається з
# Between "Subject" and words in it.
color-rules-contains = містить
color-rules-contains-not = не містить
# After "Attachment": the mail has one, or has none.
color-rules-has = є
color-rules-has-none = немає
# After "Status": the mail is unread, or is read.
color-rules-unread = не прочитано
color-rules-read = прочитано
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = name@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Виберіть мітку
color-rules-no-labels = Міток поки немає
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Введіть повну адресу, наприклад name@example.com. Щоб охопити всіх у домені, виберіть «Домен відправника».
# Under a domain that is not one.
color-rules-not-a-domain = Введіть один домен, наприклад example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Вилучити умову { $n }
color-rules-add-condition = Додати умову
# Over the field for search text, and its name.
color-rules-same-syntax = Той самий синтаксис, що й у пошуку
# Under that field.
color-rules-search-unread = Це не вдається прочитати як пошуковий запит, тому зберегти його не можна.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Текст пошуку збігається й з частинами імен та адрес, тому може виділити більше листів, ніж форма.
color-rules-search-never = Частину цього не можна перевірити за списком, тому це правило нічого не виділить.
color-rules-search-later = Деякі рядки отримають колір лише після завантаження їхніх листів.
color-rules-search-partial = Звичайні слова шукаються в іменах, темах і попередньому перегляді, а не в усьому листі.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Попередній перегляд на листах, які вже є у списку
# In their place when no conversation in the list matches.
color-rules-preview-none = У цьому списку поки нічого не збігається.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Це замінить інше правило, яке відповідає тим самим листам.
color-rules-save = Зберегти правило

## Settings › Appearance › Color rules

settings-color-rules = Правила кольорів
# Over the list of rules. The highest is the first in the list.
color-rules-order = Якщо підходить кілька правил, діє найвище.
# In place of the list while there are no rules.
color-rules-empty = Надайте листам колір фону залежно від відправника або теми.
color-rules-new = Нове правило
# The button on a rule in the list, which opens the full form.
color-rules-edit = Змінити
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Видалити…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Видалити це правило кольору?
color-rules-delete-confirm = Видалити правило

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] Домен відправника збігається з { $domain }
       *[later] домен відправника збігається з { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] Домен відправника не збігається з { $domain }
       *[later] домен відправника не збігається з { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] Відправник збігається з { $address }
       *[later] відправник збігається з { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] Відправник не збігається з { $address }
       *[later] відправник не збігається з { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] Тема містить «{ $text }»
       *[later] тема містить «{ $text }»
    }
color-rules-words-subject-not =
    { $place ->
        [first] Тема не містить «{ $text }»
       *[later] тема не містить «{ $text }»
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] Є мітка «{ $label }»
       *[later] є мітка «{ $label }»
    }
color-rules-words-label-not =
    { $place ->
        [first] Немає мітки «{ $label }»
       *[later] немає мітки «{ $label }»
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Є вкладення
       *[later] є вкладення
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Немає вкладень
       *[later] немає вкладень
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
color-rules-words-list = { $rest } і { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
