# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Готово
reading-delete = Удалить
reading-mark-done = Отметить готовым
reading-snooze = Отложить
reading-star = Пометить
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = Прочитано
reading-word-unread = Не прочитано
reading-word-move = Переместить
reading-remove-star = Снять пометку
reading-labels = Ярлыки
reading-tags = Теги
reading-move-to = Переместить
reading-move-to-trash = Переместить в корзину
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Удалить черновик
reading-more-actions = Другие действия
reading-back-to-list = Назад к списку
reading-toggle-list = Показать или скрыть список писем
reading-edit-draft = Изменить черновик
reading-edit-draft-tip = Открыть этот черновик в редакторе
reading-previous-thread = Предыдущая цепочка
reading-next-thread = Следующая цепочка

# The bar that finds words in the open conversation.
reading-find-placeholder = Найти в этой цепочке
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } из { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } из { $total }+
reading-find-none = Ничего не найдено
reading-find-previous = Предыдущее совпадение
reading-find-next = Следующее совпадение
reading-find-close = Закрыть
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = Показать совпадения в свёрнутом тексте

## A message's header

reading-reply-to-message = Ответить на это письмо
reading-reply-all-to-message = Ответить всем на это письмо
reading-forward-message = Переслать это письмо
reading-text-size = Размер текста
reading-message-actions = Другие действия с этим письмом
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = До { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = кому: { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = кому: { $first }, { $second } и ещё { $n }
reading-to-you = вам
reading-to-undisclosed = скрытым получателям
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = мне
# The sender, when it is one of the user's own addresses without a name.
reading-me = Я

## The details card under a message's header

reading-field-from = От
reading-field-to = Кому
reading-field-cc = Копия
reading-field-reply-to = Ответ
reading-field-date = Дата
# The header as text, copied by "Copy all": one line each.
reading-copied-from = От: { $value }
reading-copied-to = Кому: { $value }
reading-copied-cc = Копия: { $value }
reading-copied-reply-to = Ответ: { $value }
reading-copied-date = Дата: { $value }
# A pill beside the user's own address.
reading-you = Вы
reading-copied = Скопировано
reading-copy-all = Скопировать всё
reading-copy-address = Скопировать адрес
reading-copy-date = Скопировать дату
reading-code = Код подтверждения
reading-copy-code = Скопировать код

## Attachments

reading-quick-look = Быстрый просмотр
reading-show-in-folder = Показать в папке
reading-add-to-calendar = Добавить в календарь
reading-event-all-day = Весь день
reading-event-range = { $start } – { $end }
reading-event-cancelled = Отменено
reading-event-join = Присоединиться
reading-event-copy-phone = Скопировать номер
reading-saved = Сохранено
reading-save-ask = Сохранить…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Сохранено в папку «{ $folder }»
reading-save-to = Сохранить в папку «{ $folder }»
reading-save-all = Сохранить все
reading-save-picked = Сохранить { $n }
reading-files-dragged = { $n ->
    [one] { $n } файл
    [few] { $n } файла
    [many] { $n } файлов
   *[other] { $n } файла
}
reading-save-all-to = Сохранить все в «{ $folder }»
reading-drag-not-ready = { $name } ещё загружается. Перетащите его снова через минуту.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = ФАЙЛ
reading-attachments-need-account = Для вложений нужен подключённый аккаунт.
reading-preview-failed = Не удалось просмотреть файл: { $error }
reading-save-failed = Не удалось сохранить вложение: { $error }
reading-ask-save-failed = Не удалось спросить, куда сохранить: { $error }
reading-download-failed = Не удалось получить вложение: { $error }
reading-image-failed = Не удалось получить изображение: { $error }
reading-open-not-what-it-says = Содержимое вложения не совпадает с его названием, поэтому оно не открыто.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = Папки «{ $folder }» нет, поэтому файл сохранён в «Загрузки».

## The thread

reading-remove-label = Убрать ярлык
reading-remove-tag = Убрать тег
reading-in-trash-own-server = В корзине. Ваш почтовый сервер может удалить его через какое-то время.
reading-in-trash-gmail = В корзине. Gmail удалит его навсегда через 30 дней.
reading-restore = Восстановить
reading-in-spam = Это письмо в спаме. Будьте осторожны с его ссылками и вложениями.
reading-not-spam = Не спам
reading-unsubscribe = Отписаться
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Открывает { $host } в браузере, чтобы отписаться
reading-unsubscribe-opens-page = Открывает страницу рассылки в браузере, чтобы отписаться
reading-unsubscribe-prepares = Готовит письмо об отписке, которое вы отправите
reading-unsubscribe-invalid = Адрес для отписки от этой рассылки недействителен.
reading-unsubscribe-busy = Допишите или закройте то, что пишете, и снова нажмите «Отписаться».
reading-unsubscribe-asks = Просит { $host } отписать вас, не открывая страницу
reading-unsubscribed = Вы отписаны
reading-unsubscribe-sent = Запрос на отписку отправлен на { $host }.
reading-unsubscribe-refused = { $host } не принимает запрос. Снова нажмите «Отписаться», чтобы открыть страницу.
reading-expand-all = Развернуть все
reading-collapse-all = Свернуть все
# The button on a reply's quoted history.
reading-quoted-show = Показать скрытое
reading-quoted-hide = Скрыть развёрнутое
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } письмо не в корзине
        [few] { $n } письма не в корзине
        [many] { $n } писем не в корзине
       *[other] { $n } письма не в корзине
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } письмо не в спаме
        [few] { $n } письма не в спаме
        [many] { $n } писем не в спаме
       *[other] { $n } письма не в спаме
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } удалённое письмо
        [few] { $n } удалённых письма
        [many] { $n } удалённых писем
       *[other] { $n } удалённого письма
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } письмо в спаме
        [few] { $n } письма в спаме
        [many] { $n } писем в спаме
       *[other] { $n } письма в спаме
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } письмо в корзине или спаме
        [few] { $n } письма в корзине или спаме
        [many] { $n } писем в корзине или спаме
       *[other] { $n } письма в корзине или спаме
    }
reading-aside-show = Показать
reading-message-deleted = Удалено
reading-message-in-spam = В спаме
reading-message-draft = Черновик
reading-aside-hide = Скрыть
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } скрытое письмо
        [few] { $n } скрытых письма
        [many] { $n } скрытых писем
       *[other] { $n } скрытого письма
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = от: { $names }
reading-senders-two = { $a } и { $b }
reading-senders-three = { $a }, { $b } и { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } и ещё { $n }
        [few] { $a }, { $b } и ещё { $n }
        [many] { $a }, { $b } и ещё { $n }
       *[other] { $a }, { $b } и ещё { $n }
    }

## A message's body

reading-long-message = Это письмо длинное, поэтому оно показано не полностью.
reading-show-whole-message = Показать письмо целиком
reading-images-hidden = Внешние изображения скрыты для защиты вашей конфиденциальности.
reading-load-images = Загрузить изображения
reading-images-off = Изображения скрыты в режиме чтения.
reading-show-images = Показать изображения
reading-images-shown = Изображения показаны в режиме чтения.
reading-hide-images = Скрыть изображения
reading-images-always-from = Всегда от { $sender }
reading-images-unverified = Nimbra не удалось проверить этого отправителя.
reading-images-failed = Это письмо не прошло проверку отправителя, поэтому его изображения не загрузятся автоматически.
# An image that is not shown, with its description.
reading-image-alt = Изображение: { $alt }
reading-no-content = Нет содержимого
reading-load-failed = Не удалось загрузить это письмо.
reading-message-gone = Этого письма больше нет на сервере.
reading-show-failed = Не удалось показать это письмо.
reading-try-again = Повторить
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Кратко
reading-brief-from =
    { $n ->
        [one] из { $n } письма
        [few] из { $n } писем
        [many] из { $n } писем
       *[other] из { $n } письма
    }

## Notices

reading-no-html = У этого письма нет HTML-версии.
reading-original-unavailable = Исходный вид недоступен в этой системе.
reading-still-loading = Письмо ещё загружается. Повторите чуть позже.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Напечатано из Nimbra: { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Цепочка · { $n } письмо
        [few] Цепочка · { $n } письма
        [many] Цепочка · { $n } писем
       *[other] Цепочка · { $n } письма
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Письмо { $place } из { $n }
reading-print-message = Письмо
reading-print-no-subject = (без темы)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = кому: { $names }
reading-print-cc = копия: { $names }
reading-print-opened-pdf = На этом рабочем столе нет окна печати, поэтому открылся PDF. Распечатайте его оттуда.
reading-print-failed = Не удалось подготовить страницы к печати. Повторите чуть позже.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Это письмо слишком большое, чтобы показать его здесь.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } Б
reading-size-kb = { $size } КБ
reading-size-mb = { $size } МБ
reading-size-gb = { $size } ГБ
reading-size-tb = { $size } ТБ
reading-smime-signed = Подписано
reading-smime-signed-encrypted = Подписано и зашифровано
reading-smime-unverified = Подпись не проверена
reading-smime-mismatch = Подписавший не совпадает
reading-smime-invalid = Подпись недействительна
reading-smime-encrypted = Зашифровано
reading-smime-locked = Не удаётся расшифровать
reading-smime-trusted-detail = Подпись действительна, и её сертификат считается доверенным. Письмо не менялось с момента подписи.
reading-smime-unverified-detail = Подпись действительна, но её сертификат выдан центром, которому на этом { -device } не доверяют.
reading-smime-mismatch-detail = Подпись действительна, но её сертификат выдан для другого адреса, а не для адреса отправителя.
reading-smime-invalid-detail = Письмо изменилось после подписи, или подпись повреждена.
reading-smime-encrypted-detail = Это письмо было зашифровано для вас и расшифровано на этом { -device }.
reading-smime-locked-detail = Это письмо зашифровано для сертификата, которого нет на этом { -device }. Импортируйте его в Настройках, чтобы прочитать письмо.
reading-openpgp-unverified = Подписано, ключ не проверен
reading-openpgp-trusted-detail = Подпись действительна, и вы проверили этот ключ OpenPGP. Письмо не менялось с момента подписи.
reading-openpgp-unverified-detail = Подпись действительна. Чтобы убедиться, что ключ принадлежит отправителю, сверьте с ним отпечаток ключа, а затем отметьте ключ как проверенный в Настройках.
reading-openpgp-mismatch-detail = Подпись действительна, но её ключ OpenPGP принадлежит другому адресу, а не адресу отправителя.
reading-openpgp-locked-detail = Это письмо зашифровано с помощью OpenPGP. Добавьте свой ключ OpenPGP в Настройках, чтобы прочитать его.
reading-openpgp-changed = Ключ OpenPGP для { $address } изменился. Прежде чем доверять ему, уточните у владельца адреса, что новый отпечаток действительно его.
reading-openpgp-changed-before = Было: { $fingerprint }
reading-openpgp-changed-now = Стало: { $fingerprint }
reading-openpgp-attached-key = К этому письму прикреплён ключ OpenPGP. Добавьте его, чтобы писать его владельцу в зашифрованном виде.
reading-openpgp-add-key = Добавить ключ
reading-openpgp-key-added = Ключ OpenPGP для { $address } добавлен.
reading-openpgp-key-not-added = Не удалось добавить этот ключ.

reading-view-eml = Показать исходный код
reading-source-title = Исходный код сообщения
reading-source-tab-full = Всё письмо
reading-source-tab-headers = Заголовки
reading-source-copy-eml = Копировать исходный код
reading-source-copy-headers = Копировать заголовки
reading-source-save-eml = Сохранить исходный код
reading-source-loading = Загрузка исходного кода…
reading-source-unavailable = Исходный код недоступен для этого сообщения.
reading-source-failed = Не удалось загрузить исходный код: { $error }
reading-source-truncated = Показаны первые 256 КБ, чтобы просмотр работал плавно. Используйте Копировать исходный код или Сохранить исходный код для всего письма.
reading-source-too-large = Это сообщение больше 10 МБ, поэтому оно не скопировано в буфер обмена. Используйте Сохранить исходный код.
reading-source-copied = Исходный код скопирован
reading-source-saved = Сохранено: { $name }
notes-add = Добавить заметку
notes-edit = Изменить заметку
notes-placeholder = Напишите заметку для себя…
notes-save = Сохранить заметку
notes-delete = Удалить заметку
notes-deleted = Заметка удалена


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = Ответить позже
reply-later-remove = Убрать из «Ответить позже»
reply-later-added = { $n ->
    [one] Добавлено в «Ответить позже»
    [few] Добавлено { $n } в «Ответить позже»
    [many] Добавлено { $n } в «Ответить позже»
   *[other] Добавлено { $n } в «Ответить позже»
}
reply-later-removed = { $n ->
    [one] Убрано из «Ответить позже»
    [few] Убрано { $n } из «Ответить позже»
    [many] Убрано { $n } из «Ответить позже»
   *[other] Убрано { $n } из «Ответить позже»
}
# Over the pile's list.
reply-later-count = { $n ->
    [one] { $n } ждёт ответа
    [few] { $n } ждут ответа
    [many] { $n } ждут ответа
   *[other] { $n } ждут ответа
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = Ответить подряд
reply-later-skip = Пропустить
reply-later-stop = Остановить
reply-later-all-answered = На всё отвечено
reply-later-empty-title = Отвечать не на что
reply-later-empty-line = Цепочки, которые вы добавите в «Ответить позже», будут ждать здесь.

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = Письмо от { $sender }, { $when }
reading-message-draft-a11y = Черновик от { $sender }, { $when }
reading-attachments-a11y = Вложения
reading-more-files = Ещё { $n }
reading-more-files-a11y =
    { $n ->
        [one] Показать ещё { $n } вложение
        [few] Показать ещё { $n } вложения
        [many] Показать ещё { $n } вложений
       *[other] Показать ещё { $n } вложения
    }
reading-labels-a11y = Ярлыки

reading-also-in = Также в { $accounts }

screener-ask = { $name } пишет вам впервые. Принимать письма от этого отправителя?
screener-yes = Принять
screener-no = Заблокировать
screener-yes-tip = Принять: письма этого отправителя будут приходить во входящие
screener-no-tip = Заблокировать: письма этого отправителя будут попадать в «Заблокированные»
screener-let-in = { $name } теперь может вам писать
screener-offline = Нет подключения. Чтобы заблокировать отправителя, нужно подключение.
screener-not-saved = Не удалось изменить эту настройку.
scam-careful = Будьте осторожны с этим письмом.
scam-title = Это письмо может быть мошенническим
scam-title-company = Возможно, это письмо не от { $company }
scam-look-alike = Письмо пришло с { $domain }. Это похоже на { $like }, но это другой сайт.
scam-name-in-domain = Письмо пришло с { $domain }. Здесь используется название { $like }, но это другой сайт.
scam-other-ending = Письмо пришло с { $domain }, а не с { $like }.
scam-claims-company = Имя отправителя: «{ $name }», но письмо пришло с { $domain }.
scam-personal-mailbox = Имя отправителя: «{ $name }», но письмо пришло с личного ящика { $address }.
scam-unreadable-sender = Имя отправителя: «{ $name }», но его адрес невозможно прочитать.
scam-hosted-page = Ссылка ведёт на { $opens }, сервис, где страницу может создать кто угодно.
scam-link-mismatch = В ссылке указано { $shown }, но она открывает { $opens }.
scam-link-look-alike = В ссылке указано { $shown }, но она открывает { $opens }, который лишь похож на тот же сайт.
scam-opens-look-alike = Ссылка открывает { $opens }, сделанный похожим на { $like }.
scam-number-link = Ссылка открывает адрес из одних цифр, { $opens }.
scam-known-name = { $name } обычно пишет с { $usual }, а не с { $address }.
scam-failed-checks = В письме указано, что оно с { $domain }, но оно не прошло проверки, которые бы это подтвердили.
scam-address-in-name = В имени отправителя указан чужой адрес электронной почты: { $name }.
scam-risky-file = Файл { $name } может навредить вашему компьютеру.
scam-replies-elsewhere = Ответы уходят на другой адрес, { $address }.
scam-first-from-domain = Обычно вам не приходят письма с { $domain }.
scam-nameless = Письмо пришло с { $domain }, но его ссылки ведут на { $opens }, а в тексте не упомянуто ни то, ни другое.
scam-hidden-text = В письме скрыто много текста, это уловка для обхода спам-фильтров.
scam-impossible-address = Адрес отправителя { $address } не может быть настоящим.
scam-odd-letters = В «{ $text }» скрыты невидимые или похожие на другие буквы.
scam-your-name = В имени отправителя указано ваше имя, { $name }, но письмо пришло не с вашего адреса.
scam-mailbox-notice = Письмо касается вашего почтового ящика, но ничто не указывает на то, что его отправил ваш почтовый провайдер.
scam-greets-by-address = В письме к вам обращаются по адресу почты, а не по имени.
scam-only-picture = Письмо состоит только из картинки, и ничто не подтверждает, кто его отправил.
scam-to-spam = Переместить в спам
scam-trust = Доверять отправителю
scam-link-title = Эта ссылка ведёт в другое место
scam-link-detail = В тексте указано { $shown }, но ссылка открывает { $opens }.
scam-link-stay = Не открывать
scam-link-open = Всё равно открыть

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = История переписки: { $name }
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = Показать все
reading-person-none = Других цепочек нет
reading-person-about = Об отправителе
reading-person-count =
    { $n ->
        [one] { $n } другая цепочка
        [few] { $n } другие цепочки
       *[other] { $n } других цепочек
    }
reading-person-count-over = Более { $n } других цепочек
reading-person-show-in = Всегда показывать в
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }: { $text }
