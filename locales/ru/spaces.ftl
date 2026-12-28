# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Новое пространство
# Before there are Spaces: the switcher's one item, standing for every account (its tooltip,
# then what screen readers say), and the one row of its right-click menu.
spaces-home = Главная
spaces-home-a11y = Главная, все аккаунты
spaces-hide-switcher = Скрыть переключатель пространств
# The name of the Space the other accounts are in when the first Space is made.
spaces-first-name = Личное
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Пространство { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Нет аккаунтов
        [one] { $n } аккаунт
        [few] { $n } аккаунта
        [many] { $n } аккаунтов
       *[other] { $n } аккаунта
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Работа
spaces-sample-side = Свой проект
palette-deliver-sample = Доставить пример письма

## New Space and Edit Space

spaces-new-title = Новое пространство
spaces-edit-title = Изменить пространство
spaces-name-placeholder = Название
spaces-icon = Значок
spaces-color = Цвет
spaces-accounts = Аккаунты
spaces-accounts-note = Отмеченные аккаунты переместятся сюда из своего пространства.
spaces-create = Создать
spaces-save = Сохранить

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Сделайте пространство { $name } своим.
spaces-empty-list = В этом пространстве пока нет аккаунтов.
spaces-empty-sidebar = Пока нет аккаунтов
spaces-empty-line = У пространства свои входящие, поиск и меню «От», отдельно от других ваших пространств. Добавьте аккаунт или переместите сюда один из имеющихся.
spaces-empty-add = Добавить аккаунт
spaces-empty-move-heading = Или переместите сюда
spaces-empty-move = Переместить сюда
spaces-empty-move-a11y = Переместить { $address } в { $space }
spaces-empty-show-all = Показать все ({ $n })
spaces-empty-keys = Переключайте пространства клавишами { $first }–{ $last }

## A Space's right-click menu

spaces-menu-rename = Переименовать…
spaces-menu-icon = Значок
spaces-menu-color = Цвет
spaces-menu-mute = Отключить уведомления
spaces-menu-unmute = Включить уведомления
spaces-menu-badge-hide = Скрыть с наклейки
spaces-menu-badge-show = Показывать на наклейке
spaces-menu-delete = Удалить пространство…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, непрочитанных: { $n }
        [few] { $name }, непрочитанных: { $n }
        [many] { $name }, непрочитанных: { $n }
       *[other] { $name }, непрочитанных: { $n }
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, непрочитанных: { $n }, без звука
        [few] { $name }, непрочитанных: { $n }, без звука
        [many] { $name }, непрочитанных: { $n }, без звука
       *[other] { $name }, непрочитанных: { $n }, без звука
    }
# The handle a row is dragged by.
spaces-reorder = Изменить порядок
spaces-color-none = Без цвета
spaces-color-red = Красный
spaces-color-orange = Оранжевый
spaces-color-yellow = Жёлтый
spaces-color-green = Зелёный
spaces-color-mint = Мятный
spaces-color-teal = Бирюзовый
spaces-color-blue = Синий
spaces-color-purple = Фиолетовый
spaces-color-pink = Розовый
spaces-color-gray = Серый
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Буква
spaces-icon-house = Дом
spaces-icon-briefcase = Портфель
spaces-icon-user = Человек
spaces-icon-users = Люди
spaces-icon-heart = Сердце
spaces-icon-star = Звезда
spaces-icon-rocket = Ракета
spaces-icon-code = Код
spaces-icon-book-open = Книга
spaces-icon-sparkles = Искры
spaces-icon-layers = Слои
spaces-icon-zap = Молния
spaces-icon-mail = Почта
spaces-icon-palette = Палитра

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Удалить «{ $name }»?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Его аккаунты перейдут в «{ $first }». Почта не удаляется.
spaces-delete-confirm = Удалить пространство

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Перейти в пространство «{ $name }»
shortcuts-action-next-space = Следующее пространство
shortcuts-action-prev-space = Предыдущее пространство
shortcuts-fixed-go-space = Перейти в пространство

## Settings › Spaces

settings-tab-spaces = Пространства
# Before there are Spaces: what they are, under the page's title.
settings-spaces-lede = Разделите работу и личное: пространство объединяет ваши аккаунты, а боковая панель показывает по одному.
settings-spaces-point-inbox = Свои входящие
settings-spaces-point-inbox-detail = Боковая панель, «Все входящие», поиск и меню «От» показывают только аккаунты пространства.
settings-spaces-point-switch = Мгновенное переключение
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-point-switch-detail = Внизу боковой панели, клавишами от { $first } до { $last } или смахиванием двумя пальцами.
settings-spaces-point-mute = Тихо, когда без звука
settings-spaces-point-mute-detail = Пространство без звука не отправляет уведомлений и не показывает наклейку, только серую точку.
# Beside New Space.
settings-spaces-new-note = Выберите его аккаунты при создании. Остальные останутся как есть.
# With Spaces: beside the switcher at the top of the page. { $first } and { $last } as above.
settings-spaces-intro-short = У каждого пространства свои входящие, поиск и меню «От». Переключайтесь внизу боковой панели, клавишами от { $first } до { $last } или смахиванием двумя пальцами.
settings-spaces-switcher = Показывать переключатель пространств
settings-spaces-switcher-detail = Виден внизу боковой панели, даже пока вы не создали пространство.
# The same setting while there are Spaces: then the switcher always shows.
settings-spaces-switcher-detail-on = Если есть хотя бы одно пространство, он виден всегда. Если выключено, он скрыт, пока пространств нет.
settings-spaces-count =
    { $n ->
        [0] Нет аккаунтов
        [one] { $n } аккаунт
        [few] { $n } аккаунта
        [many] { $n } аккаунтов
       *[other] { $n } аккаунта
    }
settings-spaces-muted = Без звука
settings-spaces-off-badge = Не на наклейке
settings-spaces-empty = Перетащите аккаунты сюда.

## An account's page in Settings › Accounts

settings-account-space = Пространство
settings-account-space-detail = Почта аккаунта видна, только пока открыто это пространство.
