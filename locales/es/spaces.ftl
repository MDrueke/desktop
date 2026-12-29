# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Nuevo espacio
# Before there are Spaces: the switcher's one item, standing for every account (its tooltip,
# then what screen readers say), and the one row of its right-click menu.
spaces-home = Inicio
spaces-home-a11y = Inicio, todas las cuentas
spaces-hide-switcher = Ocultar el selector de espacios
# The name of the Space the other accounts are in when the first Space is made.
spaces-first-name = Personal
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Espacio { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Sin cuentas
        [one] { $n } cuenta
       *[other] { $n } cuentas
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Trabajo
spaces-sample-side = Proyecto paralelo
palette-deliver-sample = Entregar correo de ejemplo

## New Space and Edit Space

spaces-new-title = Nuevo espacio
spaces-edit-title = Editar espacio
spaces-name-placeholder = Nombre
spaces-icon = Icono
spaces-color = Color
spaces-accounts = Cuentas
spaces-accounts-note = Las cuentas marcadas se mueven aquí desde su espacio.
spaces-create = Crear
spaces-save = Guardar

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Haz tuyo { $name }.
spaces-empty-list = Aún no hay cuentas en este espacio.
spaces-empty-sidebar = Aún no hay cuentas
spaces-empty-line = Un espacio tiene su propia bandeja de entrada, búsqueda y menú De, aparte de tus otros espacios. Añade una cuenta o trae una aquí.
spaces-empty-add = Añadir una cuenta
spaces-empty-move-heading = O trae una aquí
spaces-empty-move = Mover aquí
spaces-empty-move-a11y = Mover { $address } a { $space }
spaces-empty-show-all = Mostrar las { $n }
spaces-empty-keys = Cambia de espacio con { $first } a { $last }

## A Space's right-click menu

spaces-menu-rename = Renombrar…
spaces-menu-icon = Icono
spaces-menu-color = Color
spaces-menu-mute = Silenciar notificaciones
spaces-menu-unmute = Activar notificaciones
spaces-menu-badge-hide = Ocultar del globo
spaces-menu-badge-show = Mostrar en el globo
spaces-menu-delete = Eliminar espacio…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, { $n } sin leer
       *[other] { $name }, { $n } sin leer
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, { $n } sin leer, silenciado
       *[other] { $name }, { $n } sin leer, silenciado
    }
# The handle a row is dragged by.
spaces-reorder = Reordenar
spaces-color-none = Sin color
spaces-color-red = Rojo
spaces-color-orange = Naranja
spaces-color-yellow = Amarillo
spaces-color-green = Verde
spaces-color-mint = Menta
spaces-color-teal = Verde azulado
spaces-color-blue = Azul
spaces-color-purple = Morado
spaces-color-pink = Rosa
spaces-color-gray = Gris
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Letra
spaces-icon-house = Casa
spaces-icon-briefcase = Maletín
spaces-icon-user = Persona
spaces-icon-users = Personas
spaces-icon-heart = Corazón
spaces-icon-star = Estrella
spaces-icon-rocket = Cohete
spaces-icon-code = Código
spaces-icon-book-open = Libro
spaces-icon-sparkles = Destellos
spaces-icon-layers = Capas
spaces-icon-zap = Rayo
spaces-icon-mail = Correo
spaces-icon-palette = Paleta

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = ¿Eliminar «{ $name }»?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Sus cuentas pasan a { $first }. No se elimina ningún correo.
spaces-delete-confirm = Eliminar espacio

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Ir al espacio { $name }
shortcuts-action-next-space = Espacio siguiente
shortcuts-action-prev-space = Espacio anterior
shortcuts-fixed-go-space = Ir a un espacio

## Settings › Spaces

settings-tab-spaces = Espacios
# Before there are Spaces: what they are, under the page's title.
settings-spaces-lede = Separa el trabajo y la vida personal: un espacio agrupa tus cuentas y la barra lateral muestra uno cada vez.
settings-spaces-point-inbox = Su propia bandeja de entrada
settings-spaces-point-inbox-detail = La barra lateral, Todas las bandejas, la búsqueda y el menú De muestran solo las cuentas del espacio.
settings-spaces-point-switch = Cambia al instante
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-point-switch-detail = Desde la parte inferior de la barra lateral, con { $first } a { $last } o deslizando dos dedos.
settings-spaces-point-mute = En calma al silenciarlo
settings-spaces-point-mute-detail = Un espacio silenciado no envía notificaciones ni muestra globo, solo un punto gris.
# Beside New Space.
settings-spaces-new-note = Elige sus cuentas al crearlo. Las demás se quedan como están.
# With Spaces: beside the switcher at the top of the page. { $first } and { $last } as above.
settings-spaces-intro-short = Cada espacio tiene su propia bandeja de entrada, búsqueda y menú De. Cambia desde la parte inferior de la barra lateral, con { $first } a { $last } o deslizando dos dedos.
settings-spaces-switcher = Mostrar el selector de espacios
settings-spaces-switcher-detail = Aparece en la parte inferior de la barra lateral, incluso antes de crear un espacio.
# The same setting while there are Spaces: then the switcher always shows.
settings-spaces-switcher-detail-on = Con uno o más espacios siempre se muestra. Desactivado, se oculta mientras no haya ninguno.
settings-spaces-count =
    { $n ->
        [0] Sin cuentas
        [one] { $n } cuenta
       *[other] { $n } cuentas
    }
settings-spaces-muted = Silenciado
settings-spaces-off-badge = Fuera del globo
settings-spaces-empty = Arrastra cuentas aquí.

## An account's page in Settings › Accounts

settings-account-space = Espacio
settings-account-space-detail = Su correo solo se muestra mientras este espacio está abierto.
