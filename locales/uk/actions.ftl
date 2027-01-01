# A row's right-click menu in the message list.

actions-menu-mark-read = Позначити прочитаним
actions-menu-mark-unread = Позначити непрочитаним
actions-menu-star = Позначити зірочкою
actions-menu-unstar = Зняти зірочку
actions-menu-mark-done = Позначити як готове
actions-menu-move-to-inbox = Перемістити у «Вхідні»
actions-menu-move-to-trash = Перемістити в кошик
actions-menu-delete-forever = Видалити остаточно
actions-menu-report-spam = Позначити як спам
actions-menu-open-in-gmail = Відкрити в Gmail
actions-menu-find-from = Листи від { $address }
actions-menu-find-with = Усе листування з { $address }
actions-menu-find-subject = Листи з цією темою

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Перше завантаження { $service }…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Перше завантаження пошти…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } розмова
        [few] { $n } розмови
        [many] { $n } розмов
       *[other] { $n } розмови
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Перезапустити
actions-menu-update = Оновити
actions-menu-updating = Оновлення до Nimbra { $version }…
actions-menu-checking = Перевірка Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Закрити
actions-notice-in-palette-a11y = «{ $action }» є і в палітрі команд, { $key }.
actions-menu-undo = Скасувати
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Надіслано

# The composer's From menu.
actions-menu-edit-addresses = Змінити адреси…

# The label picker.
actions-menu-search = Пошук
actions-menu-no-matches = Немає збігів
actions-menu-labels-need-account = Для міток потрібен підключений обліковий запис.
actions-menu-one-account = Виберіть розмови з одного облікового запису.
actions-menu-no-labels = У вас ще немає міток.
actions-menu-no-tags = У вас ще немає тегів.
actions-menu-create-new = Створити нову…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Вхідні
actions-menu-spam = Спам
actions-menu-nowhere = Поки немає куди це перемістити.

actions-menu-copy = Копіювати
actions-menu-open-link = Відкрити посилання
actions-menu-copy-link = Копіювати посилання
actions-menu-save-image = Зберегти зображення як…
actions-menu-copy-image = Копіювати зображення
actions-menu-open-image = Відкрити зображення
actions-menu-copy-nimbra-link = Копіювати посилання Nimbra
actions-link-copied = Посилання скопійовано
actions-address-copied = Адресу скопійовано

# The composer's signature menu.
actions-menu-no-signature = Без підпису
actions-menu-edit-signatures = Змінити підписи…
actions-menu-reset-signature = Повернути збережений підпис
# A signature saved without a name.
actions-menu-untitled-signature = Без назви

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Змінити…
actions-menu-new-folder-inside = Нова вкладена папка…
actions-menu-delete-folder = Видалити папку…
actions-menu-new-label-inside = Нова вкладена мітка…
actions-menu-delete-label = Видалити мітку…
actions-menu-delete-tag = Видалити тег…
actions-menu-move-up = Перемістити вгору
actions-menu-move-down = Перемістити вниз
actions-menu-mute-notifications = Вимкнути сповіщення
actions-menu-unmute-notifications = Увімкнути сповіщення

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Показувати на бічній панелі
actions-menu-show-mailbox = Показати { $name }
actions-menu-show-all-hidden = Показати всі
actions-menu-sidebar-settings = Параметри бічної панелі…
actions-menu-hide-from-sidebar = Сховати з бічної панелі
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Скинути порядок категорій вхідних
        [labels] Скинути порядок міток
        [folders] Скинути порядок тек
       *[other] Скинути порядок скриньок
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Очистити спам…
       *[trash] Очистити кошик…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Режим читача
actions-menu-original = Оригінальний вигляд
actions-menu-forward-attachment = Переслати як вкладення
actions-menu-print-conversation = Друкувати розмову
actions-menu-print = Друкувати
actions-menu-save-all-attachments = Зберегти всі вкладення
actions-menu-avatar-color = Колір аватара
actions-menu-always-show-in = Завжди показувати в…
actions-menu-category-automatic = Автоматично
actions-menu-category-put = { $name }: завжди показувати в «{ $category }»
actions-menu-category-put-automatic = { $name }: знову сортується автоматично
actions-menu-filter-like-this = Фільтрувати схожі листи
actions-menu-block-name = Заблокувати { $name }
actions-menu-unblock-name = Розблокувати { $name }
actions-menu-delete-message = Видалити цей лист
actions-menu-restore-message = Відновити цей лист
actions-menu-mark-unread-from-here = Позначити непрочитаним звідси
actions-menu-translate = Перекласти
actions-menu-remind-if-no-reply = Нагадати, якщо немає відповіді

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Очищення: { $name }…
actions-empty-already = «{ $name }» уже порожній.
actions-emptied =
    { $n ->
        [one] Остаточно видалено { $n } лист із «{ $name }».
        [few] Остаточно видалено { $n } листи з «{ $name }».
        [many] Остаточно видалено { $n } листів з «{ $name }».
       *[other] Остаточно видалено { $n } листа з «{ $name }».
    }
# Shown with the error that stopped it.
actions-empty-failed = «{ $name }» не очищено
# { $email } is another account's address.
actions-empty-other-account = Щоб очистити «{ $name }» в { $email }, відкрийте той обліковий запис і очистьте там один раз.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Спам
actions-bin-trash = Кошик

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] Остаточно видалено { $n } розмову.
        [few] Остаточно видалено { $n } розмови.
        [many] Остаточно видалено { $n } розмов.
       *[other] Остаточно видалено { $n } розмови.
    }
# { $email } is another account's address.
actions-delete-other-account = Щоб остаточно видалити з { $email }, відкрийте той обліковий запис і видаліть там один раз.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = Відхилено: { $n }
actions-removed-many-trash = Переміщено в кошик: { $n }
actions-removed-many-inbox = Переміщено у «Вхідні»: { $n }
actions-removed-many-spam = Позначено як спам: { $n }
actions-removed-many-restored = Відновлено: { $n }
actions-removed-many-done = Позначено як готові: { $n }

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Чернетку відхилено
actions-removed-trash = Переміщено в кошик
actions-removed-inbox = Переміщено у «Вхідні»
actions-removed-spam = Позначено як спам
actions-removed-restored = Відновлено
actions-removed-done = Позначено як готове

# The times offered when snoozing.
actions-snooze-later-today = Пізніше сьогодні
actions-snooze-in-three-hours = За три години
actions-snooze-tomorrow-morning = Завтра вранці
actions-snooze-this-weekend = Цими вихідними
actions-snooze-next-week = Наступного тижня
actions-snooze-no-reply-three-days = Нагадати, якщо немає відповіді 3 дні
actions-snooze-no-reply-week = Нагадати, якщо немає відповіді тиждень

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Поверну її { $when }, якщо ніхто не відповість
actions-snoozed-until = Відкладено до { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] Не вдалося змінити «{ $subject }», лист знову в списку: { $error }
       *[no] Не вдалося змінити «{ $subject }»: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Відповіді ще немає
actions-woke-back = Повернулося з відкладених
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Цей обліковий запис зараз не підключено.
actions-not-in-mailbox = Цієї розмови вже немає у відкритій скриньці.

# Marking done what may be done already.
actions-marked-done = Позначено як готове.
actions-done-already =
    { $n ->
        [1] Ця розмова вже готова.
       *[other] Ці розмови вже готові.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Немає
actions-swipe-done = Готово
actions-swipe-snooze = Відкласти
actions-swipe-trash = Кошик
actions-swipe-read = Прочитане
actions-swipe-star = Зірочка

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Вхідні
actions-swipe-button-inbox-tip = Перемістити у «Вхідні»
actions-swipe-button-done = Готово
actions-swipe-button-done-tip = Позначити як готове
actions-swipe-button-snooze = Відкласти
actions-swipe-button-snooze-tip = Відкласти
actions-swipe-button-delete = Видалити
actions-swipe-button-delete-tip = Видалити назавжди
actions-swipe-button-trash = Кошик
actions-swipe-button-trash-tip = Перемістити в кошик
actions-swipe-button-read = Прочитане
actions-swipe-button-read-tip = Позначити прочитаним
actions-swipe-button-unread = Непрочитане
actions-swipe-button-unread-tip = Позначити непрочитаним
actions-swipe-button-star = Зірочка
actions-swipe-button-star-tip = Позначити зірочкою
actions-swipe-button-unstar = Без зірочки
actions-swipe-button-unstar-tip = Зняти зірочку
actions-message-deleted = Лист переміщено в кошик
actions-menu-send-now = Надіслати зараз

actions-menu-view-source = Показати вихідний код
actions-menu-appearance = Оформлення

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Дії з розмовою
actions-menu-mailbox-a11y = Дії зі скринькою
actions-menu-account-a11y = Дії з обліковим записом
actions-menu-label-a11y = Дії з міткою
actions-menu-image-a11y = Дії із зображенням
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Попередній місяць
actions-snooze-next-month-a11y = Наступний місяць
