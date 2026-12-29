# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Перегляд вашої пошти…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Архівувати всі
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Відкрити { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others =
    { $n ->
        [one] Ще { $n } лист:
        [few] Ще { $n } листи:
        [many] Ще { $n } листів:
       *[other] Ще { $n } листа:
    }
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Скринька
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Нові відправники
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
        [one] і ще { $n } лист
        [few] і ще { $n } листи
        [many] і ще { $n } листів
       *[other] і ще { $n } листа
    }
# { $name } is a person or a company.
mcp-view-blocked = Заблоковано: { $name }
mcp-view-left-list = Вас відписано від розсилки: { $name }
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Дайте відповідь у вікні Nimbra.
# The user said no there.
mcp-view-nothing-changed = Нічого не змінено.
mcp-view-mailbox-empty = У цій скриньці більше нічого не залишилося.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Усе готово
mcp-view-nothing-left = Тут більше нічого не залишилося.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
        [one] { $n } лист повернеться пізніше.
        [few] { $n } листи повернуться пізніше.
        [many] { $n } листів повернуться пізніше.
       *[other] { $n } листа повернеться пізніше.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Архівовано: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } повернеться: { $when }
mcp-view-archived-all =
    { $n ->
        [one] Архівовано { $n } лист
        [few] Архівовано { $n } листи
        [many] Архівовано { $n } листів
       *[other] Архівовано { $n } листа
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Деякі листи не вдалося архівувати.
mcp-view-file-opened = Файл { $file } відкрито на вашому комп’ютері.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Дай відповідь на лист, вибраний мною у списку Nimbra
# The assistant's app can't take that message.
mcp-view-ask-yourself = Попросіть у розмові відповісти на цей лист.
mcp-view-opening = Відкриття…
mcp-view-cut = Кінець цього листа є в Nimbra.

## The draft

mcp-view-writing = Створення чернетки…
mcp-view-no-subject = Без теми
# For screen readers: the text field.
mcp-view-draft-text = Текст чернетки
# { $address } is the account it is sent from.
mcp-view-from = Від { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Вилучити { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Відкрити в Nimbra
mcp-view-opened-in-nimbra = Відкрито в редакторі Nimbra.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Редагувати тут
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = Нижче додадуться підпис і цитований лист.
mcp-view-signed = Нижче додасться підпис.
mcp-view-quoted = Нижче додасться цитований лист.
# What became of the draft.
mcp-view-made = Чернетку створено, вона доступна в Nimbra.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Чернетку створено, надіслати її можна з Nimbra.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Чернетку створено, надіслати її можна з Nimbra на комп’ютері.
mcp-view-edits = Ваші зміни буде надіслано разом із листом. Якщо відкрити його, вони збережуться в Nimbra.
mcp-view-edited = Змінено тут
mcp-view-confirm-there = Очікування вашого підтвердження в Nimbra…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Підтверджено: Nimbra надсилає лист.
mcp-view-sent = Надіслано.
mcp-view-not-sent = Не надіслано.
mcp-view-deleted = Чернетку видалено.
mcp-view-gone = Цю чернетку вже надіслано, видалено або відкрито для роботи в Nimbra.
mcp-view-scheduled = Заплановано в Nimbra: щоб внести зміни, скасуйте там розклад.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Тим часом цю чернетку змінено в іншому місці.
mcp-view-see-theirs = Показати нову
mcp-view-keep-mine = Залишити мою

## When something doesn't work

mcp-view-failed = Не вдалося. Спробуйте ще раз трохи згодом або зробіть це в Nimbra.
mcp-view-error-level = Цей обліковий запис такого не дозволяє. Змінити це можна в розділі «Параметри › Асистенти MCP».
mcp-view-error-busy = Nimbra зараз зайнята. Спробуйте ще раз трохи згодом.
mcp-view-error-too-many = Забагато запитів одночасно. Спробуйте ще раз за хвилину.
mcp-view-error-asking = Nimbra запитує вас про інше. Спершу дайте відповідь на це.
mcp-view-error-open = У Nimbra відкрито щось інше. Спершу завершіть або закрийте це.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Там більше ніхто не чекає на відповідь.
