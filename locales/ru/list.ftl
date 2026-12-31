# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Выбраны все: { $n }
# Some threads are picked; { $n } is how many.
list-selected = Выбрано: { $n }
list-select-all = Выбрать все
list-clear-selection = Снять выбор
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Выбрана первая { $count } цепочка.
        [few] Выбраны первые { $count } цепочки.
        [many] Выбраны первые { $count } цепочек.
       *[other] Выбраны первые { $count } цепочки.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] Выбрана { $n } цепочка
        [few] Выбрано { $n } цепочки
        [many] Выбрано { $n } цепочек
       *[other] Выбрано { $n } цепочки
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Отметить готовым
list-move-to-inbox = Переместить во входящие
list-read-or-unread = Прочитано или нет
list-star = Пометить
list-label = Ярлык
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Получено
list-move-to = Переместить
list-snooze = Отложить
list-spam = Спам
list-trash = Корзина
list-select = Выбрать
list-deselect = Снять выбор
list-saving-to-drafts = Сохранение в черновики
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Сохранено локально, ожидает синхронизации
list-scheduled-to-send = Запланировано к отправке
list-remind-if-no-reply = Напомнить, если нет ответа 3 дня

## Pull to refresh

list-pull-to-refresh = Потяните, чтобы обновить
list-release-to-refresh = Отпустите, чтобы обновить
list-checking-for-mail = Проверка почты…
# Shown when a refresh has finished.
list-pull-done = Готово

## The list's header

# Filter: every thread.
list-filter-all = Все
# Filter: unread threads only.
list-filter-unread = Непрочитанные
list-filter-needs-reply = Ждут ответа
list-compose = Написать
list-new-message = Новое письмо

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Нет непрочитанных: { $mailbox }
list-empty-unread-line = Прочитанное по-прежнему здесь.
list-empty-search-title = Ничего не найдено
# { $query } is what was searched for.
list-empty-search-line = Нет совпадений с «{ $query }».
list-search-for = Результаты по запросу «{ $query }»
list-create-filter = Создать фильтр
list-search-count =
    { $n ->
        [one] { $count } результат
        [few] { $count } результата
        [many] { $count } результатов
       *[other] { $count } результата
    }
list-search-about =
    { $n ->
        [one] Примерно { $count } результат
        [few] Примерно { $count } результата
        [many] Примерно { $count } результатов
       *[other] Примерно { $count } результата
    }
list-empty-unlisted-title = Ещё не всё здесь
list-empty-unlisted-line = Остальное не удалось проверить. Обновите, чтобы повторить.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Пусто: { $mailbox }
list-empty-snoozed-line = Нажмите H на цепочке, чтобы отложить её на потом.
new-senders-show-all = Показать все ({ $n })
list-empty-screener-title = Никто не ждёт
list-empty-screener-line = Письма от незнакомых людей ждут здесь вашего ответа.
list-empty-scheduled-line = Письма, отправленные позже, ждут здесь своего часа.
list-empty-reminders-line = Нажмите H и выберите «Напомнить, если нет ответа», чтобы узнать, когда никто не ответит.
list-empty-line = Здесь появятся цепочки.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Непрочитанных нет.
        [one] { $count } непрочитанная цепочка.
        [few] { $count } непрочитанные цепочки.
        [many] { $count } непрочитанных цепочек.
       *[other] { $count } непрочитанной цепочки.
    }
list-idle-drafts-line = Начатые письма ждут здесь, пока вы их не отправите.
# Beside the J and K keys: they move through the list.
list-idle-move = Навигация
# Beside the Return key: it opens the conversation.
list-idle-open = Открыть

## Inbox Zero

list-inbox-zero = Входящие пусты.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Нажмите
list-undo-after = для отмены
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Запланированные
list-mailbox-trash = Корзина
list-mailbox-spam = Спам
list-mailbox-inbox = Входящие
list-mailbox-drafts = Черновики
list-mailbox-sent = Отправленные
list-mailbox-done = Готово

## The list's sections

list-section-senders = НОВЫЕ ОТПРАВИТЕЛИ
list-section-starred = ПОМЕЧЕННЫЕ
list-section-rest = ВСЁ ОСТАЛЬНОЕ

## Dragging threads

list-drag-other-account = Эти цепочки принадлежат другому аккаунту, а этот не может их принять.
list-drag-already-in-inbox = Уже во входящих.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Я

## Screen readers

list-filters-a11y = Фильтр
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Непрочитано
list-row-starred-a11y = Помечено
list-row-draft = Черновик
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } и ещё { $n }
        [few] { $sender } и ещё { $n }
        [many] { $sender } и ещё { $n }
       *[other] { $sender } и ещё { $n }
    }
list-row-snoozed-a11y = Отложено до { $when }
list-row-reminder-a11y = Вернётся { $when }, если никто не ответит
list-row-messages-a11y =
    { $n ->
        [one] { $n } сообщение
        [few] { $n } сообщения
        [many] { $n } сообщений
       *[other] { $n } сообщения
    }
list-row-group-a11y = Группа
list-group-count-more-a11y = { $n } или больше
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Назад во «Входящие»
list-group-done-title =
    { $n ->
        [one] Отметить { $n } цепочку готовой?
        [few] Отметить { $n } цепочки готовыми?
        [many] Отметить { $n } цепочек готовыми?
       *[other] Отметить { $n } цепочки готовыми?
    }
list-group-trash-title =
    { $n ->
        [one] Переместить { $n } цепочку в корзину?
        [few] Переместить { $n } цепочки в корзину?
        [many] Переместить { $n } цепочек в корзину?
       *[other] Переместить { $n } цепочки в корзину?
    }
list-group-ask-starred = Из них с пометкой: { $n }.
list-group-ask-older = Более старые цепочки с этим отправителем останутся.
list-row-invite-a11y = Приглашение
list-row-attachments-a11y = Вложения
list-row-note-a11y = Заметка: { $note }
list-loading-a11y = Загрузка почты
list-loading-more-a11y = Загрузка других цепочек

list-duplicate-also-in = Также в { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Все файлы
files-kind-image = Изображения
files-kind-pdf = PDF
files-kind-document = Документы
files-kind-sheet = Таблицы
files-kind-slides = Презентации
files-kind-video = Видео
files-kind-audio = Аудио
files-kind-archive = ZIP-архивы
files-kind-invite = Приглашения
files-kind-code = Код
files-kind-other = Другие файлы
files-anyone = Кто угодно
files-you = Я
files-find = Найти файл
files-kinds-a11y = Тип файла
files-senders-a11y = Отправитель
files-since = Файлы с { $date }
files-everything = Все файлы
files-kept = Файлы из сохранённой почты каждого аккаунта
files-keep-more = Хранить более старую почту
files-downloading = Более старая почта ещё загружается.
files-empty = Файлов пока нет
files-empty-line = Файлы, которые вы отправили и получили.
files-empty-match = Подходящих файлов нет
files-show-all = Показать все файлы
files-save-all = Сохранить все
files-clear = Сбросить
files-picked = { $n ->
    [one] Выбран { $n } файл
    [few] Выбрано { $n } файла
    [many] Выбрано { $n } файлов
   *[other] Выбрано { $n } файла
}
files-saved = { $n ->
    [one] { $n } файл сохранён в { $folder }.
    [few] { $n } файла сохранено в { $folder }.
    [many] { $n } файлов сохранено в { $folder }.
   *[other] { $n } файла сохранено в { $folder }.
}
