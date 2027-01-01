# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = ДИНАМІЧНІ СКРИНЬКИ
smart-new = Нова динамічна скринька
smart-edit = Змінити динамічну скриньку…
smart-delete = Видалити динамічну скриньку

smart-title-new = Нова динамічна скринька
smart-title-edit = Змінити динамічну скриньку
smart-name = Назва
smart-name-hint = Назва динамічної скриньки
# Before and after the choice between any and all.
smart-match-before = Містить листи, що відповідають
smart-match-after = з наведених нижче умов:
smart-match = Скільки умов має виконуватися
smart-any = хоча б одній
smart-all = кожній
smart-field = Що перевіряє умова
smart-how = Як має збігатися
smart-value = Значення
smart-value-hint = Значення
smart-choose = Вибрати…
# After a number of days.
smart-days = дн.
smart-condition-a11y = Умова { $n }
smart-remove = Вилучити умову { $n }
smart-add = Додати умову
smart-include-trash = Включати листи з Кошика
smart-include-sent = Включати листи з Надісланих
smart-save = Зберегти
smart-too-long = Це забагато для одного пошуку. Видаліть умову або скоротіть одну з них.

## Settings › Smart mailboxes

settings-tab-smart = Динамічні скриньки
settings-smart-what = Показує листи, що відповідають її умовам, де б вони не були. Нічого не переміщується.
settings-smart-none = Немає динамічних скриньок
settings-smart-how = Щоб створити скриньку, виберіть «Нова динамічна скринька» або натисніть + на бічній панелі.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Будь-яка з: { $conditions }
settings-smart-all = Усі: { $conditions }
settings-smart-delete-detail = Листи, які вона показує, залишаться на своїх місцях.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Імпорт з Apple Mail
smart-import-what = Переносить динамічні скриньки, які є у вас у Пошті на цьому Mac.
smart-import-choose = Імпортувати…
# The button of the window a file is chosen in.
smart-import-prompt = Імпортувати
smart-imported = { $n ->
    [one] Імпортовано { $n } динамічну скриньку з Apple Mail.
    [few] Імпортовано { $n } динамічні скриньки з Apple Mail.
    [many] Імпортовано { $n } динамічних скриньок з Apple Mail.
   *[other] Імпортовано { $n } динамічної скриньки з Apple Mail.
}
smart-import-none = В Apple Mail немає динамічних скриньок, яких ще немає тут.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Пропущено через умову, якої немає в Nimbra: { $names }.
smart-import-unreadable = Цей файл не містить динамічних скриньок Apple Mail. Виберіть SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Виберіть SyncedSmartMailboxes.plist у ~/Library/Mail/V10/MailData. Папку Library приховано: натисніть ⇧⌘G і введіть шлях.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = Це копія, яку зберігає iCloud, і вона може трохи відставати. Щоб використати натомість власний файл Пошти, виберіть його.
smart-import-file = Вибрати файл…

## What a condition looks at

smart-field-message = Увесь лист
smart-field-from = Відправник
smart-field-recipient = Будь-який одержувач
smart-field-subject = Тема
smart-field-received = Дата отримання
smart-field-account = Обліковий запис
smart-field-flagged = Лист із зірочкою
smart-field-unflagged = Лист без зірочки
smart-field-read = Лист прочитано
smart-field-unread = Лист не прочитано
smart-field-in-mailbox = Лист у скриньці
smart-field-not-in-mailbox = Лист не в скриньці
smart-field-attachments = Має вкладення
smart-field-attachment-name = Назва вкладення

## How it matches

smart-how-contains = містить
smart-how-contains-not = не містить
smart-how-begins = починається з
smart-how-ends = закінчується на
smart-how-is = збігається з
smart-how-is-not = не збігається з
smart-how-today = сьогодні
smart-how-within = за останні
smart-how-not-within = не за останні
