## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } цепочка
        [few] { $n } цепочки
        [many] { $n } цепочек
       *[other] { $n } цепочки
    }
# Everything was as the action would set it.
quick-nothing = { $name }: менять нечего.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } осталась без изменений: { $why }.
        [few] { $n } остались без изменений: { $why }.
        [many] { $n } осталось без изменений: { $why }.
       *[other] { $n } осталось без изменений: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
        [one] в аккаунте { $accounts } нет папки «{ $folder }»
       *[other] в аккаунтах { $accounts } нет папки «{ $folder }»
    }
quick-no-tag =
    { $count ->
        [one] в аккаунте { $accounts } нет ярлыка «{ $tag }»
       *[other] в аккаунтах { $accounts } нет ярлыка «{ $tag }»
    }
quick-not-connected =
    { $count ->
        [one] аккаунт { $accounts } не подключён
       *[other] аккаунты { $accounts } не подключены
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] папки аккаунта { $accounts } ещё не известны, откройте его один раз
       *[other] папки аккаунтов { $accounts } ещё не известны, откройте каждый один раз
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = в черновиках, спаме или корзине
# Reminders are kept with the mail on this computer.
quick-no-reminders = почту на этом { -device } не удаётся открыть, поэтому вернуть их было бы нечему
# Several account names.
quick-two = { $one } и { $two }
quick-more = { $one }, { $two } и ещё { $n }

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Создать
quick-edit = Изменить
quick-delete = Удалить
quick-delete-question = Удалить «{ $name }»?
# The page's title.
quick-title-new = Новое быстрое действие
quick-title-edit = Изменить быстрое действие
quick-name = Название
# An example of a name.
quick-name-placeholder = Рассылки
quick-key = Клавиша
quick-key-detail = Действует на открытую цепочку или на выбранные.
quick-key-clear = Убрать клавишу
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } сейчас использует: { $names }. При сохранении клавиша перейдёт к этому действию.
# The heading over the steps below.
quick-steps = Шаги
quick-step-read = Прочитано или не прочитано
quick-step-star = Пометка
quick-step-add-tags = Добавить ярлыки
quick-step-remove-tags = Убрать ярлыки
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Напомнить
quick-no-reminder = Без напоминания
quick-remind-detail = Цепочка уйдёт из входящих и вернётся в это время.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Отложить: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Затем
# A step's options; the first leaves the conversation as it is.
quick-as-is = Не менять
quick-mark-read = Отметить как прочитанное
quick-mark-unread = Отметить как непрочитанное
quick-star-on = Пометить
quick-star-off = Снять пометку
quick-choose-tag = Выбрать ярлык…
quick-no-tags = Ярлыков пока нет
quick-all-tags = Других ярлыков нет
# The ✕ on a tag in the list.
quick-tag-off = Убрать «{ $tag }» из списка
quick-then-stay = Оставить на месте
quick-then-archive = Архивировать
quick-then-move = Переместить
quick-folder = Папка
quick-folder-detail = Ищется по названию в аккаунте каждой цепочки.
quick-choose-folder = Выбрать папку…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Сейчас нет ни в одном аккаунте: { $names }
quick-save = Сохранить
quick-needs = Нужны название и хотя бы один шаг.
# Its steps in a line, under its name.
quick-sum-add = Добавить { $tags }
quick-sum-remove = Убрать { $tags }
quick-sum-move = Переместить в { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Остальные: Настройки › Сочетания клавиш
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Изменить быстрые действия…

quick-step-copy = Также копировать в
quick-copy-detail = Вторая копия, куда бы ни попала сама цепочка.
quick-no-copy = Без копии
quick-sum-copy = Копировать в { $folder }
quick-one-folder = на { $accounts } письмо может быть только в одной папке, поэтому копия переместила бы его
quick-step-save = Сохранить вложения в
quick-save-detail = Прежде всего; отмена оставляет файлы на месте.
quick-save-off = Не сохранять
quick-save-gone = Сейчас нет на этом компьютере: { $folder }
quick-sum-save = Сохранить вложения в { $folder }
quick-saving = { $name }: сохранение вложений…
quick-saved = Файлов сохранено в { $folder }: { $n }. Отмена оставляет их там.
quick-saved-before = Вложения уже есть в { $folder }.
quick-no-files = Нет вложений для сохранения.
quick-saved-only = Список за это время изменился, поэтому остальные шаги не выполнены.
quick-no-save-folder = папка «{ $folder }» недоступна
quick-not-saved = не удалось сохранить «{ $file }» ({ $error })
quick-not-read = не удалось прочитать вложения ({ $error })
quick-locked = зашифровано, открыть здесь нельзя
