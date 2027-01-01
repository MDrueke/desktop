# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Показать или скрыть боковую панель
sidebar-back = Назад
sidebar-forward = Вперёд
sidebar-check-mail = Проверить почту

## Offline

sidebar-offline = Не в сети
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting = Не в сети · ожидают действия: { $n }
sidebar-offline-detail = Изменения сохраняются и отправятся, когда связь вернётся
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } отвечает медленно
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting = Ожидают действия: { $n }
sidebar-waiting-detail = Изменения сохраняются и отправятся, как только сервер ответит

## Search field

sidebar-search = Поиск в почте
sidebar-clear-search = Очистить поиск
sidebar-tree-a11y = Почта

## Section titles, drawn in capitals

sidebar-section-split = КАТЕГОРИИ ВХОДЯЩИХ
sidebar-section-accounts = АККАУНТЫ
sidebar-section-mailbox = ПОЧТА
sidebar-section-labels = ЯРЛЫКИ
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = ПАПКИ
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = ТЕГИ
sidebar-section-shared = ОБЩИЕ

## Rows

sidebar-all-inboxes = Все входящие
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = Скрыто: { $n }
sidebar-hide-again = Снова скрыть
sidebar-new-label = Новый ярлык
sidebar-new-folder = Новая папка
sidebar-new-tag = Новый тег
sidebar-account-folders-a11y = { $account }, папки
sidebar-account-labels-a11y = { $account }, ярлыки
sidebar-new-folder-in = Новая папка в { $account }
sidebar-new-label-in = Новый ярлык в { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Показать вложенные ярлыки
sidebar-show-folders-inside = Показать вложенные папки
sidebar-hide-labels-inside = Скрыть вложенные ярлыки
sidebar-hide-folders-inside = Скрыть вложенные папки

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Команда
sidebar-demo-calendar = Календарь
sidebar-demo-newsletters = Рассылки
sidebar-demo-other = Другое
sidebar-demo-product = Продукт
sidebar-demo-design = Дизайн
sidebar-demo-finance = Финансы
sidebar-demo-travel = Путешествия
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Работа · 3 аккаунта

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Перезапустить
sidebar-update-install = Обновить
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } готова
sidebar-update-available = Доступна Nimbra { $version }
sidebar-update-restart-detail = Перезапустите Nimbra для обновления
sidebar-update-install-detail = Установите обновление
# $version is the version just installed.
sidebar-just-updated = Nimbra обновлена до { $version }
sidebar-read-changelog = Читать список изменений
sidebar-open-release-notes = Открыть примечания к выпуску
sidebar-dismiss = Скрыть

## The Settings row at the bottom

sidebar-settings = Настройки
sidebar-add-account = Добавить аккаунт
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } аккаунт
        [few] { $n } аккаунта
        [many] { $n } аккаунтов
       *[other] { $n } аккаунта
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Загрузка почты
sidebar-counting = Подсчёт почты
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent } %
sidebar-downloading-tip = Почта сохраняется на этом компьютере, чтобы её можно было открывать и искать без сервера
sidebar-downloaded = Почта загружена
