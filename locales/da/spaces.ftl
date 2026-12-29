# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Nyt område
# Before there are Spaces: the switcher's one item, standing for every account (its tooltip,
# then what screen readers say), and the one row of its right-click menu.
spaces-home = Hjem
spaces-home-a11y = Hjem, alle konti
spaces-hide-switcher = Skjul områdevælgeren
# The name of the Space the other accounts are in when the first Space is made.
spaces-first-name = Privat
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Område { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Ingen konti
        [one] { $n } konto
       *[other] { $n } konti
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Arbejde
spaces-sample-side = Sideprojekt
palette-deliver-sample = Lever eksempelpost

## New Space and Edit Space

spaces-new-title = Nyt område
spaces-edit-title = Rediger område
spaces-name-placeholder = Navn
spaces-icon = Symbol
spaces-color = Farve
spaces-accounts = Konti
spaces-accounts-note = Markerede konti flyttes hertil fra deres område.
spaces-create = Opret
spaces-save = Gem

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Gør { $name } til dit.
spaces-empty-list = Ingen konti i dette område endnu.
spaces-empty-sidebar = Ingen konti endnu
spaces-empty-line = Et område har sin egen indbakke, søgning og Fra-menu, adskilt fra dine andre områder. Tilføj en konto, eller flyt en hertil.
spaces-empty-add = Tilføj en konto
spaces-empty-move-heading = Eller flyt en hertil
spaces-empty-move = Flyt hertil
spaces-empty-move-a11y = Flyt { $address } til { $space }
spaces-empty-show-all = Vis alle { $n }
spaces-empty-keys = Skift område med { $first } til { $last }

## A Space's right-click menu

spaces-menu-rename = Omdøb…
spaces-menu-icon = Symbol
spaces-menu-color = Farve
spaces-menu-mute = Slå notifikationer fra
spaces-menu-unmute = Slå notifikationer til
spaces-menu-badge-hide = Skjul fra kendetegn
spaces-menu-badge-show = Vis i kendetegn
spaces-menu-delete = Slet område…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, { $n } ulæst
       *[other] { $name }, { $n } ulæste
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, { $n } ulæst, lydløs
       *[other] { $name }, { $n } ulæste, lydløs
    }
# The handle a row is dragged by.
spaces-reorder = Omarranger
spaces-color-none = Ingen farve
spaces-color-red = Rød
spaces-color-orange = Orange
spaces-color-yellow = Gul
spaces-color-green = Grøn
spaces-color-mint = Mint
spaces-color-teal = Blågrøn
spaces-color-blue = Blå
spaces-color-purple = Lilla
spaces-color-pink = Lyserød
spaces-color-gray = Grå
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Bogstav
spaces-icon-house = Hus
spaces-icon-briefcase = Mappe
spaces-icon-user = Person
spaces-icon-users = Personer
spaces-icon-heart = Hjerte
spaces-icon-star = Stjerne
spaces-icon-rocket = Raket
spaces-icon-code = Kode
spaces-icon-book-open = Bog
spaces-icon-sparkles = Gnister
spaces-icon-layers = Lag
spaces-icon-zap = Lyn
spaces-icon-mail = Mail
spaces-icon-palette = Palet

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Slet “{ $name }”?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Dets konti flyttes til { $first }. Ingen mail slettes.
spaces-delete-confirm = Slet område

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Gå til område { $name }
shortcuts-action-next-space = Næste område
shortcuts-action-prev-space = Forrige område
shortcuts-fixed-go-space = Gå til et område

## Settings › Spaces

settings-tab-spaces = Områder
# Before there are Spaces: what they are, under the page's title.
settings-spaces-lede = Hold arbejde og privatliv adskilt: Et område samler dine konti, og indholdsoversigten viser ét ad gangen.
settings-spaces-point-inbox = Sin egen indbakke
settings-spaces-point-inbox-detail = Indholdsoversigten, Alle indbakker, søgning og menuen Fra viser kun områdets konti.
settings-spaces-point-switch = Skift på et øjeblik
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-point-switch-detail = Nederst i indholdsoversigten, med { $first } til { $last } eller ved at stryge med to fingre.
settings-spaces-point-mute = Stille, når det er lydløst
settings-spaces-point-mute-detail = Et lydløst område sender ingen notifikationer og viser intet kendetegn, kun en grå prik.
# Beside New Space.
settings-spaces-new-note = Vælg dets konti, når du opretter det. Resten bliver, hvor de er.
# With Spaces: beside the switcher at the top of the page. { $first } and { $last } as above.
settings-spaces-intro-short = Hvert område har sin egen indbakke, søgning og Fra-menu. Skift nederst i indholdsoversigten, med { $first } til { $last } eller ved at stryge med to fingre.
settings-spaces-switcher = Vis områdevælgeren
settings-spaces-switcher-detail = Vises nederst i indholdsoversigten, også før du opretter et område.
# The same setting while there are Spaces: then the switcher always shows.
settings-spaces-switcher-detail-on = Når du har et område, vises den altid. Når den er slået fra, skjules den, så længe der ikke er nogen.
settings-spaces-count =
    { $n ->
        [0] Ingen konti
        [one] { $n } konto
       *[other] { $n } konti
    }
settings-spaces-muted = Lydløs
settings-spaces-off-badge = Ikke i kendetegn
settings-spaces-empty = Træk konti hertil.

## An account's page in Settings › Accounts

settings-account-space = Område
settings-account-space-detail = Kontoens mail vises kun, mens dette område er åbent.
