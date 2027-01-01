# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Про Nimbra
menu-app-check-for-updates = Перевірити оновлення…
menu-app-settings = Параметри…
menu-app-hide-nimbra = Сховати Nimbra
menu-app-hide-others = Сховати інші
menu-app-show-all = Показати всі
menu-app-quit-nimbra = Вийти з Nimbra

menu-file = Файл
menu-file-new-message = Новий лист
menu-file-check-for-mail = Перевірити пошту
menu-file-print-conversation = Друкувати розмову…
menu-file-print-this-message = Друкувати цей лист…
menu-file-close-window = Закрити вікно

menu-edit = Редагування
menu-edit-cut = Вирізати
menu-edit-copy = Копіювати
menu-edit-paste = Вставити
menu-edit-select-all = Вибрати все
menu-edit-find-mail = Знайти пошту
menu-edit-command-palette = Палітра команд…

menu-view = Перегляд
menu-view-show-or-hide-sidebar = Показати або сховати бічну панель
menu-view-show-or-hide-list = Показати або сховати список
menu-view-original-formatting-or-reader = Оригінал або режим читача
menu-view-default-text-size = Стандартний розмір тексту
menu-view-bigger-text = Більший текст
menu-view-smaller-text = Менший текст
menu-view-actual-size = Реальний розмір
menu-view-zoom-in = Збільшити
menu-view-zoom-out = Зменшити

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Оформлення
menu-appearance-system = Системне
menu-appearance-light = Світле
menu-appearance-dark = Темне
menu-appearance-switch-light-and-dark = Перемкнути світле й темне

menu-message = Лист
menu-message-reply = Відповісти
menu-message-reply-all = Відповісти всім
menu-message-forward = Переслати
menu-message-forward-as-attachment = Переслати як вкладення
menu-message-mark-done = Позначити як готове
menu-message-mark-read-or-unread = Позначити прочитаним чи непрочитаним
menu-message-star = Позначити зірочкою
menu-message-snooze = Відкласти…
menu-message-move-to = Перемістити…
menu-message-move-to-trash = Перемістити в кошик
menu-message-report-spam = Позначити як спам
menu-message-undo = Скасувати

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Вікно
menu-window-minimize = Згорнути
menu-window-close-window = Закрити вікно

menu-window-button-minimize = Згорнути
menu-window-button-maximize = Розгорнути
menu-window-button-restore = Відновити

menu-help = Довідка
menu-help-report-a-problem = Повідомити про проблему…
menu-help-keyboard-shortcuts = Клавіатурні скорочення
menu-help-release-notes = Нотатки до випуску
menu-help-diagnostics = Діагностика…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Новий лист
menu-dock-inbox = Вхідні
menu-dock-starred = Із зірочкою
menu-dock-snoozed = Відкладені
menu-dock-drafts = Чернетки
menu-dock-sent = Надіслані

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Введіть команду, скриньку або слова для пошуку
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Папка або мітка
        [1] Папка або мітка
        [one] Папка або мітка для { $n } розмови
        [few] Папка або мітка для { $n } розмов
        [many] Папка або мітка для { $n } розмов
       *[other] Папка або мітка для { $n } розмови
    }
palette-move-to = Перемістити…
palette-hide-images = Приховати зображення в режимі читача
palette-show-images = Показати зображення в режимі читача
palette-snooze = Відкласти…
palette-all-inboxes = Усі вхідні
# Beside an account's row, dimmed.
palette-account = Обліковий запис
# The last row while typing; $words is what was typed.
palette-search-mail = Шукати в пошті «{ $words }»
palette-inbox = Вхідні
palette-spam = Спам
palette-new-folder = Нова папка…
palette-new-label = Нова мітка…
# Group headings, shown in capitals.
palette-head-conversation = Ця розмова
palette-head-commands = Команди
palette-head-go-to = Перейти
palette-head-mail = Пошта
palette-head-recent = Нещодавні
palette-head-move-to = Перемістити
palette-head-everywhere = Усюди
# The badge before the field in Move to.
palette-move-to-badge = Перемістити
palette-nowhere = Поки немає куди це перемістити.
palette-no-matches = Немає збігів
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Перемістити
palette-enter-open = Відкрити
palette-enter-search = Шукати
palette-enter-run = Виконати
palette-hint-navigate = Навігація
palette-hint-commands = Команди
palette-hint-close = Закрити
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = Змінити скорочення
palette-hint-remove = Прибрати скорочення

menu-message-view-source = Показати вихідний код
palette-view-source = Показати вихідний код
palette-copy-source = Копіювати вихідний код

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = Палітра команд
palette-results-a11y = Результати
palette-count-a11y =
    { $n ->
        [one] { $n } збіг
        [few] { $n } збіги
        [many] { $n } збігів
       *[other] { $n } збігу
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = Переміщення до «{ $folder }» в { $account }…
palette-across-moved = Переміщено до «{ $folder }» в { $account }. Скасування поверне лише оригінал.
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
        [one] Скопійовано до «{ $folder }» в { $account }. Тим часом щось змінилося, тому оригінал не переміщено ({ $n }).
        [few] Скопійовано до «{ $folder }» в { $account }. Тим часом змінилися { $n }, тому їхні оригінали не переміщено.
        [many] Скопійовано до «{ $folder }» в { $account }. Тим часом змінилося { $n }, тому їхні оригінали не переміщено.
       *[other] Скопійовано до «{ $folder }» в { $account }. Тим часом змінилося { $n }, тому їхні оригінали не переміщено.
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = Переміщено до «{ $folder }» в { $account }. Оригінал у кошику.
palette-across-failed = Не переміщено до { $account }, оригінал не змінено: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = Частина листів розмови вже в { $account }.
palette-across-not-connected = Обліковий запис { $account } не підключено.
palette-across-copy-badge = Копіювати
palette-across-copy-placeholder =
    { $n ->
        [0] Папка в іншому обліковому записі для копії
        [1] Папка в іншому обліковому записі для копії
        [one] Папка в іншому обліковому записі для копій { $n } розмови
        [few] Папка в іншому обліковому записі для копій { $n } розмов
        [many] Папка в іншому обліковому записі для копій { $n } розмов
       *[other] Папка в іншому обліковому записі для копій { $n } розмови
    }
palette-across-enter-copy = Копіювати
palette-across-copying = Копіювання до «{ $folder }» в { $account }…
palette-across-copy-done = Скопійовано до «{ $folder }» в { $account }. Оригінал залишається на місці.
palette-across-copy-failed = Не скопійовано до { $account }: { $why }
palette-across-into-placeholder = Папка в { $account }
palette-across-menu-account = До { $account }…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = У цій розмові є ненадіслана чернетка. Спершу надішліть або відхиліть її чи скопіюйте розмову.
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = У цій розмові немає листів, які можна перемістити або скопіювати.
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
        [one] В { $account } вже є { $n }, решта залишилася як була: { $why }
        [few] В { $account } вже є { $n }, решта залишилася як була: { $why }
        [many] В { $account } вже є { $n }, решта залишилася як була: { $why }
       *[other] В { $account } вже є { $n }, решта залишилася як була: { $why }
    }
