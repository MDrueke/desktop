# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Переглянути
app-cancel = Скасувати
app-settings-window = Параметри

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra не вдалося прочитати ваші дані входу із { -secrets }. Нічого не видалено, і ви досі в системі. Спробуйте ще раз і дозвольте доступ, якщо { $os ->
        [linux] ваш робочий стіл
       *[other] { -os }
    } попросить.
app-keychain-waiting = { $os ->
        [linux] Ваш робочий стіл
       *[other] { -os }
    } може просити ваш пароль або дозвіл, можливо, за іншим вікном. Nimbra продовжить, щойно отримає відповідь.
app-store-unavailable = Nimbra не вдалося відкрити дані, які вона зберігає на цьому { -device }. Нічого не видалено. Дозвольте доступ до { $os ->
        [macos] Зв’язки ключів
        [windows] Диспетчера облікових даних
       *[linux] в’язки ключів
    } і знову відкрийте Nimbra.
app-keyring-unavailable = Nimbra не може зберегти чи прочитати ваш вхід: в’язка ключів не запустилася. Установіть або запустіть в’язку, що підтримує Secret Service, наприклад GNOME Keyring, KWallet чи KeePassXC, і спробуйте ще раз.

## Mailbox names, as titles.

app-view-all-inboxes = Усі вхідні
app-view-inbox = Вхідні
app-view-primary = Люди
app-view-updates = Сповіщення
app-view-promotions = Розсилки
app-view-social = Соцмережі
app-view-other = Інше
app-view-starred = Із зірочкою
app-view-snoozed = Відкладені
app-view-reminders = Нагадування
app-view-screener = Gatekeeper
app-view-scheduled = Заплановані
app-view-files = Файли
app-view-drafts = Чернетки
app-view-sent = Надіслані
app-view-done = Готові
app-view-all-mail = Уся пошта
app-view-archive = Архів
app-view-important = Важливі
app-view-spam = Спам
app-view-trash = Кошик
# Settings › Appearance › Mailbox names: what Apple Mail (junk) and Outlook (the others) call
# Spam, Sent and Trash. Use the words those apps have in your language.
app-view-junk = Небажані
app-view-junk-email = Небажана пошта
app-view-sent-items = Надіслані
app-view-deleted-items = Видалені
app-view-search = Пошук
# A label whose name is not known yet.
app-view-label = Мітка
app-view-blocked = Заблоковані

## Search fields.

app-search-placeholder = Пошук у пошті
app-finder-placeholder = Пошук листів, людей і тем
app-palette-placeholder = Введіть команду, скриньку або слова для пошуку
app-label-name = Назва мітки

## Notices.

app-list-changed = Тим часом список змінився, тож нічого не зроблено.
# { $whose } is the account’s address.
app-other-sign-in-expired = Термін дії входу для { $whose } минув. Перейдіть до нього, щоб підключитися знову.
app-another-sign-in-expired = Термін дії входу для іншого облікового запису минув. Перейдіть до нього, щоб підключитися знову.
app-portable-unguarded = Nimbra не вдалося закрити свої папки на цьому диску від інших. Інші користувачі цього комп’ютера можуть відкривати та змінювати їх.
app-microsoft-expired = Термін дії вашого входу Microsoft минув. Увійдіть знову, щоб продовжити.
app-password-refused = Сервер більше не приймає пароль цього облікового запису. Увійдіть знову, щоб продовжити.
app-token-refused = Сервер більше не приймає токен API цього облікового запису. Увійдіть знову, щоб продовжити.
app-google-expired = Термін дії вашого входу Google минув. Підключіться знову, щоб продовжити.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Видалити назавжди { $n } розмову?
        [few] Видалити назавжди { $n } розмови?
        [many] Видалити назавжди { $n } розмов?
       *[other] Видалити назавжди { $n } розмови?
    }
app-delete-forever-body = Їх буде остаточно видалено із сервера. Цю дію не можна скасувати.
app-delete-forever = Видалити назавжди
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Дозволити застосунку { $name }?
app-allow-assistant-body = Застосунок { $name } хоче використовувати інструменти асистента Nimbra. Він матиме доступ лише до облікових записів, які ви ввімкнете в «Параметри › Асистенти MCP», а перед будь-яким надсиланням Nimbra запитає вас. Пошта, яку він прочитає, передається провайдеру цього асистента.
app-allow-assistant = Дозволити
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Надіслати лист від асистента { $name }?
app-assistant-send-body = Асистент { $name } написав цей лист з адреси { $account }. Надішліть його як є або спершу відредагуйте. Ще кілька секунд після надсилання його можна скасувати.
app-assistant-send = Надіслати
app-assistant-edit = Редагувати
app-assistant-send-new = новий
app-assistant-send-from = Від
app-assistant-send-to = Кому
app-assistant-send-cc = Копія
app-assistant-send-bcc = Прихована копія
app-assistant-send-subject = Тема
app-assistant-send-files = Файли
app-assistant-delete-title = Видалити цю чернетку?
app-assistant-send-unknown = Ви ще ніколи не писали на { $people }.
app-assistant-send-in = Надсилання через { $n } с
app-assistant-sending = Надсилання листа від асистента { $name }…
app-assistant-unsent = Не надіслано. Чернетка залишилася в «Чернетках».
# Edit was pressed on an assistant's message while another one is being written in Nimbra.
app-assistant-edit-busy = Спершу завершіть або закрийте те, що відкрито в Nimbra, а потім відредагуйте цей лист.
# Edit was pressed on it, but its draft had been changed meanwhile: the composer shows that one.
app-assistant-edit-changed = Тим часом цю чернетку змінено. Тут її поточна версія, без змін, які ви внесли в розмові.
# In the command palette, while an assistant's question waits in its own window: goes to it.
app-assistant-answer = Відповісти на запитання асистента
# How many people a message goes to, over a list too long to show whole. { $n } is 4 or more.
app-assistant-send-people =
    { $n ->
        [one] { $n } одержувач
        [few] { $n } одержувачі
        [many] { $n } одержувачів
       *[other] { $n } одержувача
    }
app-assistant-filter-title = Дозволити асистенту { $name } додати фільтр?
app-assistant-filter-body = Асистент { $name } хоче додати цей фільтр до облікового запису { $account }. Відтепер він сортуватиме там нову пошту. Змінити його можна в розділі «Параметри › Фільтри».
app-assistant-filter-delete-title = Дозволити асистенту { $name } видалити фільтр?
app-assistant-filter-delete-body = Асистент { $name } хоче видалити цей фільтр з облікового запису { $account }. Уже відсортована пошта залишиться на місці.
# An assistant asks to set up a smart mailbox or change a setting, which is shown below.
# { $name } is the assistant.
app-assistant-smart-title = Дозволити асистенту { $name } додати динамічну скриньку?
app-assistant-smart-body = Асистент { $name } хоче додати цю динамічну скриньку на бічну панель. Вона лише показує листи й нічого не переміщує.
app-assistant-smart-add = Додати динамічну скриньку
app-assistant-smart-change-title = Дозволити асистенту { $name } змінити динамічну скриньку?
# { $mailbox } is the name it has now.
app-assistant-smart-change-body = Асистент { $name } хоче змінити скриньку «{ $mailbox }» так, як показано нижче.
app-assistant-smart-delete-title = Дозволити асистенту { $name } видалити динамічну скриньку?
app-assistant-smart-delete-body = Асистент { $name } хоче видалити цю динамічну скриньку. Листи, які в ній показано, залишаться на місці.
# Before what else a smart mailbox lists: "Include messages from Trash".
app-assistant-smart-also = Також
app-assistant-change = Змінити
app-assistant-setting-title = Дозволити асистенту { $name } змінити параметр?
app-assistant-setting-body = Асистент { $name } хоче змінити цей параметр. Повернути його можна в розділі «Параметри».
app-assistant-setting = Параметр
app-assistant-setting-now = Зараз
# Before the value the setting would have.
app-assistant-setting-then = Стане
app-assistant-setting-on = Увімкнено
app-assistant-setting-off = Вимкнено
app-assistant-suggest-title = Дозволити асистенту { $name } пропонувати зміни в цій чернетці?
app-assistant-suggest-body = Асистент { $name } хоче запропонувати зміни в листі «{ $subject }» в обліковому записі { $account }. Прийняти або відхилити їх можна просто в листі. Доки ви не закриєте Nimbra, він може читати те, що ви пишете в цій чернетці, і пропонувати нові зміни.
app-assistant-settings-title = { $n ->
        [1] Дозволити асистенту { $name } змінити параметр?
        [one] Дозволити асистенту { $name } змінити { $n } параметр?
        [few] Дозволити асистенту { $name } змінити { $n } параметри?
       *[other] Дозволити асистенту { $name } змінити { $n } параметрів?
    }
app-assistant-settings-body = { $n ->
        [1] Асистент { $name } хоче змінити цей параметр. Повернути його можна в розділі «Параметри».
       *[other] Асистент { $name } хоче змінити ці параметри, усі разом. Повернути їх можна в розділі «Параметри».
    }
# A setting's value now, then the one an assistant would give it: "Off → On".
app-assistant-settings-change = { $from } → { $to }
# In place of a value: there is none, such as an action with no keys.
app-assistant-settings-none = Нічого
# A keyboard shortcut an assistant would change. $action is what it does ("Archive").
app-assistant-settings-shortcut = Скорочення: { $action }
app-assistant-settings-hide-sidebar = Сховати бічну панель
app-assistant-settings-hidden-mailboxes = Приховані скриньки
app-full-access-title = Ще один дозвіл
app-full-access-body = Для остаточного видалення потрібен повний доступ до пошти Google, який Nimbra не запитує, доки він не знадобиться. Google відкриється у вашому браузері, щоб ви могли його надати; нічого не буде видалено, доки ви цього не зробите.
app-full-access-continue = Продовжити в браузері
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Очистити «Спам»?
       *[trash] Очистити кошик?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Усе в «Спамі» буде остаточно видалено із сервера. Цю дію не можна скасувати.
           *[other] Усе в «Спамі» буде остаточно видалено із сервера в усіх облікових записах ({ $n }). Цю дію не можна скасувати.
        }
       *[trash] { $n ->
            [one] Усе в кошику буде остаточно видалено із сервера. Цю дію не можна скасувати.
           *[other] Усе в кошику буде остаточно видалено із сервера в усіх облікових записах ({ $n }). Цю дію не можна скасувати.
        }
    }
app-empty-bin = { $bin ->
        [spam] Очистити «Спам»
       *[trash] Очистити кошик
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Видалити «{ $name }»?
app-delete-folder-body = Це папка на сервері цього облікового запису: її буде видалено разом із поштою в ній.
app-delete-label-body = Мітку буде вилучено з Gmail. Листи з нею залишаться там, де є.
# A label of a JMAP account (Fastmail): its server, not Gmail. “Done” is app-view-done.
app-delete-jmap-label-body = Мітку буде вилучено з вашого поштового сервера. Листи, які є лише в ній, перемістяться в «Готові», решта залишиться там, де є.
app-delete-proton-label-body = Мітку буде вилучено з Proton Mail. Листи з нею залишаться там, де є.
app-delete-proton-folder-body = Папку буде вилучено з Proton Mail. Листи в ній залишаться в «Усій пошті».
# A tag of an IMAP account (a keyword on its messages).
app-delete-tag-body = Тег буде знято з листів на вашому поштовому сервері. Листи залишаться там, де є.
app-delete-folder = Видалити папку
app-delete-label = Видалити мітку
app-delete-tag = Видалити тег
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [1] Її буде вилучено з цього облікового запису:
       *[other] Вона є в кількох облікових записах ({ $n }). Виберіть, з яких її вилучити:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Увійти знову
app-status-sign-in = Увійти
app-status-microsoft-ended = Microsoft завершив вхід для цього облікового запису. Nimbra відкриє Microsoft у браузері, щоб увійти знову.
app-status-waiting-microsoft = Очікування Microsoft
app-status-waiting-google = Очікування Google
app-status-finish-in-browser = Завершіть вхід у браузері, а потім поверніться сюди.
app-status-google-app-password = Google більше не приймає пароль застосунку цього облікового запису. Увійдіть знову з новим.
app-status-jmap-password = Сервер більше не приймає пароль цього облікового запису. Увійдіть знову або використайте пароль застосунку чи ключ API, якщо сервер їх створює.
app-status-jmap-token = Сервер більше не приймає токен API цього облікового запису. Увійдіть знову з новим.
app-status-own-servers = Поштовий сервер більше не приймає пароль цього облікового запису. Увійдіть знову або використайте пароль застосунку, якщо в обліковому записі ввімкнено двоетапний вхід.
app-status-connect = Підключіть свою скриньку
app-status-first-gmail = Додайте Gmail із паролем застосунку з облікового запису Google або будь-яку іншу адресу. Ваша пошта залишається на цьому { -device }, зашифрована.
app-status-add-gmail = Додати Gmail
app-status-google = Nimbra відкриє Google у браузері для входу. Вона зможе читати й архівувати вашу пошту та надсилати те, що ви пишете. Перед остаточним видаленням листів Nimbra спершу попросить дозволу в Google.
app-status-connect-gmail = Підключити Gmail
app-status-failed = Щось пішло не так
app-status-try-again = Спробувати ще раз
app-status-waiting-secrets = { $os ->
        [macos] Очікування Зв’язки ключів
        [windows] Очікування Диспетчера облікових даних
       *[linux] Очікування в’язки ключів
    }
app-status-fetching = Завантаження вхідних
app-status-few-seconds = Це займе кілька секунд.
app-welcome-private = Nimbra входить через вашого провайдера. Ваша пошта залишається на цьому { -device }, зашифрована.
app-status-other-address = Використати іншу адресу
app-google-before = Уже входили через Google?
app-use-google-sign-in = Увійти через Google
app-google-stuck = Застрягли на сторінці Google?
app-use-app-password = Використати пароль застосунку

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Сповіщення працюють.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] Ще { $n } новий лист
        [few] Ще { $n } нові листи
        [many] Ще { $n } нових листів
       *[other] Ще { $n } нового листа
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Відповіді ще немає
app-mailbox-back-from-snooze = Повернулося з відкладених
# An account whose server has stopped answering, or several ("Work, Home +1"); { $time }
# is when it last answered: "9:41 PM", with the date when not today.
app-mailbox-last-updated = { $account }: останнє оновлення { $time }
# The same, when it has not answered since Nimbra started.
app-mailbox-not-checked = { $account }: не вдалося перевірити нову пошту
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Чернетку не видалено: { $error }
app-mailbox-account-offline = Цей обліковий запис офлайн. Зміну буде внесено, коли він повернеться.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Додайте обліковий запис, з якого надсилати пошту, або скопіюйте звіт.
app-diagnostics-composing = Завершіть або закрийте лист, який пишете, а потім спробуйте ще раз.
app-diagnostics-not-opened = Не вдалося відкрити лист. Скопіюйте звіт.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Що сталося і що ви робили?{"\u000A"}{"\u000A"}{"\u000A"}Звіт діагностики вкладено. У ньому немає листів, адрес чи паролів.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Пропонує адреси, знаходить людей у пошуку й показує їхні фото з контактів на цьому Mac. Нічого нікуди не надсилається.
app-contacts-restricted = Контакти Apple недоступні на цьому Mac.
app-contacts-denied = Nimbra не має дозволу читати ваші контакти. Його можна надати в Системних параметрах.
app-contacts-not-asked = Nimbra потрібен ваш дозвіл, щоб читати контакти.
app-contacts-waiting = Очікування, поки macOS запитає у вас доступ.
app-contacts-not-read = Не вдалося прочитати ваші контакти.
app-contacts-reading = Читання ваших контактів.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] На цьому Mac немає контактів з адресою електронної пошти.
        [one] { $count } контакт з адресою електронної пошти.
        [few] { $count } контакти з адресою електронної пошти.
        [many] { $count } контактів з адресою електронної пошти.
       *[other] { $count } контакту з адресою електронної пошти.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Збережено пошту з: { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Підрахунок пошти: поки { $count } розмова
        [few] Підрахунок пошти: поки { $count } розмови
        [many] Підрахунок пошти: поки { $count } розмов
       *[other] Підрахунок пошти: поки { $count } розмови
    }
# With conversations off, after the conversations: their messages one by one, listed
# before they download. { $n } is the count, for the plural; { $count } is the same
# count as shown ("12,350").
app-kept-listing-messages = { $n ->
        [one] Складання списку листів: поки { $count } лист
        [few] Складання списку листів: поки { $count } листи
        [many] Складання списку листів: поки { $count } листів
       *[other] Складання списку листів: поки { $count } листа
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Завантаження пошти: залишилася { $count } розмова
        [few] Завантаження пошти: залишилося { $count } розмови
        [many] Завантаження пошти: залишилося { $count } розмов
       *[other] Завантаження пошти: залишилося { $count } розмови
    }
app-kept-paused-offline = Немає підключення до мережі
app-kept-paused-signed-out = Виконано вихід. Увійдіть знову, щоб продовжити
app-kept-paused-slow-down = Сервер попросив сповільнитися
app-kept-paused-no-answer = Сервер не відповідає
app-kept-paused-daily-limit = Досягнуто денного ліміту завантаження
app-kept-paused-retry = { $why }. Повтор о { $time }
app-kept-paused-retry-day = { $why }. Повтор { $when }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Завантаження

## The loading screen, while the first load waits for the server.

app-loading-slow = Поштовий сервер довго відповідає: велика скринька вперше може завантажуватися кілька хвилин. Nimbra сама продовжує спроби; від вас нічого не потрібно.
app-loading-rate-limited = Поштова служба попросила Nimbra на мить пригальмувати. Вона сама продовжує спроби; від вас нічого не потрібно.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit), under app-cooldown-title. { $account } is its
# address.
app-cooldown-card = Досягнуто ліміту поштової служби: { $account }
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Повтор через { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Повторна спроба…
# The card's title, and the notification when that starts.
app-cooldown-title = Синхронізацію призупинено
app-cooldown-body = { $account } досяг ліміту своєї поштової служби. Nimbra сама повторить спробу через { $time }.

## For screen readers: the main window's panes.

# The list of conversations beside the sidebar.
app-list-a11y = Розмови
app-file-window-failed = Не вдалося відкрити вікно вибору файлів: { $error }
