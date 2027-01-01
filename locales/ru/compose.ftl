# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Новое письмо
compose-reply = Ответ
compose-pill-draft = Черновик

# Fields
compose-from = От
compose-from-tip = Отправить с другого адреса
compose-add-account = Добавить аккаунт
compose-to = Кому
compose-cc = Копия
compose-bcc = Скрытая
compose-subject = Тема
compose-body-placeholder = Напишите письмо…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Копия и скрытая
compose-add-cc-bcc = Добавить копию и скрытую копию
compose-hide-cc-bcc = Скрыть копию и скрытую копию
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = Показать поля адресов
compose-hide-addresses = Скрыть поля адресов
compose-moving-attachments = Перенос вложений…

# The formatting toolbar (tooltips).
compose-format-bold = Жирный
compose-format-italic = Курсив
compose-format-underline = Подчёркнутый
compose-format-link = Ссылка
compose-format-bullets = Маркированный список
compose-format-numbers = Нумерованный список
compose-format-quote = Цитата
compose-format-clear = Очистить форматирование

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Открепить
compose-dock = Под цепочкой
compose-open-window = Открыть в отдельном окне
compose-close = Закрыть
compose-back-into-window = Вернуть в окно

# Attachments
compose-attach = Вложить
compose-attach-files = Вложить файлы
compose-preview-file = Просмотр
compose-remove-file = Удалить
compose-files-fold = Показать одну строку
compose-files-unfold = Показать все вложения
compose-no-folders = Папки нельзя вложить. Сначала сожмите их в ZIP.
compose-too-large = Вложения могут занимать не более 25 МБ в сумме.
compose-paste-picture-failed = Не удалось вставить изображение.
compose-paste-file-failed = Не удалось прочитать скопированный файл.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Отправка…
compose-status-saving = Сохранение…
compose-status-saved = Сохранено в черновиках
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = Сохранено локально
compose-status-sample = Деморежим: ничего не отправляется.
# The account it would be sent from is signed out.
compose-status-signed-out = Войдите снова, чтобы отправить.
compose-status-drop = Перетащите файлы сюда, чтобы вложить их.
compose-discard-draft = Удалить черновик
compose-send-later = Отправить позже
compose-send-later-tip = Отправляется с этого { -device }, пока Nimbra запущена
compose-send = Отправить

# Asked when a composer with something written is closed.
compose-save-title = Сохранить черновик?
compose-save-detail = Сохраните его в черновиках, чтобы закончить позже, или удалите написанное.
compose-discard = Удалить
compose-cancel = Отменить
compose-save-draft = Сохранить черновик

# Notices and errors
compose-draft-discarded = Черновик удалён
compose-draft-saved = Черновик сохранён
compose-desk-busy = Сначала допишите письмо в том окне, затем верните это обратно.
compose-not-connected = Этот аккаунт ещё не подключён. Повторите чуть позже.
compose-sample-mode-drafts = Деморежим: черновики не сохраняются.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Черновик не сохранён: { $error }
compose-not-deleted = Черновик не удалён: { $error }
compose-from-not-changed = Отправитель не изменён: не удалось прочитать вложения ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = «{ $subject }» требует внимания: { $error }
compose-still-saving = Этот черновик ещё сохраняется. Повторите чуть позже.
compose-draft-deleted-elsewhere = Этот черновик удалён на другом устройстве. Продолжайте писать, чтобы сохранить его как новый черновик.
compose-draft-gone-on-send = Не отправлено: этот черновик отправлен или удалён на другом устройстве. Отправьте снова, чтобы отправить его как новое письмо.
compose-sent-elsewhere = Это письмо уже отправлено с другого устройства. Продолжайте писать, чтобы сохранить изменения как новый черновик.
compose-forwarded-gone = Пересылаемого письма больше нет на сервере, поэтому его вложения удалены. Отправьте своё письмо без них или перешлите письмо заново оттуда, где оно сейчас.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Вставьте или напишите HTML-код подписи
compose-editor-signature-tip = Выбрать подпись
compose-editor-quote-remove = Удалить цитату
compose-editor-signature-add = Добавить подпись
compose-editor-signature-edited = Изменена
compose-editor-quote-tip = Показать цитируемое письмо
compose-editor-label = Письмо
compose-editor-link-placeholder = Вставьте или введите ссылку и нажмите Return
compose-smime-sign = Подписать вашим сертификатом
compose-smime-signed = Подписано вашим сертификатом
compose-smime-encrypt = Зашифровать
compose-smime-encrypted = Зашифровано для получателей
compose-smime-no-certificate = Это письмо нужно подписать или зашифровать, но у этого аккаунта нет сертификата на этом { -device }. Отключите оба параметра или импортируйте сертификат в Настройках.
compose-smime-missing =
    { $count ->
        [one] Нельзя зашифровать для { $addresses }: для этого адреса ещё нет сертификата. Его принесёт подписанное письмо с этого адреса.
        [few] Нельзя зашифровать для { $addresses }: для этих адресов ещё нет сертификатов. Их принесёт подписанное письмо с каждого из них.
        [many] Нельзя зашифровать для { $addresses }: для этих адресов ещё нет сертификатов. Их принесёт подписанное письмо с каждого из них.
       *[other] Нельзя зашифровать для { $addresses }: для этих адресов ещё нет сертификатов. Их принесёт подписанное письмо с каждого из них.
    }
compose-openpgp-sign = Подписать вашим ключом OpenPGP
compose-openpgp-signed = Подписано вашим ключом OpenPGP
compose-openpgp-attach-key = Прикрепить мой открытый ключ
compose-openpgp-key-attached = Ваш открытый ключ прикреплён
compose-openpgp-key-not-attached = Не удалось прикрепить ваш открытый ключ.
compose-openpgp-no-key = Это письмо нужно подписать или зашифровать, но у этого аккаунта нет ключа OpenPGP на этом { -device }. Отключите оба параметра или добавьте ключ в Настройках.
compose-openpgp-missing =
    { $count ->
        [one] Нельзя зашифровать для { $addresses }: для этого адреса ещё нет ключа OpenPGP.
        [few] Нельзя зашифровать для { $addresses }: для этих адресов ещё нет ключей OpenPGP.
        [many] Нельзя зашифровать для { $addresses }: для этих адресов ещё нет ключей OpenPGP.
       *[other] Нельзя зашифровать для { $addresses }: для этих адресов ещё нет ключей OpenPGP.
    }
compose-openpgp-find =
    { $count ->
        [one] Найти ключ
        [few] Найти ключи
        [many] Найти ключи
       *[other] Найти ключи
    }
compose-openpgp-finding =
    { $count ->
        [one] Поиск ключа…
        [few] Поиск ключей…
        [many] Поиск ключей…
       *[other] Поиск ключей…
    }
compose-openpgp-none-on-domain =
    { $count ->
        [one] Домен этого адреса не публикует ключ. Можно поискать на keys.openpgp.org, но тогда этот сервис узнает, чей ключ вы искали.
        [few] Домены этих адресов не публикуют ключи. Можно поискать на keys.openpgp.org, но тогда этот сервис узнает, чьи ключи вы искали.
        [many] Домены этих адресов не публикуют ключи. Можно поискать на keys.openpgp.org, но тогда этот сервис узнает, чьи ключи вы искали.
       *[other] Домены этих адресов не публикуют ключи. Можно поискать на keys.openpgp.org, но тогда этот сервис узнает, чьи ключи вы искали.
    }
compose-openpgp-none-on-server =
    { $count ->
        [one] На keys.openpgp.org для этого адреса тоже нет ключа. Попросите получателя прислать вам свой ключ или отключите шифрование.
        [few] На keys.openpgp.org для этих адресов тоже нет ключей. Попросите получателей прислать вам свои ключи или отключите шифрование.
        [many] На keys.openpgp.org для этих адресов тоже нет ключей. Попросите получателей прислать вам свои ключи или отключите шифрование.
       *[other] На keys.openpgp.org для этих адресов тоже нет ключей. Попросите получателей прислать вам свои ключи или отключите шифрование.
    }
compose-openpgp-search-server = Искать на keys.openpgp.org
compose-openpgp-search-failed = Поиск не удался: { $error }
compose-openpgp-found = Ключи найдены. Теперь письмо можно отправить зашифрованным.
compose-format-undo = Отменить
compose-format-redo = Повторить
compose-format-font = Шрифт
compose-format-size = Размер
compose-format-strikethrough = Зачёркнутый
compose-format-color = Цвет текста
compose-format-align = Выравнивание
compose-format-outdent = Уменьшить отступ
compose-format-indent = Увеличить отступ
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Моноширинный
compose-font-wide = Широкий
compose-font-narrow = Узкий
compose-size-small = Мелкий
compose-size-normal = Обычный
compose-size-large = Крупный
compose-size-huge = Огромный
compose-color-background = Цвет фона
compose-color-text = Цвет текста
compose-color-default = Цвет по умолчанию
compose-align-left = По левому краю
compose-align-center = По центру
compose-align-right = По правому краю
compose-editor-link-go = Перейти по ссылке:
compose-editor-link-change = Изменить
compose-editor-link-remove = Удалить
compose-image-small = Маленький
compose-image-fit = Оптимально
compose-image-original = Исходный размер
compose-image-full = Во всю ширину
compose-image-beside = Рядом с текстом
compose-image-inline = В тексте
compose-image-alt = Альтернативный текст
compose-image-alt-edit = Изменить альтернативный текст
compose-image-alt-placeholder = Опишите изображение для тех, кто не может его увидеть
compose-image-remove = Удалить
compose-forgot-attachment = Вы написали «{ $word }», но ничего не вложено. Хотели прикрепить файлы?
compose-forgot-subject = У этого письма нет темы.
compose-add-subject = Добавить тему
compose-send-anyway = Всё равно отправить
compose-attachment-words = во вложении, вложение, вложения, прикрепил, прикрепила, прикрепляю, прилагаю
compose-answer-reply = Ответить
compose-answer-reply-all = Ответить всем
compose-answer-forward = Переслать
compose-answer-tip = Ответить, ответить всем или переслать

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = Письмо
compose-toolbar-a11y = Форматирование
compose-remove-recipient-a11y = Удалить { $address }
compose-attachments-a11y = Вложения
compose-suggestions-a11y = Подсказки
compose-signature-a11y = Подпись
compose-quoted-a11y = Цитируемое письмо
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position } из { $count }
compose-suggestion-address-a11y = { $address }, { $position } из { $count }

compose-editor-quote-failed = Предпросмотр недоступен. Цитата будет отправлена.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Шаблоны
compose-templates-search = Поиск шаблонов
compose-templates-none = Нет сохранённых шаблонов
compose-templates-none-yet = Шаблонов пока нет. Создайте шаблон кнопкой «Новый шаблон» в разделе «Настройки › Написание» или командой «Сохранить как шаблон», когда пишете письмо.
compose-templates-save = Сохранить как шаблон…
compose-templates-manage = Управление шаблонами…
compose-templates-save-title = Сохранить как шаблон
compose-templates-save-detail = Сохраняет тему и текст письма. Получатели, вложения, подпись и цитата не сохраняются.
compose-templates-name = Название шаблона
# The name a template gets when none is typed.
compose-templates-untitled = Без названия
compose-templates-replace = Заменить
compose-templates-do-save = Сохранить
compose-templates-replaces = Шаблон с таким названием уже есть. Заменить его?
# Under the name field until a name already used is typed.
compose-templates-replace-how = Чтобы заменить существующий шаблон, введите его название.
compose-templates-saved = Сохранено как шаблон «{ $name }»
compose-templates-empty = Напишите что-нибудь в письме, чтобы сохранить его как шаблон.
compose-templates-too-large = Слишком большой для шаблона. Уберите изображение и попробуйте снова.
compose-templates-full = Шаблонов может быть не больше { $n }. Удалите один в разделе «Настройки › Написание».
compose-templates-no-room = Для шаблонов больше нет места. Удалите один в разделе «Настройки › Написание».
compose-templates-taken = Шаблон с таким названием уже есть.
scam-reply-note = Это письмо отправлено от { $name } <{ $address }>, но ответы уходят на { $reply }, адрес, на который вы никогда не писали.
scam-reply-warned = Письмо, на которое вы отвечаете, может быть мошенническим. Ваш ответ уйдёт не на { $address }, а на { $reply }, адрес, на который вы никогда не писали.
scam-reply-instead = Ответить на { $address }
