# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Новий простір
# Before there are Spaces: the switcher's one item, standing for every account (its tooltip,
# then what screen readers say), and the one row of its right-click menu.
spaces-home = Головна
spaces-home-a11y = Головна, усі облікові записи
spaces-hide-switcher = Сховати перемикач просторів
# The name of the Space the other accounts are in when the first Space is made.
spaces-first-name = Особисте
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Простір { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Немає облікових записів
        [one] { $n } обліковий запис
        [few] { $n } облікові записи
        [many] { $n } облікових записів
       *[other] { $n } облікового запису
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Робота
spaces-sample-side = Власний проєкт
palette-deliver-sample = Доставити приклад листа

## New Space and Edit Space

spaces-new-title = Новий простір
spaces-edit-title = Змінити простір
spaces-name-placeholder = Назва
spaces-icon = Іконка
spaces-color = Колір
spaces-accounts = Облікові записи
spaces-accounts-note = Позначені облікові записи переходять сюди зі свого простору.
spaces-create = Створити
spaces-save = Зберегти

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Зробіть простір { $name } своїм.
spaces-empty-list = У цьому просторі ще немає облікових записів.
spaces-empty-sidebar = Ще немає облікових записів
spaces-empty-line = Простір має власні вхідні, пошук і меню «Від», окремо від інших ваших просторів. Додайте обліковий запис або перемістіть сюди наявний.
spaces-empty-add = Додати обліковий запис
spaces-empty-move-heading = Або перемістіть сюди
spaces-empty-move = Перемістити сюди
spaces-empty-move-a11y = Перемістити { $address } до { $space }
spaces-empty-show-all = Показати всі ({ $n })
spaces-empty-keys = Перемикайте простори клавішами { $first }–{ $last }

## A Space's right-click menu

spaces-menu-rename = Перейменувати…
spaces-menu-icon = Іконка
spaces-menu-color = Колір
spaces-menu-mute = Вимкнути сповіщення
spaces-menu-unmute = Увімкнути сповіщення
spaces-menu-badge-hide = Сховати зі значка
spaces-menu-badge-show = Показувати на значку
spaces-menu-delete = Видалити простір…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, непрочитаних: { $n }
        [few] { $name }, непрочитаних: { $n }
        [many] { $name }, непрочитаних: { $n }
       *[other] { $name }, непрочитаних: { $n }
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, непрочитаних: { $n }, без звуку
        [few] { $name }, непрочитаних: { $n }, без звуку
        [many] { $name }, непрочитаних: { $n }, без звуку
       *[other] { $name }, непрочитаних: { $n }, без звуку
    }
# The handle a row is dragged by.
spaces-reorder = Змінити порядок
spaces-color-none = Без кольору
spaces-color-red = Червоний
spaces-color-orange = Помаранчевий
spaces-color-yellow = Жовтий
spaces-color-green = Зелений
spaces-color-mint = М’ятний
spaces-color-teal = Бірюзовий
spaces-color-blue = Синій
spaces-color-purple = Фіолетовий
spaces-color-pink = Рожевий
spaces-color-gray = Сірий
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Літера
spaces-icon-house = Дім
spaces-icon-briefcase = Портфель
spaces-icon-user = Людина
spaces-icon-users = Люди
spaces-icon-heart = Серце
spaces-icon-star = Зірка
spaces-icon-rocket = Ракета
spaces-icon-code = Код
spaces-icon-book-open = Книга
spaces-icon-sparkles = Іскри
spaces-icon-layers = Шари
spaces-icon-zap = Блискавка
spaces-icon-mail = Пошта
spaces-icon-palette = Палітра

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Видалити «{ $name }»?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Його облікові записи перейдуть до «{ $first }». Пошта не видаляється.
spaces-delete-confirm = Видалити простір

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Перейти до простору «{ $name }»
shortcuts-action-next-space = Наступний простір
shortcuts-action-prev-space = Попередній простір
shortcuts-fixed-go-space = Перейти до простору

## Settings › Spaces

settings-tab-spaces = Простори
# Before there are Spaces: what they are, under the page's title.
settings-spaces-lede = Розділіть роботу й особисте: простір групує ваші облікові записи, а бічна панель показує по одному.
settings-spaces-point-inbox = Власні вхідні
settings-spaces-point-inbox-detail = Бічна панель, «Усі вхідні», пошук і меню «Від» показують лише облікові записи простору.
settings-spaces-point-switch = Миттєве перемикання
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-point-switch-detail = Внизу бічної панелі, клавішами від { $first } до { $last } або жестом двома пальцями.
settings-spaces-point-mute = Тихо, коли без звуку
settings-spaces-point-mute-detail = Простір без звуку не надсилає сповіщень і не показує значка, лише сіру крапку.
# Beside New Space.
settings-spaces-new-note = Виберіть його облікові записи під час створення. Решта залишаться як є.
# With Spaces: beside the switcher at the top of the page. { $first } and { $last } as above.
settings-spaces-intro-short = Кожен простір має власні вхідні, пошук і меню «Від». Перемикайтеся внизу бічної панелі, клавішами від { $first } до { $last } або жестом двома пальцями.
settings-spaces-switcher = Показувати перемикач просторів
settings-spaces-switcher-detail = Видно внизу бічної панелі, навіть поки ви не створили простір.
# The same setting while there are Spaces: then the switcher always shows.
settings-spaces-switcher-detail-on = Якщо є хоча б один простір, він видний завжди. Якщо вимкнено, він прихований, поки просторів немає.
settings-spaces-count =
    { $n ->
        [0] Немає облікових записів
        [one] { $n } обліковий запис
        [few] { $n } облікові записи
        [many] { $n } облікових записів
       *[other] { $n } облікового запису
    }
settings-spaces-muted = Без звуку
settings-spaces-off-badge = Не на значку
settings-spaces-empty = Перетягніть облікові записи сюди.

## An account's page in Settings › Accounts

settings-account-space = Простір
settings-account-space-detail = Пошта облікового запису видна, лише поки відкрито цей простір.
