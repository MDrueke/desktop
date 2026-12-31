# A row's right-click menu in the message list.

actions-menu-mark-read = Отметить как прочитанное
actions-menu-mark-unread = Отметить как непрочитанное
actions-menu-star = Пометить
actions-menu-unstar = Снять пометку
actions-menu-mark-done = Отметить готовым
actions-menu-move-to-inbox = Переместить во входящие
actions-menu-move-to-trash = Переместить в корзину
actions-menu-delete-forever = Удалить навсегда
actions-menu-report-spam = Сообщить о спаме
actions-menu-open-in-gmail = Открыть в Gmail
actions-menu-find-from = Письма от { $address }
actions-menu-find-with = Вся переписка с { $address }
actions-menu-find-subject = Письма с этой темой

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Первая загрузка { $service }…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Первая загрузка почты…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } цепочка
        [few] { $n } цепочки
        [many] { $n } цепочек
       *[other] { $n } цепочки
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Перезапустить
actions-menu-update = Обновить
actions-menu-updating = Обновление до Nimbra { $version }…
actions-menu-checking = Проверка Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Скрыть
actions-notice-in-palette-a11y = «{ $action }» есть и в палитре команд, { $key }.
actions-menu-undo = Отменить
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Отправлено

# The composer's From menu.
actions-menu-edit-addresses = Изменить адреса…

# The label picker.
actions-menu-search = Поиск
actions-menu-no-matches = Ничего не найдено
actions-menu-labels-need-account = Для ярлыков нужен подключённый аккаунт.
actions-menu-one-account = Выберите цепочки из одного аккаунта.
actions-menu-no-labels = У вас пока нет ярлыков.
actions-menu-no-tags = У вас пока нет тегов.
actions-menu-create-new = Создать…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Входящие
actions-menu-spam = Спам
actions-menu-nowhere = Пока некуда переместить.

actions-menu-copy = Скопировать
actions-menu-open-link = Открыть ссылку
actions-menu-copy-link = Скопировать ссылку
actions-menu-save-image = Сохранить изображение как…
actions-menu-copy-image = Скопировать изображение
actions-menu-open-image = Открыть изображение
actions-menu-copy-nimbra-link = Скопировать ссылку Nimbra
actions-link-copied = Ссылка скопирована
actions-address-copied = Адрес скопирован

# The composer's signature menu.
actions-menu-no-signature = Без подписи
actions-menu-edit-signatures = Изменить подписи…
actions-menu-reset-signature = Вернуть сохранённую подпись
# A signature saved without a name.
actions-menu-untitled-signature = Без названия

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Изменить…
actions-menu-new-folder-inside = Новая вложенная папка…
actions-menu-delete-folder = Удалить папку…
actions-menu-new-label-inside = Новый вложенный ярлык…
actions-menu-delete-label = Удалить ярлык…
actions-menu-delete-tag = Удалить тег…
actions-menu-move-up = Переместить вверх
actions-menu-move-down = Переместить вниз
actions-menu-mute-notifications = Отключить уведомления
actions-menu-unmute-notifications = Включить уведомления

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Показать в боковой панели
actions-menu-show-mailbox = Показать { $name }
actions-menu-show-all-hidden = Показать все
actions-menu-sidebar-settings = Настройки боковой панели…
actions-menu-hide-from-sidebar = Скрыть из боковой панели
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Сбросить порядок категорий входящих
        [labels] Сбросить порядок ярлыков
        [folders] Сбросить порядок папок
       *[other] Сбросить порядок папок
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Очистить «Спам»…
       *[trash] Очистить корзину…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Режим чтения
actions-menu-original = Исходный вид
actions-menu-forward-attachment = Переслать как вложение
actions-menu-print-conversation = Напечатать цепочку
actions-menu-print = Напечатать
actions-menu-save-all-attachments = Сохранить все вложения
actions-menu-avatar-color = Цвет аватара
actions-menu-always-show-in = Всегда показывать в…
actions-menu-category-automatic = Автоматически
actions-menu-category-put = { $name }: всегда показывать в «{ $category }»
actions-menu-category-put-automatic = { $name }: снова сортируется автоматически
actions-menu-filter-like-this = Фильтровать похожие письма
actions-menu-block-name = Заблокировать { $name }
actions-menu-unblock-name = Разблокировать { $name }
actions-menu-delete-message = Удалить это письмо
actions-menu-restore-message = Восстановить это письмо
actions-menu-mark-unread-from-here = Отметить непрочитанным отсюда
actions-menu-translate = Перевести
actions-menu-remind-if-no-reply = Напомнить, если нет ответа

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Очистка папки «{ $name }»…
actions-empty-already = Папка «{ $name }» уже пуста.
actions-emptied =
    { $n ->
        [one] Из папки «{ $name }» навсегда удалено { $n } письмо.
        [few] Из папки «{ $name }» навсегда удалено { $n } письма.
        [many] Из папки «{ $name }» навсегда удалено { $n } писем.
       *[other] Из папки «{ $name }» навсегда удалено { $n } письма.
    }
# Shown with the error that stopped it.
actions-empty-failed = Папка «{ $name }» не очищена
# { $email } is another account's address.
actions-empty-other-account = Чтобы очистить папку «{ $name }» в { $email }, откройте этот аккаунт и один раз очистите её там.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Спам
actions-bin-trash = Корзина

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] Навсегда удалена { $n } цепочка.
        [few] Навсегда удалено { $n } цепочки.
        [many] Навсегда удалено { $n } цепочек.
       *[other] Навсегда удалено { $n } цепочки.
    }
# { $email } is another account's address.
actions-delete-other-account = Чтобы удалить навсегда из { $email }, откройте этот аккаунт и один раз удалите там.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = Удалено: { $n }
actions-removed-many-trash = В корзине: { $n }
actions-removed-many-inbox = Во входящих: { $n }
actions-removed-many-spam = В спаме: { $n }
actions-removed-many-restored = Восстановлено: { $n }
actions-removed-many-done = Готово: { $n }

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Черновик удалён
actions-removed-trash = Перемещено в корзину
actions-removed-inbox = Перемещено во входящие
actions-removed-spam = Отмечено как спам
actions-removed-restored = Восстановлено
actions-removed-done = Отмечено готовым

# The times offered when snoozing.
actions-snooze-later-today = Сегодня позже
actions-snooze-in-three-hours = Через три часа
actions-snooze-tomorrow-morning = Завтра утром
actions-snooze-this-weekend = В эти выходные
actions-snooze-next-week = На следующей неделе
actions-snooze-no-reply-three-days = Напомнить, если нет ответа 3 дня
actions-snooze-no-reply-week = Напомнить, если нет ответа неделю

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Если никто не ответит, верну { $when }
actions-snoozed-until = Отложено до { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] Не удалось изменить «{ $subject }», письмо снова в списке: { $error }
       *[no] Не удалось изменить «{ $subject }»: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Ответа пока нет
actions-woke-back = Вернулось из отложенных
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Этот аккаунт сейчас не подключён.
actions-not-in-mailbox = Этой цепочки больше нет в открытой папке.

# Marking done what may be done already.
actions-marked-done = Отмечено готовым.
actions-done-already =
    { $n ->
        [1] Эта цепочка уже готова.
       *[other] Эти цепочки уже готовы.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Нет
actions-swipe-done = Готово
actions-swipe-snooze = Отложить
actions-swipe-trash = Корзина
actions-swipe-read = Прочитано
actions-swipe-star = Пометка

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Входящие
actions-swipe-button-inbox-tip = Переместить во входящие
actions-swipe-button-done = Готово
actions-swipe-button-done-tip = Отметить готовым
actions-swipe-button-snooze = Отложить
actions-swipe-button-snooze-tip = Отложить
actions-swipe-button-delete = Удалить
actions-swipe-button-delete-tip = Удалить навсегда
actions-swipe-button-trash = Корзина
actions-swipe-button-trash-tip = Переместить в корзину
actions-swipe-button-read = Прочитано
actions-swipe-button-read-tip = Отметить как прочитанное
actions-swipe-button-unread = Непрочитано
actions-swipe-button-unread-tip = Отметить как непрочитанное
actions-swipe-button-star = Пометить
actions-swipe-button-star-tip = Пометить
actions-swipe-button-unstar = Снять
actions-swipe-button-unstar-tip = Снять пометку
actions-message-deleted = Письмо перемещено в корзину
actions-menu-send-now = Отправить сейчас

actions-menu-view-source = Показать исходный код
actions-menu-appearance = Оформление

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Действия с цепочкой
actions-menu-mailbox-a11y = Действия с папкой
actions-menu-account-a11y = Действия с аккаунтом
actions-menu-label-a11y = Действия с ярлыком
actions-menu-image-a11y = Действия с изображением
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Предыдущий месяц
actions-snooze-next-month-a11y = Следующий месяц
