# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Вибрано всі: { $n }
# Some threads are picked; { $n } is how many.
list-selected = Вибрано: { $n }
list-select-all = Вибрати все
list-clear-selection = Скасувати вибір
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Вибрано першу { $count } розмову.
        [few] Вибрано перші { $count } розмови.
        [many] Вибрано перші { $count } розмов.
       *[other] Вибрано перші { $count } розмови.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } розмову вибрано
        [few] { $n } розмови вибрано
        [many] { $n } розмов вибрано
       *[other] { $n } розмови вибрано
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Позначити як готове
list-move-to-inbox = Перемістити у «Вхідні»
list-read-or-unread = Прочитане чи непрочитане
list-star = Позначити зірочкою
list-label = Мітка
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Отримано
list-move-to = Перемістити
list-snooze = Відкласти
list-spam = Спам
list-trash = Кошик
list-select = Вибрати
list-deselect = Скасувати вибір
list-saving-to-drafts = Збереження в «Чернетки»
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Збережено локально, очікує синхронізації
list-scheduled-to-send = Заплановано до надсилання
list-remind-if-no-reply = Нагадати, якщо не буде відповіді за 3 дні

## Pull to refresh

list-pull-to-refresh = Потягніть, щоб оновити
list-release-to-refresh = Відпустіть, щоб оновити
list-checking-for-mail = Перевірка пошти…
# Shown when a refresh has finished.
list-pull-done = Готово

## The list's header

# Filter: every thread.
list-filter-all = Усі
# Filter: unread threads only.
list-filter-unread = Непрочитані
list-filter-needs-reply = Чекають відповіді
list-compose = Написати
list-new-message = Новий лист

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Немає непрочитаних у «{ $mailbox }»
list-empty-unread-line = Прочитане досі тут.
list-empty-search-title = Немає результатів
# { $query } is what was searched for.
list-empty-search-line = Нічого не відповідає запиту «{ $query }».
list-search-for = Результати за запитом «{ $query }»
list-create-filter = Створити фільтр
list-search-count =
    { $n ->
        [one] { $count } результат
        [few] { $count } результати
        [many] { $count } результатів
       *[other] { $count } результату
    }
list-search-about =
    { $n ->
        [one] Приблизно { $count } результат
        [few] Приблизно { $count } результати
        [many] Приблизно { $count } результатів
       *[other] Приблизно { $count } результату
    }
list-empty-unlisted-title = Тут ще не все
list-empty-unlisted-line = Решту не вдалося перевірити. Оновіть, щоб спробувати ще раз.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = У «{ $mailbox }» порожньо
list-empty-snoozed-line = Натисніть H на розмові, щоб відкласти її на потім.
new-senders-show-all = Показати всі ({ $n })
list-empty-screener-title = Ніхто не чекає
list-empty-screener-line = Листи від незнайомих людей чекають тут на вашу відповідь.
list-empty-scheduled-line = Листи, надіслані пізніше, чекають тут, доки не підуть.
list-empty-reminders-line = Натисніть H і виберіть «Нагадати, якщо немає відповіді», щоб дізнатися, коли ніхто не відповість.
list-empty-line = Тут з’являтимуться розмови.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Непрочитаних немає.
        [one] { $count } непрочитана розмова.
        [few] { $count } непрочитані розмови.
        [many] { $count } непрочитаних розмов.
       *[other] { $count } непрочитаної розмови.
    }
list-idle-drafts-line = Розпочаті листи чекають тут, доки ви їх не надішлете.
# Beside the J and K keys: they move through the list.
list-idle-move = Навігація
# Beside the Return key: it opens the conversation.
list-idle-open = Відкрити

## Inbox Zero

list-inbox-zero = Inbox Zero.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Натисніть
list-undo-after = для скасування
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Заплановані
list-mailbox-trash = Кошик
list-mailbox-spam = Спам
list-mailbox-inbox = Вхідні
list-mailbox-drafts = Чернетки
list-mailbox-sent = Надіслані
list-mailbox-done = Готові

## The list's sections

list-section-senders = НОВІ ВІДПРАВНИКИ
list-section-starred = ІЗ ЗІРОЧКОЮ
list-section-rest = РЕШТА

## Dragging threads

list-drag-other-account = Ці розмови належать іншому обліковому запису, а цей не може їх прийняти.
list-drag-already-in-inbox = Уже у «Вхідних».
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Я

## Screen readers

list-filters-a11y = Фільтр
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Непрочитане
list-row-starred-a11y = Із зірочкою
list-row-draft = Чернетка
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } і ще { $n }
        [few] { $sender } і ще { $n }
        [many] { $sender } і ще { $n }
       *[other] { $sender } і ще { $n }
    }
list-row-snoozed-a11y = Відкладено до { $when }
list-row-reminder-a11y = Повернеться { $when }, якщо ніхто не відповість
list-row-messages-a11y =
    { $n ->
        [one] { $n } повідомлення
        [few] { $n } повідомлення
        [many] { $n } повідомлень
       *[other] { $n } повідомлення
    }
list-row-group-a11y = Група
list-group-count-more-a11y = { $n } або більше
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Назад до «Вхідних»
list-group-done-title =
    { $n ->
        [one] Позначити { $n } розмову як готову?
        [few] Позначити { $n } розмови як готові?
        [many] Позначити { $n } розмов як готові?
       *[other] Позначити { $n } розмови як готові?
    }
list-group-trash-title =
    { $n ->
        [one] Перемістити { $n } розмову в кошик?
        [few] Перемістити { $n } розмови в кошик?
        [many] Перемістити { $n } розмов у кошик?
       *[other] Перемістити { $n } розмови в кошик?
    }
list-group-ask-starred = Із зірочкою: { $n }.
list-group-ask-older = Старіші розмови з цим відправником залишаться.
list-row-invite-a11y = Запрошення
list-row-attachments-a11y = Вкладення
list-row-note-a11y = Нотатка: { $note }
list-loading-a11y = Завантаження пошти
list-loading-more-a11y = Завантаження інших розмов

list-duplicate-also-in = Також у { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Усі файли
files-kind-image = Зображення
files-kind-pdf = PDF
files-kind-document = Документи
files-kind-sheet = Таблиці
files-kind-slides = Презентації
files-kind-video = Відео
files-kind-audio = Аудіо
files-kind-archive = ZIP-архіви
files-kind-invite = Запрошення
files-kind-code = Код
files-kind-other = Інші файли
files-anyone = Будь-хто
files-you = Я
files-find = Знайти файл
files-kinds-a11y = Тип файлу
files-senders-a11y = Відправник
files-since = Файли від { $date }
files-everything = Усі файли
files-kept = Файли зі збереженої пошти кожного облікового запису
files-keep-more = Зберігати старішу пошту
files-downloading = Старіша пошта ще завантажується.
files-empty = Файлів поки немає
files-empty-line = Файли, які ви надіслали й отримали.
files-empty-match = Немає відповідних файлів
files-show-all = Показати всі файли
files-save-all = Зберегти всі
files-clear = Скинути
files-picked = { $n ->
    [one] Вибрано { $n } файл
    [few] Вибрано { $n } файли
    [many] Вибрано { $n } файлів
   *[other] Вибрано { $n } файлу
}
files-saved = { $n ->
    [one] { $n } файл збережено в { $folder }.
    [few] { $n } файли збережено в { $folder }.
    [many] { $n } файлів збережено в { $folder }.
   *[other] { $n } файлу збережено в { $folder }.
}
