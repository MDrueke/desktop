# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Показати або сховати бічну панель
sidebar-back = Назад
sidebar-forward = Вперед
sidebar-check-mail = Перевірити пошту

## Offline

sidebar-offline = Офлайн
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting = Офлайн · дій у черзі: { $n }
sidebar-offline-detail = Зміни збережено, їх буде надіслано, коли з’єднання відновиться
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } відповідає повільно
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting = Дій у черзі: { $n }
sidebar-waiting-detail = Зміни збережено, їх буде надіслано, щойно сервер відповість

## Search field

sidebar-search = Пошук у пошті
sidebar-clear-search = Очистити пошук
sidebar-tree-a11y = Скриньки

## Section titles, drawn in capitals

sidebar-section-split = КАТЕГОРІЇ ВХІДНИХ
sidebar-section-accounts = ОБЛІКОВІ ЗАПИСИ
sidebar-section-mailbox = СКРИНЬКА
sidebar-section-labels = МІТКИ
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = ПАПКИ
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = ТЕГИ
sidebar-section-shared = СПІЛЬНІ

## Rows

sidebar-all-inboxes = Усі вхідні
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = Приховано: { $n }
sidebar-hide-again = Сховати знову
sidebar-new-label = Нова мітка
sidebar-new-folder = Нова папка
sidebar-new-tag = Новий тег
sidebar-account-folders-a11y = { $account }, папки
sidebar-account-labels-a11y = { $account }, мітки
sidebar-new-folder-in = Нова папка в { $account }
sidebar-new-label-in = Нова мітка в { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Показати вкладені мітки
sidebar-show-folders-inside = Показати вкладені папки
sidebar-hide-labels-inside = Сховати вкладені мітки
sidebar-hide-folders-inside = Сховати вкладені папки

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Команда
sidebar-demo-calendar = Календар
sidebar-demo-newsletters = Розсилки
sidebar-demo-other = Інше
sidebar-demo-product = Продукт
sidebar-demo-design = Дизайн
sidebar-demo-finance = Фінанси
sidebar-demo-travel = Подорожі
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Робота · 3 облікові записи

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Перезапустити
sidebar-update-install = Оновити
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } готова
sidebar-update-available = Доступна Nimbra { $version }
sidebar-update-restart-detail = Перезапустіть Nimbra для оновлення
sidebar-update-install-detail = Установити оновлення
# $version is the version just installed.
sidebar-just-updated = Nimbra оновлено до { $version }
sidebar-read-changelog = Читати журнал змін
sidebar-open-release-notes = Відкрити нотатки до випуску
sidebar-dismiss = Закрити

## The Settings row at the bottom

sidebar-settings = Параметри
sidebar-add-account = Додати обліковий запис
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } обліковий запис
        [few] { $n } облікові записи
        [many] { $n } облікових записів
       *[other] { $n } облікового запису
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Завантаження пошти
sidebar-counting = Підрахунок пошти
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent }%
sidebar-downloading-tip = Пошта зберігається на цьому комп’ютері, щоб її можна було відкривати й шукати без сервера
sidebar-downloaded = Пошту завантажено
