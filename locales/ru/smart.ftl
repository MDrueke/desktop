# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = СМАРТ-ЯЩИКИ
smart-new = Новый смарт-ящик
smart-edit = Изменить смарт-ящик…
smart-delete = Удалить смарт-ящик

smart-title-new = Новый смарт-ящик
smart-title-edit = Изменить смарт-ящик
smart-name = Название
smart-name-hint = Название смарт-ящика
# Before and after the choice between any and all.
smart-match-before = Содержит письма, соответствующие
smart-match-after = из следующих условий:
smart-match = Сколько условий должно выполняться
smart-any = хотя бы одному
smart-all = каждому
smart-field = Что проверяет условие
smart-how = Как должно совпадать
smart-value = Значение
smart-value-hint = Значение
smart-choose = Выбрать…
# After a number of days.
smart-days = дн.
smart-condition-a11y = Условие { $n }
smart-remove = Удалить условие { $n }
smart-add = Добавить условие
smart-include-trash = Включать письма из Корзины
smart-include-sent = Включать письма из Отправленных
smart-save = Сохранить
smart-too-long = Слишком большой запрос для одного поиска. Удалите условие или сократите его.

## Settings › Smart mailboxes

settings-tab-smart = Смарт-ящики
settings-smart-what = Показывает письма, соответствующие его условиям, где бы они ни находились. Ничего не перемещается.
settings-smart-none = Нет смарт-ящиков
settings-smart-how = Чтобы создать смарт-ящик, выберите «Новый смарт-ящик» или нажмите + на боковой панели.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Любое из: { $conditions }
settings-smart-all = Все: { $conditions }
settings-smart-delete-detail = Письма, которые он показывает, останутся на своих местах.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Импорт из Apple Mail
smart-import-what = Переносит смарт-ящики, которые есть у вас в Почте на этом Mac.
smart-import-choose = Импорт…
# The button of the window a file is chosen in.
smart-import-prompt = Импортировать
smart-imported = { $n ->
    [one] Импортирован { $n } смарт-ящик из Apple Mail.
    [few] Импортировано { $n } смарт-ящика из Apple Mail.
    [many] Импортировано { $n } смарт-ящиков из Apple Mail.
   *[other] Импортировано { $n } смарт-ящика из Apple Mail.
}
smart-import-none = В Apple Mail нет смарт-ящиков, которых ещё нет здесь.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Пропущены из-за условия, которого нет в Nimbra: { $names }.
smart-import-unreadable = В этом файле нет смарт-ящиков Apple Mail. Выберите SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Выберите SyncedSmartMailboxes.plist в ~/Library/Mail/V10/MailData. Папка Library скрыта: нажмите ⇧⌘G и введите путь.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = Это копия, которую хранит iCloud, и она может немного отставать. Чтобы использовать вместо неё собственный файл Почты, выберите его.
smart-import-file = Выбрать файл…

## What a condition looks at

smart-field-message = Всё письмо
smart-field-from = Отправитель
smart-field-recipient = Любой получатель
smart-field-subject = Тема
smart-field-received = Дата получения
smart-field-account = Аккаунт
smart-field-flagged = Письмо помечено
smart-field-unflagged = Письмо не помечено
smart-field-read = Письмо прочитано
smart-field-unread = Письмо не прочитано
smart-field-in-mailbox = Письмо в ящике
smart-field-not-in-mailbox = Письмо не в ящике
smart-field-attachments = Есть вложения
smart-field-attachment-name = Имя любого вложения

## How it matches

smart-how-contains = содержит
smart-how-contains-not = не содержит
smart-how-begins = начинается с
smart-how-ends = заканчивается на
smart-how-is = совпадает с
smart-how-is-not = не совпадает с
smart-how-today = сегодня
smart-how-within = за последние
smart-how-not-within = не за последние
