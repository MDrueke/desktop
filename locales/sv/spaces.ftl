# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Nytt område
# Before there are Spaces: the switcher's one item, standing for every account (its tooltip,
# then what screen readers say), and the one row of its right-click menu.
spaces-home = Hem
spaces-home-a11y = Hem, alla konton
spaces-hide-switcher = Dölj områdesväljaren
# The name of the Space the other accounts are in when the first Space is made.
spaces-first-name = Privat
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Område { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Inga konton
        [one] { $n } konto
       *[other] { $n } konton
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Jobb
spaces-sample-side = Sidoprojekt
palette-deliver-sample = Leverera exempelpost

## New Space and Edit Space

spaces-new-title = Nytt område
spaces-edit-title = Redigera område
spaces-name-placeholder = Namn
spaces-icon = Symbol
spaces-color = Färg
spaces-accounts = Konton
spaces-accounts-note = Markerade konton flyttas hit från sitt område.
spaces-create = Skapa
spaces-save = Spara

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Gör { $name } till ditt.
spaces-empty-list = Inga konton i det här området än.
spaces-empty-sidebar = Inga konton än
spaces-empty-line = Ett område har en egen inkorg, sökning och Från-meny, skild från dina andra områden. Lägg till ett konto eller flytta hit ett.
spaces-empty-add = Lägg till ett konto
spaces-empty-move-heading = Eller flytta hit ett
spaces-empty-move = Flytta hit
spaces-empty-move-a11y = Flytta { $address } till { $space }
spaces-empty-show-all = Visa alla { $n }
spaces-empty-keys = Byt område med { $first } till { $last }

## A Space's right-click menu

spaces-menu-rename = Byt namn…
spaces-menu-icon = Symbol
spaces-menu-color = Färg
spaces-menu-mute = Stäng av notiser
spaces-menu-unmute = Slå på notiser
spaces-menu-badge-hide = Dölj från märket
spaces-menu-badge-show = Visa i märket
spaces-menu-delete = Radera område…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, { $n } oläst
       *[other] { $name }, { $n } olästa
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, { $n } oläst, tystat
       *[other] { $name }, { $n } olästa, tystat
    }
# The handle a row is dragged by.
spaces-reorder = Ändra ordning
spaces-color-none = Ingen färg
spaces-color-red = Röd
spaces-color-orange = Orange
spaces-color-yellow = Gul
spaces-color-green = Grön
spaces-color-mint = Mint
spaces-color-teal = Blågrön
spaces-color-blue = Blå
spaces-color-purple = Lila
spaces-color-pink = Rosa
spaces-color-gray = Grå
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Bokstav
spaces-icon-house = Hus
spaces-icon-briefcase = Portfölj
spaces-icon-user = Person
spaces-icon-users = Personer
spaces-icon-heart = Hjärta
spaces-icon-star = Stjärna
spaces-icon-rocket = Raket
spaces-icon-code = Kod
spaces-icon-book-open = Bok
spaces-icon-sparkles = Gnistor
spaces-icon-layers = Lager
spaces-icon-zap = Blixt
spaces-icon-mail = E-post
spaces-icon-palette = Palett

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Radera ”{ $name }”?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Dess konton flyttas till { $first }. Ingen e-post raderas.
spaces-delete-confirm = Radera område

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Gå till område { $name }
shortcuts-action-next-space = Nästa område
shortcuts-action-prev-space = Föregående område
shortcuts-fixed-go-space = Gå till ett område

## Settings › Spaces

settings-tab-spaces = Områden
# Before there are Spaces: what they are, under the page's title.
settings-spaces-lede = Håll isär jobb och privatliv: ett område samlar dina konton, och sidofältet visar ett i taget.
settings-spaces-point-inbox = En egen inkorg
settings-spaces-point-inbox-detail = Sidofältet, Alla inkorgar, sökning och menyn Från visar bara områdets konton.
settings-spaces-point-switch = Byt på ett ögonblick
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-point-switch-detail = Längst ned i sidofältet, med { $first } till { $last } eller genom att svepa med två fingrar.
settings-spaces-point-mute = Tyst när det är tystat
settings-spaces-point-mute-detail = Ett tystat område skickar inga notiser och visar inget märke, bara en grå prick.
# Beside New Space.
settings-spaces-new-note = Välj dess konton när du skapar det. Resten stannar där de är.
# With Spaces: beside the switcher at the top of the page. { $first } and { $last } as above.
settings-spaces-intro-short = Varje område har en egen inkorg, sökning och Från-meny. Byt längst ned i sidofältet, med { $first } till { $last } eller genom att svepa med två fingrar.
settings-spaces-switcher = Visa områdesväljaren
settings-spaces-switcher-detail = Visas längst ned i sidofältet, redan innan du skapar ett område.
# The same setting while there are Spaces: then the switcher always shows.
settings-spaces-switcher-detail-on = Med ett eller fler områden visas den alltid. Avstängd döljs den så länge det inte finns några.
settings-spaces-count =
    { $n ->
        [0] Inga konton
        [one] { $n } konto
       *[other] { $n } konton
    }
settings-spaces-muted = Tystat
settings-spaces-off-badge = Inte i märket
settings-spaces-empty = Dra konton hit.

## An account's page in Settings › Accounts

settings-account-space = Område
settings-account-space-detail = Kontots e-post visas bara medan det här området är öppet.
