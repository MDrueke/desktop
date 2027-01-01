## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } розмова
        [few] { $n } розмови
        [many] { $n } розмов
       *[other] { $n } розмови
    }
# Everything was as the action would set it.
quick-nothing = { $name }: нічого змінювати.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } залишилася без змін: { $why }.
        [few] { $n } залишилися без змін: { $why }.
        [many] { $n } залишилося без змін: { $why }.
       *[other] { $n } залишилося без змін: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
        [one] в обліковому записі { $accounts } немає папки «{ $folder }»
       *[other] в облікових записах { $accounts } немає папки «{ $folder }»
    }
quick-no-tag =
    { $count ->
        [one] в обліковому записі { $accounts } немає мітки «{ $tag }»
       *[other] в облікових записах { $accounts } немає мітки «{ $tag }»
    }
quick-not-connected =
    { $count ->
        [one] обліковий запис { $accounts } не підключено
       *[other] облікові записи { $accounts } не підключено
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] папки облікового запису { $accounts } ще не відомі, відкрийте його один раз
       *[other] папки облікових записів { $accounts } ще не відомі, відкрийте кожен один раз
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = у чернетках, спамі або кошику
# Reminders are kept with the mail on this computer.
quick-no-reminders = пошту на цьому { -device } не вдається відкрити, тож ніщо не повернуло б їх
# Several account names.
quick-two = { $one } і { $two }
quick-more = { $one }, { $two } і ще { $n }

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Створити
quick-edit = Редагувати
quick-delete = Видалити
quick-delete-question = Видалити «{ $name }»?
# The page's title.
quick-title-new = Нова швидка дія
quick-title-edit = Редагувати швидку дію
quick-name = Назва
# An example of a name.
quick-name-placeholder = Розсилки
quick-key = Клавіша
quick-key-detail = Діє на відкриту розмову або на вибрані.
quick-key-clear = Прибрати клавішу
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } зараз використовує: { $names }. Після збереження клавіша перейде до цієї дії.
# The heading over the steps below.
quick-steps = Кроки
quick-step-read = Прочитано або не прочитано
quick-step-star = Зірочка
quick-step-add-tags = Додати мітки
quick-step-remove-tags = Прибрати мітки
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Нагадати
quick-no-reminder = Без нагадування
quick-remind-detail = Розмова зникне з вхідних і повернеться в цей час.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Відкласти: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Потім
# A step's options; the first leaves the conversation as it is.
quick-as-is = Не змінювати
quick-mark-read = Позначити прочитаним
quick-mark-unread = Позначити непрочитаним
quick-star-on = Позначити зірочкою
quick-star-off = Зняти зірочку
quick-choose-tag = Вибрати мітку…
quick-no-tags = Міток ще немає
quick-all-tags = Інших міток немає
# The ✕ on a tag in the list.
quick-tag-off = Прибрати «{ $tag }» зі списку
quick-then-stay = Залишити на місці
quick-then-archive = Архівувати
quick-then-move = Перемістити
quick-folder = Папка
quick-folder-detail = Шукається за назвою в обліковому записі кожної розмови.
quick-choose-folder = Вибрати папку…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Зараз немає в жодному обліковому записі: { $names }
quick-save = Зберегти
quick-needs = Потрібні назва й принаймні один крок.
# Its steps in a line, under its name.
quick-sum-add = Додати { $tags }
quick-sum-remove = Прибрати { $tags }
quick-sum-move = Перемістити до { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Решта: Параметри › Скорочення
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Редагувати швидкі дії…

quick-step-copy = Також копіювати до
quick-copy-detail = Друга копія, куди б не потрапила сама розмова.
quick-no-copy = Без копії
quick-sum-copy = Копіювати до { $folder }
quick-one-folder = на { $accounts } лист може бути лише в одній папці, тож копія перемістила б його
quick-step-save = Зберегти вкладення до
quick-save-detail = Насамперед; скасування залишає файли на місці.
quick-save-off = Не зберігати
quick-save-gone = Зараз немає на цьому комп’ютері: { $folder }
quick-sum-save = Зберегти вкладення до { $folder }
quick-saving = { $name }: збереження вкладень…
quick-saved = Файлів збережено до { $folder }: { $n }. Скасування залишає їх там.
quick-saved-before = Вкладення вже є в { $folder }.
quick-no-files = Немає вкладень для збереження.
quick-saved-only = Список тим часом змінився, тому інші кроки не виконано.
quick-no-save-folder = папка «{ $folder }» недоступна
quick-not-saved = не вдалося зберегти «{ $file }» ({ $error })
quick-not-read = не вдалося прочитати вкладення ({ $error })
quick-locked = зашифровано, відкрити тут не можна
