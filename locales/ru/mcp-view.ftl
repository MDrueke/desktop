# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Просмотр вашей почты…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Архивировать все
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Открыть { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others =
    { $n ->
        [one] Ещё { $n } письмо:
        [few] Ещё { $n } письма:
        [many] Ещё { $n } писем:
       *[other] Ещё { $n } письма:
    }
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Почтовый ящик
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Новые отправители
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
        [one] и ещё { $n } письмо
        [few] и ещё { $n } письма
        [many] и ещё { $n } писем
       *[other] и ещё { $n } письма
    }
# { $name } is a person or a company.
mcp-view-blocked = Заблокировано: { $name }
mcp-view-left-list = Вы отписаны от рассылки: { $name }
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Ответьте в окне Nimbra.
# The user said no there.
mcp-view-nothing-changed = Ничего не изменено.
mcp-view-mailbox-empty = В этом ящике больше ничего не осталось.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Всё готово
mcp-view-nothing-left = Здесь больше ничего не осталось.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
        [one] { $n } письмо вернётся позже.
        [few] { $n } письма вернутся позже.
        [many] { $n } писем вернутся позже.
       *[other] { $n } письма вернётся позже.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Архивировано: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } вернётся: { $when }
mcp-view-archived-all =
    { $n ->
        [one] Архивировано { $n } письмо
        [few] Архивировано { $n } письма
        [many] Архивировано { $n } писем
       *[other] Архивировано { $n } письма
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Некоторые письма не удалось архивировать.
mcp-view-file-opened = Файл { $file } открыт на вашем компьютере.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Ответь на письмо, выбранное мной в списке Nimbra
# The assistant's app can't take that message.
mcp-view-ask-yourself = Попросите в разговоре ответить на это письмо.
mcp-view-opening = Открытие…
mcp-view-cut = Окончание этого письма есть в Nimbra.

## The draft

mcp-view-writing = Создание черновика…
mcp-view-no-subject = Без темы
# For screen readers: the text field.
mcp-view-draft-text = Текст черновика
# { $address } is the account it is sent from.
mcp-view-from = От { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Удалить { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Открыть в Nimbra
mcp-view-opened-in-nimbra = Открыто в редакторе Nimbra.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Изменить здесь
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = Ниже добавятся подпись и цитируемое письмо.
mcp-view-signed = Ниже добавится подпись.
mcp-view-quoted = Ниже добавится цитируемое письмо.
# What became of the draft.
mcp-view-made = Черновик создан и доступен в Nimbra.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Черновик создан, отправить его можно из Nimbra.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Черновик создан, отправить его можно из Nimbra на компьютере.
mcp-view-edits = Ваши правки уйдут вместе с письмом. Если открыть его, они сохранятся в Nimbra.
mcp-view-edited = Изменено здесь
mcp-view-confirm-there = Ожидание вашего подтверждения в Nimbra…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Подтверждено: Nimbra отправляет письмо.
mcp-view-sent = Отправлено.
mcp-view-not-sent = Не отправлено.
mcp-view-deleted = Черновик удалён.
mcp-view-gone = Этот черновик уже отправлен, удалён или открыт для работы в Nimbra.
mcp-view-scheduled = Запланировано в Nimbra: чтобы внести правки, отмените там отправку.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Тем временем этот черновик изменился в другом месте.
mcp-view-see-theirs = Показать новую версию
mcp-view-keep-mine = Оставить мою

## When something doesn't work

mcp-view-failed = Не получилось. Повторите чуть позже или сделайте это в Nimbra.
mcp-view-error-level = Этот аккаунт такого не разрешает. Изменить это можно в разделе «Настройки › Ассистенты MCP».
mcp-view-error-busy = Nimbra сейчас занята. Повторите чуть позже.
mcp-view-error-too-many = Слишком много запросов сразу. Повторите через минуту.
mcp-view-error-asking = Nimbra спрашивает вас о другом. Сначала ответьте на этот вопрос.
mcp-view-error-open = В Nimbra открыто что-то другое. Сначала закончите или закройте это.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Там больше никто не ждёт ответа.
