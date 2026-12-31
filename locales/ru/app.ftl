# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Открыть
app-cancel = Отменить
app-settings-window = Настройки

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra не удалось прочитать данные входа из { -secrets }. Ничего не удалено, и вы по-прежнему в системе. Повторите попытку и разрешите доступ, если { $os ->
        [linux] ваш рабочий стол
       *[other] { -os }
    } попросит.
app-keychain-waiting = { $os ->
        [linux] Ваш рабочий стол
       *[other] { -os }
    } может запрашивать пароль или разрешение, возможно, за другим окном. Nimbra продолжит, как только получит ответ.
app-store-unavailable = Nimbra не удалось открыть данные, которые она хранит на этом { -device }. Ничего не удалено. Разрешите доступ { $os ->
        [macos] к связке ключей
        [windows] к диспетчеру учетных данных
       *[linux] к связке ключей
    } и откройте Nimbra снова.
app-keyring-unavailable = Nimbra не может сохранить или прочитать ваш вход: связка ключей не запустилась. Установите или запустите связку, поддерживающую Secret Service, например GNOME Keyring, KWallet или KeePassXC, и попробуйте ещё раз.

## Mailbox names, as titles.

app-view-all-inboxes = Все входящие
app-view-inbox = Входящие
app-view-primary = Люди
app-view-updates = Уведомления
app-view-promotions = Рассылки
app-view-social = Соцсети
app-view-other = Другое
app-view-starred = Помеченные
app-view-snoozed = Отложенные
app-view-reminders = Напоминания
app-view-screener = Gatekeeper
app-view-scheduled = Запланированные
app-view-files = Файлы
app-view-drafts = Черновики
app-view-sent = Отправленные
app-view-done = Готово
app-view-all-mail = Вся почта
app-view-archive = Архив
app-view-important = Важные
app-view-spam = Спам
app-view-trash = Корзина
# Settings › Appearance › Mailbox names: what Apple Mail (junk) and Outlook (the others) call
# Spam, Sent and Trash. Use the words those apps have in your language.
app-view-junk = Нежелательные
app-view-junk-email = Нежелательная почта
app-view-sent-items = Отправленные
app-view-deleted-items = Удаленные
app-view-search = Поиск
# A label whose name is not known yet.
app-view-label = Ярлык
app-view-blocked = Заблокированные

## Search fields.

app-search-placeholder = Поиск в почте
app-finder-placeholder = Поиск писем, людей и тем
app-palette-placeholder = Введите команду, папку или слова для поиска
app-label-name = Название ярлыка

## Notices.

app-list-changed = Список тем временем изменился, поэтому ничего не сделано.
# { $whose } is the account’s address.
app-other-sign-in-expired = Срок входа для { $whose } истёк. Переключитесь на этот аккаунт, чтобы подключиться снова.
app-another-sign-in-expired = Срок входа в другой аккаунт истёк. Переключитесь на него, чтобы подключиться снова.
app-portable-unguarded = Nimbra не удалось закрыть свои папки на этом диске от других. Другие пользователи этого компьютера могут открывать и изменять их.
app-microsoft-expired = Срок входа в Microsoft истёк. Войдите снова, чтобы продолжить.
app-password-refused = Сервер перестал принимать пароль этого аккаунта. Войдите снова, чтобы продолжить.
app-token-refused = Сервер перестал принимать API-токен этого аккаунта. Войдите снова, чтобы продолжить.
app-google-expired = Срок входа в Google истёк. Подключитесь снова, чтобы продолжить.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [1] Удалить навсегда?
        [one] Удалить { $n } цепочку навсегда?
        [few] Удалить { $n } цепочки навсегда?
        [many] Удалить { $n } цепочек навсегда?
       *[other] Удалить { $n } цепочки навсегда?
    }
app-delete-forever-body = Они будут удалены с сервера навсегда. Это действие нельзя отменить.
app-delete-forever = Удалить навсегда
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Разрешить приложению { $name }?
app-allow-assistant-body = Приложение { $name } хочет использовать инструменты ассистента Nimbra. Оно получит доступ только к аккаунтам, которые вы включите в разделе «Настройки › Ассистенты MCP», а перед любой отправкой Nimbra спросит вас. Почта, которую оно прочитает, передаётся провайдеру этого ассистента.
app-allow-assistant = Разрешить
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Отправить письмо от ассистента { $name }?
app-assistant-send-body = Ассистент { $name } написал это письмо с адреса { $account }. Отправьте его как есть или сначала отредактируйте. Ещё несколько секунд после отправки её можно отменить.
app-assistant-send = Отправить
app-assistant-edit = Изменить
app-assistant-send-new = новый
app-assistant-send-from = От
app-assistant-send-to = Кому
app-assistant-send-cc = Копия
app-assistant-send-bcc = Скрытая
app-assistant-send-subject = Тема
app-assistant-send-files = Файлы
app-assistant-delete-title = Удалить этот черновик?
app-assistant-send-unknown = Вы ещё никогда не писали на { $people }.
app-assistant-send-in = Отправка через { $n } с
app-assistant-sending = Отправка письма от ассистента { $name }…
app-assistant-unsent = Не отправлено. Черновик остался в «Черновиках».
# Edit was pressed on an assistant's message while another one is being written in Nimbra.
app-assistant-edit-busy = Сначала закончите или закройте то, что открыто в Nimbra, а затем измените это письмо.
# Edit was pressed on it, but its draft had been changed meanwhile: the composer shows that one.
app-assistant-edit-changed = Тем временем этот черновик изменился. Здесь его текущая версия, без правок, которые вы внесли в разговоре.
# In the command palette, while an assistant's question waits in its own window: goes to it.
app-assistant-answer = Ответить на вопрос ассистента
# How many people a message goes to, over a list too long to show whole. { $n } is 4 or more.
app-assistant-send-people =
    { $n ->
        [one] { $n } получатель
        [few] { $n } получателя
        [many] { $n } получателей
       *[other] { $n } получателя
    }
app-assistant-filter-title = Разрешить ассистенту { $name } добавить фильтр?
app-assistant-filter-body = Ассистент { $name } хочет добавить этот фильтр в аккаунт { $account }. С этого момента он будет сортировать там новую почту. Изменить его можно в разделе «Настройки › Фильтры».
app-assistant-filter-delete-title = Разрешить ассистенту { $name } удалить фильтр?
app-assistant-filter-delete-body = Ассистент { $name } хочет удалить этот фильтр из аккаунта { $account }. Уже отсортированная почта останется на месте.
# An assistant asks to set up a smart mailbox or change a setting, which is shown below.
# { $name } is the assistant.
app-assistant-smart-title = Разрешить ассистенту { $name } добавить смарт-ящик?
app-assistant-smart-body = Ассистент { $name } хочет добавить этот смарт-ящик на боковую панель. Смарт-ящик только показывает письма и ничего не перемещает.
app-assistant-smart-add = Добавить смарт-ящик
app-assistant-smart-change-title = Разрешить ассистенту { $name } изменить смарт-ящик?
# { $mailbox } is the name it has now.
app-assistant-smart-change-body = Ассистент { $name } хочет изменить смарт-ящик «{ $mailbox }» следующим образом.
app-assistant-smart-delete-title = Разрешить ассистенту { $name } удалить смарт-ящик?
app-assistant-smart-delete-body = Ассистент { $name } хочет удалить этот смарт-ящик. Письма, которые в нём показаны, останутся на месте.
# Before what else a smart mailbox lists: "Include messages from Trash".
app-assistant-smart-also = Также
app-assistant-change = Изменить
app-assistant-setting-title = Разрешить ассистенту { $name } изменить настройку?
app-assistant-setting-body = Ассистент { $name } хочет изменить эту настройку. Вернуть её можно в разделе «Настройки».
app-assistant-setting = Настройка
app-assistant-setting-now = Сейчас
# Before the value the setting would have.
app-assistant-setting-then = Станет
app-assistant-setting-on = Включено
app-assistant-setting-off = Выключено
app-assistant-suggest-title = Разрешить ассистенту { $name } предлагать изменения в этом черновике?
app-assistant-suggest-body = Ассистент { $name } хочет предложить изменения в письме «{ $subject }» в аккаунте { $account }. Принять или отклонить их можно прямо в письме. Пока вы не закроете Nimbra, он может читать то, что вы пишете в этом черновике, и предлагать новые изменения.
app-assistant-settings-title = { $n ->
        [1] Разрешить ассистенту { $name } изменить настройку?
        [one] Разрешить ассистенту { $name } изменить { $n } настройку?
        [few] Разрешить ассистенту { $name } изменить { $n } настройки?
       *[other] Разрешить ассистенту { $name } изменить { $n } настроек?
    }
app-assistant-settings-body = { $n ->
        [1] Ассистент { $name } хочет изменить эту настройку. Вернуть её можно в разделе «Настройки».
       *[other] Ассистент { $name } хочет изменить эти настройки, все сразу. Вернуть их можно в разделе «Настройки».
    }
# A setting's value now, then the one an assistant would give it: "Off → On".
app-assistant-settings-change = { $from } → { $to }
# In place of a value: there is none, such as an action with no keys.
app-assistant-settings-none = Ничего
# A keyboard shortcut an assistant would change. $action is what it does ("Archive").
app-assistant-settings-shortcut = Сочетание клавиш: { $action }
app-assistant-settings-hide-sidebar = Скрыть боковую панель
app-assistant-settings-hidden-mailboxes = Скрытые ящики
app-full-access-title = Ещё одно разрешение
app-full-access-body = Для удаления навсегда нужен полный доступ к почте Google, который Nimbra не запрашивает, пока он не понадобится. Google откроется в браузере, чтобы вы его разрешили; ничего не удаляется, пока вы этого не сделаете.
app-full-access-continue = Продолжить в браузере
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Очистить «Спам»?
       *[trash] Очистить корзину?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [1] Всё в папке «Спам» будет удалено с сервера навсегда. Это действие нельзя отменить.
            [one] Всё в папке «Спам» будет удалено с сервера навсегда, во всех аккаунтах ({ $n }). Это действие нельзя отменить.
            [few] Всё в папке «Спам» будет удалено с сервера навсегда, во всех { $n } аккаунтах. Это действие нельзя отменить.
            [many] Всё в папке «Спам» будет удалено с сервера навсегда, во всех { $n } аккаунтах. Это действие нельзя отменить.
           *[other] Всё в папке «Спам» будет удалено с сервера навсегда, во всех аккаунтах ({ $n }). Это действие нельзя отменить.
        }
       *[trash] { $n ->
            [1] Всё в корзине будет удалено с сервера навсегда. Это действие нельзя отменить.
            [one] Всё в корзине будет удалено с сервера навсегда, во всех аккаунтах ({ $n }). Это действие нельзя отменить.
            [few] Всё в корзине будет удалено с сервера навсегда, во всех { $n } аккаунтах. Это действие нельзя отменить.
            [many] Всё в корзине будет удалено с сервера навсегда, во всех { $n } аккаунтах. Это действие нельзя отменить.
           *[other] Всё в корзине будет удалено с сервера навсегда, во всех аккаунтах ({ $n }). Это действие нельзя отменить.
        }
    }
app-empty-bin = { $bin ->
        [spam] Очистить «Спам»
       *[trash] Очистить корзину
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Удалить «{ $name }»?
app-delete-folder-body = Это папка на сервере этого аккаунта: она будет удалена вместе с почтой в ней.
app-delete-label-body = Ярлык будет удалён из Gmail. Письма с ним останутся на своих местах.
# A label of a JMAP account (Fastmail): its server, not Gmail. “Done” is app-view-done.
app-delete-jmap-label-body = Ярлык будет удалён с вашего почтового сервера. Письма, которые есть только в нём, переместятся в «Готово», остальные останутся на своих местах.
app-delete-proton-label-body = Ярлык будет удалён из Proton Mail. Письма с ним останутся на своих местах.
app-delete-proton-folder-body = Папка будет удалена из Proton Mail. Письма в ней останутся во «Всей почте».
# A tag of an IMAP account (a keyword on its messages).
app-delete-tag-body = Тег будет снят с писем на вашем почтовом сервере. Письма останутся на своих местах.
app-delete-folder = Удалить папку
app-delete-label = Удалить ярлык
app-delete-tag = Удалить тег
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [1] Он будет удалён из этого аккаунта:
        [one] Он есть в { $n } аккаунте. Выберите, из каких удалить:
        [few] Он есть в { $n } аккаунтах. Выберите, из каких удалить:
        [many] Он есть в { $n } аккаунтах. Выберите, из каких удалить:
       *[other] Он есть в { $n } аккаунта. Выберите, из каких удалить:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Войти снова
app-status-sign-in = Войти
app-status-microsoft-ended = Microsoft завершил сеанс входа в этот аккаунт. Nimbra откроет Microsoft в браузере, чтобы войти снова.
app-status-waiting-microsoft = Ожидание Microsoft
app-status-waiting-google = Ожидание Google
app-status-finish-in-browser = Завершите вход в браузере, затем вернитесь сюда.
app-status-google-app-password = Google перестал принимать пароль приложения этого аккаунта. Войдите снова с новым паролем.
app-status-jmap-password = Сервер перестал принимать пароль этого аккаунта. Войдите снова или используйте пароль приложения или API-ключ, если сервер их выдаёт.
app-status-jmap-token = Сервер перестал принимать API-токен этого аккаунта. Войдите снова с новым токеном.
app-status-own-servers = Почтовый сервер перестал принимать пароль этого аккаунта. Войдите снова или используйте пароль приложения, если в аккаунте включён двухэтапный вход.
app-status-connect = Подключите почту
app-status-first-gmail = Добавьте Gmail с паролем приложения из аккаунта Google или любой другой адрес. Ваша почта хранится на этом { -device } в зашифрованном виде.
app-status-add-gmail = Добавить Gmail
app-status-google = Nimbra откроет Google в браузере для входа. Она сможет читать и архивировать вашу почту и отправлять то, что вы пишете. Перед удалением писем навсегда Google сначала спросит ваше разрешение.
app-status-connect-gmail = Подключить Gmail
app-status-failed = Что-то пошло не так
app-status-try-again = Повторить
app-status-waiting-secrets = { $os ->
        [macos] Ожидание связки ключей
        [windows] Ожидание диспетчера учетных данных
       *[linux] Ожидание связки ключей
    }
app-status-fetching = Загрузка входящих
app-status-few-seconds = Это займёт несколько секунд.
app-welcome-private = Nimbra входит через вашего провайдера. Ваша почта хранится на этом { -device } в зашифрованном виде.
app-status-other-address = Другой адрес
app-google-before = Раньше входили через Google?
app-use-google-sign-in = Войти через Google
app-google-stuck = Застряли на странице Google?
app-use-app-password = Войти с паролем приложения

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Уведомления работают.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] Ещё { $n } новое письмо
        [few] Ещё { $n } новых письма
        [many] Ещё { $n } новых писем
       *[other] Ещё { $n } нового письма
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Ответа пока нет
app-mailbox-back-from-snooze = Вернулось из отложенных
# An account whose server has stopped answering, or several ("Work, Home +1"); { $time }
# is when it last answered: "9:41 PM", with the date when not today.
app-mailbox-last-updated = { $account }: последнее обновление { $time }
# The same, when it has not answered since Nimbra started.
app-mailbox-not-checked = { $account }: не удалось проверить новую почту
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Черновик не удалён: { $error }
app-mailbox-account-offline = Этот аккаунт не в сети. Изменение будет внесено, когда он вернётся.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Добавьте аккаунт, с которого можно отправить письмо, или скопируйте отчёт.
app-diagnostics-composing = Допишите или закройте письмо, которое сейчас пишете, и повторите попытку.
app-diagnostics-not-opened = Не удалось открыть письмо. Скопируйте отчёт.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Что случилось и что вы в это время делали?{"\u000A"}{"\u000A"}{"\u000A"}Диагностический отчёт приложен. В нём нет писем, адресов и паролей.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Подсказывает адреса, находит людей в поиске и показывает их фото из контактов на этом Mac. Ничего никуда не отправляется.
app-contacts-restricted = Контакты Apple недоступны на этом Mac.
app-contacts-denied = Nimbra не разрешено читать ваши контакты. Это можно разрешить в Системных настройках.
app-contacts-not-asked = Nimbra нужно ваше разрешение, чтобы читать контакты.
app-contacts-waiting = Ожидание запроса доступа от macOS.
app-contacts-not-read = Не удалось прочитать ваши контакты.
app-contacts-reading = Чтение контактов.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] На этом Mac нет контактов с адресом электронной почты.
        [one] { $count } контакт с адресом электронной почты.
        [few] { $count } контакта с адресом электронной почты.
        [many] { $count } контактов с адресом электронной почты.
       *[other] { $count } контакта с адресом электронной почты.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Самое старое письмо: { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Подсчёт почты: пока { $count } цепочка
        [few] Подсчёт почты: пока { $count } цепочки
        [many] Подсчёт почты: пока { $count } цепочек
       *[other] Подсчёт почты: пока { $count } цепочки
    }
# With conversations off, after the conversations: their messages one by one, listed
# before they download. { $n } is the count, for the plural; { $count } is the same
# count as shown ("12,350").
app-kept-listing-messages = { $n ->
        [one] Составление списка писем: пока { $count } письмо
        [few] Составление списка писем: пока { $count } письма
        [many] Составление списка писем: пока { $count } писем
       *[other] Составление списка писем: пока { $count } письма
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Загрузка почты: осталась { $count } цепочка
        [few] Загрузка почты: осталось { $count } цепочки
        [many] Загрузка почты: осталось { $count } цепочек
       *[other] Загрузка почты: осталось { $count } цепочки
    }
app-kept-paused-offline = Нет подключения к сети
app-kept-paused-signed-out = Выполнен выход. Войдите снова, чтобы продолжить
app-kept-paused-slow-down = Сервер попросил снизить скорость
app-kept-paused-no-answer = Сервер не отвечает
app-kept-paused-daily-limit = Достигнут дневной лимит загрузки
app-kept-paused-retry = { $why }. Повтор в { $time }
app-kept-paused-retry-day = { $why }. Повтор { $when }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Загрузки

## The loading screen, while the first load waits for the server.

app-loading-slow = Почтовый сервер долго отвечает: большой ящик в первый раз может загружаться несколько минут. Nimbra продолжает попытки сама, от вас ничего не требуется.
app-loading-rate-limited = Почтовый сервис попросил Nimbra ненадолго притормозить. Попытки продолжаются сами, от вас ничего не требуется.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit), under app-cooldown-title. { $account } is its
# address.
app-cooldown-card = Достигнут лимит почтового сервиса: { $account }
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Повтор через { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Повторная попытка…
# The card's title, and the notification when that starts.
app-cooldown-title = Синхронизация приостановлена
app-cooldown-body = { $account } достиг лимита своего почтового сервиса. Nimbra сама повторит попытку через { $time }.

## For screen readers: the main window's panes.

# The list of conversations beside the sidebar.
app-list-a11y = Цепочки
app-file-window-failed = Не удалось открыть окно выбора файлов: { $error }
