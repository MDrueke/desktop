# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Nytt område
# Before there are Spaces: the switcher's one item, standing for every account (its tooltip,
# then what screen readers say), and the one row of its right-click menu.
spaces-home = Hjem
spaces-home-a11y = Hjem, alle kontoer
spaces-hide-switcher = Skjul områdeveksleren
# The name of the Space the other accounts are in when the first Space is made.
spaces-first-name = Privat
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Område { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Ingen kontoer
        [one] { $n } konto
       *[other] { $n } kontoer
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Jobb
spaces-sample-side = Sideprosjekt
palette-deliver-sample = Lever eksempelpost

## New Space and Edit Space

spaces-new-title = Nytt område
spaces-edit-title = Rediger område
spaces-name-placeholder = Navn
spaces-icon = Symbol
spaces-color = Farge
spaces-accounts = Kontoer
spaces-accounts-note = Avkryssede kontoer flyttes hit fra området sitt.
spaces-create = Opprett
spaces-save = Lagre

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Gjør { $name } til ditt.
spaces-empty-list = Ingen kontoer i dette området ennå.
spaces-empty-sidebar = Ingen kontoer ennå
spaces-empty-line = Et område har sin egen innboks, søk og Fra-meny, atskilt fra de andre områdene dine. Legg til en konto, eller flytt en hit.
spaces-empty-add = Legg til en konto
spaces-empty-move-heading = Eller flytt en hit
spaces-empty-move = Flytt hit
spaces-empty-move-a11y = Flytt { $address } til { $space }
spaces-empty-show-all = Vis alle { $n }
spaces-empty-keys = Bytt område med { $first } til { $last }

## A Space's right-click menu

spaces-menu-rename = Gi nytt navn…
spaces-menu-icon = Symbol
spaces-menu-color = Farge
spaces-menu-mute = Slå av varsler
spaces-menu-unmute = Slå på varsler
spaces-menu-badge-hide = Skjul fra merket
spaces-menu-badge-show = Vis i merket
spaces-menu-delete = Slett område…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, { $n } ulest
       *[other] { $name }, { $n } uleste
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, { $n } ulest, dempet
       *[other] { $name }, { $n } uleste, dempet
    }
# The handle a row is dragged by.
spaces-reorder = Endre rekkefølge
spaces-color-none = Ingen farge
spaces-color-red = Rød
spaces-color-orange = Oransje
spaces-color-yellow = Gul
spaces-color-green = Grønn
spaces-color-mint = Mint
spaces-color-teal = Blågrønn
spaces-color-blue = Blå
spaces-color-purple = Lilla
spaces-color-pink = Rosa
spaces-color-gray = Grå
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Bokstav
spaces-icon-house = Hus
spaces-icon-briefcase = Koffert
spaces-icon-user = Person
spaces-icon-users = Personer
spaces-icon-heart = Hjerte
spaces-icon-star = Stjerne
spaces-icon-rocket = Rakett
spaces-icon-code = Kode
spaces-icon-book-open = Bok
spaces-icon-sparkles = Gnister
spaces-icon-layers = Lag
spaces-icon-zap = Lyn
spaces-icon-mail = E-post
spaces-icon-palette = Palett

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Vil du slette «{ $name }»?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Kontoene flyttes til { $first }. Ingen e-post slettes.
spaces-delete-confirm = Slett område

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Gå til område { $name }
shortcuts-action-next-space = Neste område
shortcuts-action-prev-space = Forrige område
shortcuts-fixed-go-space = Gå til et område

## Settings › Spaces

settings-tab-spaces = Områder
# Before there are Spaces: what they are, under the page's title.
settings-spaces-lede = Hold jobb og privatliv atskilt: Et område samler kontoene dine, og sidepanelet viser ett om gangen.
settings-spaces-point-inbox = Sin egen innboks
settings-spaces-point-inbox-detail = Sidepanelet, Alle innbokser, søk og Fra-menyen viser bare områdets kontoer.
settings-spaces-point-switch = Bytt på et øyeblikk
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-point-switch-detail = Nederst i sidepanelet, med { $first } til { $last } eller ved å sveipe med to fingre.
settings-spaces-point-mute = Stille når det er dempet
settings-spaces-point-mute-detail = Et dempet område sender ingen varsler og viser ikke noe merke, bare en grå prikk.
# Beside New Space.
settings-spaces-new-note = Velg kontoene når du oppretter det. Resten blir som de er.
# With Spaces: beside the switcher at the top of the page. { $first } and { $last } as above.
settings-spaces-intro-short = Hvert område har sin egen innboks, søk og Fra-meny. Bytt nederst i sidepanelet, med { $first } til { $last } eller ved å sveipe med to fingre.
settings-spaces-switcher = Vis områdeveksleren
settings-spaces-switcher-detail = Vises nederst i sidepanelet, også før du oppretter et område.
# The same setting while there are Spaces: then the switcher always shows.
settings-spaces-switcher-detail-on = Med ett eller flere områder vises den alltid. Når den er av, skjules den så lenge det ikke finnes noen.
settings-spaces-count =
    { $n ->
        [0] Ingen kontoer
        [one] { $n } konto
       *[other] { $n } kontoer
    }
settings-spaces-muted = Dempet
settings-spaces-off-badge = Ikke i merket
settings-spaces-empty = Dra kontoer hit.

## An account's page in Settings › Accounts

settings-account-space = Område
settings-account-space-detail = E-posten vises bare mens dette området er åpent.
