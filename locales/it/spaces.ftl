# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Nuovo spazio
# Before there are Spaces: the switcher's one item, standing for every account (its tooltip,
# then what screen readers say), and the one row of its right-click menu.
spaces-home = Home
spaces-home-a11y = Home, tutti gli account
spaces-hide-switcher = Nascondi il selettore degli spazi
# The name of the Space the other accounts are in when the first Space is made.
spaces-first-name = Personale
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Spazio { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Nessun account
        [one] { $n } account
       *[other] { $n } account
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Lavoro
spaces-sample-side = Progetto parallelo
palette-deliver-sample = Recapita posta di esempio

## New Space and Edit Space

spaces-new-title = Nuovo spazio
spaces-edit-title = Modifica spazio
spaces-name-placeholder = Nome
spaces-icon = Icona
spaces-color = Colore
spaces-accounts = Account
spaces-accounts-note = Gli account selezionati si spostano qui dal loro spazio.
spaces-create = Crea
spaces-save = Salva

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Rendi { $name } tuo.
spaces-empty-list = Ancora nessun account in questo spazio.
spaces-empty-sidebar = Ancora nessun account
spaces-empty-line = Uno spazio ha la sua posta in arrivo, la sua ricerca e il suo menu Da, separati dagli altri spazi. Aggiungi un account o spostane qui uno.
spaces-empty-add = Aggiungi un account
spaces-empty-move-heading = Oppure spostane qui uno
spaces-empty-move = Sposta qui
spaces-empty-move-a11y = Sposta { $address } in { $space }
spaces-empty-show-all = Mostra tutti e { $n }
spaces-empty-keys = Cambia spazio con { $first } – { $last }

## A Space's right-click menu

spaces-menu-rename = Rinomina…
spaces-menu-icon = Icona
spaces-menu-color = Colore
spaces-menu-mute = Silenzia le notifiche
spaces-menu-unmute = Riattiva le notifiche
spaces-menu-badge-hide = Nascondi dal badge
spaces-menu-badge-show = Mostra nel badge
spaces-menu-delete = Elimina spazio…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, { $n } da leggere
       *[other] { $name }, { $n } da leggere
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, { $n } da leggere, silenziato
       *[other] { $name }, { $n } da leggere, silenziato
    }
# The handle a row is dragged by.
spaces-reorder = Riordina
spaces-color-none = Nessun colore
spaces-color-red = Rosso
spaces-color-orange = Arancione
spaces-color-yellow = Giallo
spaces-color-green = Verde
spaces-color-mint = Menta
spaces-color-teal = Verde acqua
spaces-color-blue = Blu
spaces-color-purple = Viola
spaces-color-pink = Rosa
spaces-color-gray = Grigio
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Lettera
spaces-icon-house = Casa
spaces-icon-briefcase = Valigetta
spaces-icon-user = Persona
spaces-icon-users = Persone
spaces-icon-heart = Cuore
spaces-icon-star = Stella
spaces-icon-rocket = Razzo
spaces-icon-code = Codice
spaces-icon-book-open = Libro
spaces-icon-sparkles = Scintille
spaces-icon-layers = Livelli
spaces-icon-zap = Fulmine
spaces-icon-mail = Posta
spaces-icon-palette = Tavolozza

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Eliminare «{ $name }»?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = I suoi account passano a { $first }. Nessun messaggio viene eliminato.
spaces-delete-confirm = Elimina spazio

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Vai allo spazio { $name }
shortcuts-action-next-space = Spazio successivo
shortcuts-action-prev-space = Spazio precedente
shortcuts-fixed-go-space = Vai a uno spazio

## Settings › Spaces

settings-tab-spaces = Spazi
# Before there are Spaces: what they are, under the page's title.
settings-spaces-lede = Tieni separati lavoro e vita privata: uno spazio raggruppa i tuoi account e la barra laterale ne mostra uno alla volta.
settings-spaces-point-inbox = La sua posta in arrivo
settings-spaces-point-inbox-detail = La barra laterale, Tutta la posta in arrivo, la ricerca e il menu Da mostrano solo gli account dello spazio.
settings-spaces-point-switch = Cambia in un attimo
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-point-switch-detail = Dal fondo della barra laterale, con i tasti da { $first } a { $last } o scorrendo con due dita.
settings-spaces-point-mute = Tranquillo se silenziato
settings-spaces-point-mute-detail = Uno spazio silenziato non invia notifiche e non mostra badge, solo un pallino grigio.
# Beside New Space.
settings-spaces-new-note = Scegli i suoi account quando lo crei. Gli altri restano come sono.
# With Spaces: beside the switcher at the top of the page. { $first } and { $last } as above.
settings-spaces-intro-short = Ogni spazio ha la sua posta in arrivo, la sua ricerca e il suo menu Da. Cambia dal fondo della barra laterale, con i tasti da { $first } a { $last } o scorrendo con due dita.
settings-spaces-switcher = Mostra il selettore degli spazi
settings-spaces-switcher-detail = Appare in fondo alla barra laterale, anche prima di creare uno spazio.
# The same setting while there are Spaces: then the switcher always shows.
settings-spaces-switcher-detail-on = Con uno o più spazi appare sempre. Se disattivato, si nasconde finché non ce ne sono.
settings-spaces-count =
    { $n ->
        [0] Nessun account
        [one] { $n } account
       *[other] { $n } account
    }
settings-spaces-muted = Silenziato
settings-spaces-off-badge = Fuori dal badge
settings-spaces-empty = Trascina qui gli account.

## An account's page in Settings › Accounts

settings-account-space = Spazio
settings-account-space-detail = La sua posta appare solo mentre questo spazio è aperto.
