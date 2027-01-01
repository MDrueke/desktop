# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Новий лист
compose-reply = Відповідь
compose-pill-draft = Чернетка

# Fields
compose-from = Від
compose-from-tip = Надіслати з іншої адреси
compose-add-account = Додати обліковий запис
compose-to = Кому
compose-cc = Копія
compose-bcc = Прихована копія
compose-subject = Тема
compose-body-placeholder = Напишіть свій лист…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Копія й прихована
compose-add-cc-bcc = Додати копію й приховану копію
compose-hide-cc-bcc = Сховати копію й приховану копію
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = Показати поля адрес
compose-hide-addresses = Сховати поля адрес
compose-moving-attachments = Переміщення вкладень…

# The formatting toolbar (tooltips).
compose-format-bold = Жирний
compose-format-italic = Курсив
compose-format-underline = Підкреслений
compose-format-link = Посилання
compose-format-bullets = Маркований список
compose-format-numbers = Нумерований список
compose-format-quote = Цитата
compose-format-clear = Очистити форматування

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Відкріпити
compose-dock = Під розмовою
compose-open-window = Відкрити в окремому вікні
compose-close = Закрити
compose-back-into-window = Назад у вікно

# Attachments
compose-attach = Вкласти
compose-attach-files = Вкласти файли
compose-preview-file = Перегляд
compose-remove-file = Вилучити
compose-files-fold = Показати один рядок
compose-files-unfold = Показати всі вкладення
compose-no-folders = Папки не можна вкласти. Спершу заархівуйте їх у ZIP.
compose-too-large = Загальний розмір вкладень не може перевищувати 25 МБ.
compose-paste-picture-failed = Не вдалося вставити зображення.
compose-paste-file-failed = Не вдалося прочитати скопійований файл.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Надсилання…
compose-status-saving = Збереження…
compose-status-saved = Збережено в «Чернетках»
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = Збережено локально
compose-status-sample = Демо-режим: нічого не надсилається.
# The account it would be sent from is signed out.
compose-status-signed-out = Увійдіть знову, щоб надіслати.
compose-status-drop = Перетягніть файли сюди, щоб вкласти їх.
compose-discard-draft = Відхилити чернетку
compose-send-later = Надіслати пізніше
compose-send-later-tip = Надсилається, поки Nimbra працює на цьому { -device }
compose-send = Надіслати

# Asked when a composer with something written is closed.
compose-save-title = Зберегти цю чернетку?
compose-save-detail = Залиште її в «Чернетках», щоб завершити пізніше, або відхиліть написане.
compose-discard = Відхилити
compose-cancel = Скасувати
compose-save-draft = Зберегти чернетку

# Notices and errors
compose-draft-discarded = Чернетку відхилено
compose-draft-saved = Чернетку збережено
compose-desk-busy = Спершу завершіть лист у тому вікні, а потім поверніть цей.
compose-not-connected = Цей обліковий запис ще не підключено. Спробуйте ще раз за мить.
compose-sample-mode-drafts = Демо-режим: чернетки не зберігаються.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Чернетку не збережено: { $error }
compose-not-deleted = Чернетку не видалено: { $error }
compose-from-not-changed = Поле «Від» не змінено: не вдалося прочитати вкладення ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = «{ $subject }» потребує уваги: { $error }
compose-still-saving = Ця чернетка ще зберігається. Спробуйте ще раз за мить.
compose-draft-deleted-elsewhere = Цю чернетку видалено на іншому пристрої. Пишіть далі, щоб зберегти її як нову чернетку.
compose-draft-gone-on-send = Не надіслано: цю чернетку надіслано або видалено на іншому пристрої. Надішліть ще раз, щоб надіслати її як новий лист.
compose-sent-elsewhere = Цей лист уже надіслано з іншого пристрою. Пишіть далі, щоб зберегти зміни як нову чернетку.
compose-forwarded-gone = Листа, який ви пересилаєте, більше немає на сервері, тому його вкладення вилучено. Надішліть свій лист без них або перешліть лист знову звідти, де він зараз.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Вставте або напишіть HTML підпису
compose-editor-signature-tip = Вибрати підпис
compose-editor-quote-remove = Вилучити цитату
compose-editor-signature-add = Додати підпис
compose-editor-signature-edited = Змінено
compose-editor-quote-tip = Показати цитований лист
compose-editor-label = Лист
compose-editor-link-placeholder = Вставте або введіть посилання й натисніть Return
compose-smime-sign = Підписати вашим сертифікатом
compose-smime-signed = Підписано вашим сертифікатом
compose-smime-encrypt = Зашифрувати
compose-smime-encrypted = Зашифровано для одержувачів
compose-smime-no-certificate = Цей лист треба підписати або зашифрувати, але цей обліковий запис не має сертифіката на цьому { -device }. Вимкніть обидва параметри або імпортуйте сертифікат у Параметрах.
compose-smime-missing =
    { $count ->
        [one] Не вдається зашифрувати для { $addresses }: для цієї адреси ще немає сертифіката. Його принесе підписаний лист із цієї адреси.
        [few] Не вдається зашифрувати для { $addresses }: для цих адрес ще немає сертифікатів. Їх принесе підписаний лист із кожної з них.
        [many] Не вдається зашифрувати для { $addresses }: для цих адрес ще немає сертифікатів. Їх принесе підписаний лист із кожної з них.
       *[other] Не вдається зашифрувати для { $addresses }: для цих адрес ще немає сертифікатів. Їх принесе підписаний лист із кожної з них.
    }
compose-openpgp-sign = Підписати вашим ключем OpenPGP
compose-openpgp-signed = Підписано вашим ключем OpenPGP
compose-openpgp-attach-key = Долучити мій відкритий ключ
compose-openpgp-key-attached = Ваш відкритий ключ долучено
compose-openpgp-key-not-attached = Не вдалося долучити ваш відкритий ключ.
compose-openpgp-no-key = Цей лист треба підписати або зашифрувати, але цей обліковий запис не має ключа OpenPGP на цьому { -device }. Вимкніть обидва параметри або додайте ключ у Параметрах.
compose-openpgp-missing =
    { $count ->
        [one] Не вдається зашифрувати для { $addresses }: для цієї адреси ще немає ключа OpenPGP.
        [few] Не вдається зашифрувати для { $addresses }: для цих адрес ще немає ключів OpenPGP.
        [many] Не вдається зашифрувати для { $addresses }: для цих адрес ще немає ключів OpenPGP.
       *[other] Не вдається зашифрувати для { $addresses }: для цих адрес ще немає ключів OpenPGP.
    }
compose-openpgp-find =
    { $count ->
        [one] Знайти ключ
        [few] Знайти ключі
        [many] Знайти ключі
       *[other] Знайти ключі
    }
compose-openpgp-finding =
    { $count ->
        [one] Пошук ключа…
        [few] Пошук ключів…
        [many] Пошук ключів…
       *[other] Пошук ключів…
    }
compose-openpgp-none-on-domain =
    { $count ->
        [one] Домен цієї адреси не публікує ключ. Можна пошукати на keys.openpgp.org, але тоді цей сервіс дізнається, чий ключ ви шукали.
        [few] Домени цих адрес не публікують ключі. Можна пошукати на keys.openpgp.org, але тоді цей сервіс дізнається, чиї ключі ви шукали.
        [many] Домени цих адрес не публікують ключі. Можна пошукати на keys.openpgp.org, але тоді цей сервіс дізнається, чиї ключі ви шукали.
       *[other] Домени цих адрес не публікують ключі. Можна пошукати на keys.openpgp.org, але тоді цей сервіс дізнається, чиї ключі ви шукали.
    }
compose-openpgp-none-on-server =
    { $count ->
        [one] На keys.openpgp.org для цієї адреси теж немає ключа. Попросіть одержувача надіслати вам свій ключ або вимкніть шифрування.
        [few] На keys.openpgp.org для цих адрес теж немає ключів. Попросіть одержувачів надіслати вам свої ключі або вимкніть шифрування.
        [many] На keys.openpgp.org для цих адрес теж немає ключів. Попросіть одержувачів надіслати вам свої ключі або вимкніть шифрування.
       *[other] На keys.openpgp.org для цих адрес теж немає ключів. Попросіть одержувачів надіслати вам свої ключі або вимкніть шифрування.
    }
compose-openpgp-search-server = Шукати на keys.openpgp.org
compose-openpgp-search-failed = Пошук не вдався: { $error }
compose-openpgp-found = Ключі знайдено. Тепер лист можна надіслати зашифрованим.
compose-format-undo = Скасувати
compose-format-redo = Повторити
compose-format-font = Шрифт
compose-format-size = Розмір
compose-format-strikethrough = Закреслений
compose-format-color = Колір тексту
compose-format-align = Вирівнювання
compose-format-outdent = Зменшити відступ
compose-format-indent = Збільшити відступ
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Моноширинний
compose-font-wide = Широкий
compose-font-narrow = Вузький
compose-size-small = Дрібний
compose-size-normal = Звичайний
compose-size-large = Великий
compose-size-huge = Величезний
compose-color-background = Колір фону
compose-color-text = Колір тексту
compose-color-default = Колір за замовчуванням
compose-align-left = За лівим краєм
compose-align-center = По центру
compose-align-right = За правим краєм
compose-editor-link-go = Перейти за посиланням:
compose-editor-link-change = Змінити
compose-editor-link-remove = Вилучити
compose-image-small = Малий
compose-image-fit = Оптимально
compose-image-original = Початковий розмір
compose-image-full = На всю ширину
compose-image-beside = Поруч із текстом
compose-image-inline = У тексті
compose-image-alt = Альтернативний текст
compose-image-alt-edit = Змінити альтернативний текст
compose-image-alt-placeholder = Опишіть зображення для тих, хто не може його побачити
compose-image-remove = Вилучити
compose-forgot-attachment = Ви написали «{ $word }», але нічого не вкладено. Хотіли прикріпити файли?
compose-forgot-subject = Цей лист не має теми.
compose-add-subject = Додати тему
compose-send-anyway = Усе одно надіслати
compose-attachment-words = у вкладенні, вкладення, прикріпив, прикріпила, прикріплюю, додаю файл
compose-answer-reply = Відповісти
compose-answer-reply-all = Відповісти всім
compose-answer-forward = Переслати
compose-answer-tip = Відповісти, відповісти всім або переслати

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = Лист
compose-toolbar-a11y = Форматування
compose-remove-recipient-a11y = Вилучити { $address }
compose-attachments-a11y = Вкладення
compose-suggestions-a11y = Підказки
compose-signature-a11y = Підпис
compose-quoted-a11y = Цитований лист
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position } з { $count }
compose-suggestion-address-a11y = { $address }, { $position } з { $count }

compose-editor-quote-failed = Попередній перегляд недоступний. Цитату буде надіслано.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Шаблони
compose-templates-search = Пошук шаблонів
compose-templates-none = Немає збережених шаблонів
compose-templates-none-yet = Шаблонів ще немає. Створіть шаблон кнопкою «Новий шаблон» у розділі «Параметри › Написання» або командою «Зберегти як шаблон», коли пишете лист.
compose-templates-save = Зберегти як шаблон…
compose-templates-manage = Керувати шаблонами…
compose-templates-save-title = Зберегти як шаблон
compose-templates-save-detail = Зберігає тему й текст листа. Одержувачі, вкладення, підпис і цитата не зберігаються.
compose-templates-name = Назва шаблону
# The name a template gets when none is typed.
compose-templates-untitled = Без назви
compose-templates-replace = Замінити
compose-templates-do-save = Зберегти
compose-templates-replaces = Шаблон із такою назвою вже є. Замінити його?
# Under the name field until a name already used is typed.
compose-templates-replace-how = Щоб замінити наявний шаблон, введіть його назву.
compose-templates-saved = Збережено як шаблон «{ $name }»
compose-templates-empty = Напишіть щось у листі, щоб зберегти його як шаблон.
compose-templates-too-large = Завеликий для шаблону. Приберіть зображення й спробуйте ще раз.
compose-templates-full = Шаблонів може бути не більше { $n }. Видаліть один у розділі «Параметри › Написання».
compose-templates-no-room = Для шаблонів більше немає місця. Видаліть один у розділі «Параметри › Написання».
compose-templates-taken = Шаблон із такою назвою вже є.
scam-reply-note = Цей лист надіслано від { $name } <{ $address }>, але відповіді надходять на { $reply }, адресу, на яку ви ніколи не писали.
scam-reply-warned = Лист, на який ви відповідаєте, може бути шахрайським. Ваша відповідь надійде не на { $address }, а на { $reply }, адресу, на яку ви ніколи не писали.
scam-reply-instead = Відповісти на { $address }
