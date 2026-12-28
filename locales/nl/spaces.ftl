# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Nieuwe ruimte
# Before there are Spaces: the switcher's one item, standing for every account (its tooltip,
# then what screen readers say), and the one row of its right-click menu.
spaces-home = Start
spaces-home-a11y = Start, alle accounts
spaces-hide-switcher = Verberg de ruimtewisselaar
# The name of the Space the other accounts are in when the first Space is made.
spaces-first-name = Persoonlijk
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Ruimte { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Geen accounts
        [one] { $n } account
       *[other] { $n } accounts
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Werk
spaces-sample-side = Zijproject
palette-deliver-sample = Voorbeeldmail bezorgen

## New Space and Edit Space

spaces-new-title = Nieuwe ruimte
spaces-edit-title = Wijzig ruimte
spaces-name-placeholder = Naam
spaces-icon = Symbool
spaces-color = Kleur
spaces-accounts = Accounts
spaces-accounts-note = Aangevinkte accounts verhuizen hierheen vanuit hun ruimte.
spaces-create = Maak aan
spaces-save = Bewaar

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Maak { $name } helemaal van jou.
spaces-empty-list = Nog geen accounts in deze ruimte.
spaces-empty-sidebar = Nog geen accounts
spaces-empty-line = Een ruimte heeft een eigen inbox, zoekfunctie en Van-menu, los van je andere ruimtes. Voeg een account toe of verplaats er een hierheen.
spaces-empty-add = Account toevoegen
spaces-empty-move-heading = Of verplaats er een hierheen
spaces-empty-move = Hierheen verplaatsen
spaces-empty-move-a11y = { $address } naar { $space } verplaatsen
spaces-empty-show-all = Alle { $n } tonen
spaces-empty-keys = Wissel van ruimte met { $first } tot { $last }

## A Space's right-click menu

spaces-menu-rename = Wijzig naam…
spaces-menu-icon = Symbool
spaces-menu-color = Kleur
spaces-menu-mute = Meldingen dempen
spaces-menu-unmute = Meldingen niet meer dempen
spaces-menu-badge-hide = Verbergen uit badge
spaces-menu-badge-show = Tonen in badge
spaces-menu-delete = Verwijder ruimte…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, { $n } ongelezen
       *[other] { $name }, { $n } ongelezen
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, { $n } ongelezen, gedempt
       *[other] { $name }, { $n } ongelezen, gedempt
    }
# The handle a row is dragged by.
spaces-reorder = Herschik
spaces-color-none = Geen kleur
spaces-color-red = Rood
spaces-color-orange = Oranje
spaces-color-yellow = Geel
spaces-color-green = Groen
spaces-color-mint = Mint
spaces-color-teal = Groenblauw
spaces-color-blue = Blauw
spaces-color-purple = Paars
spaces-color-pink = Roze
spaces-color-gray = Grijs
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Letter
spaces-icon-house = Huis
spaces-icon-briefcase = Aktetas
spaces-icon-user = Persoon
spaces-icon-users = Personen
spaces-icon-heart = Hart
spaces-icon-star = Ster
spaces-icon-rocket = Raket
spaces-icon-code = Code
spaces-icon-book-open = Boek
spaces-icon-sparkles = Glinstering
spaces-icon-layers = Lagen
spaces-icon-zap = Bliksem
spaces-icon-mail = E-mail
spaces-icon-palette = Palet

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = “{ $name }” verwijderen?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = De accounts gaan naar { $first }. Er wordt geen e-mail verwijderd.
spaces-delete-confirm = Verwijder ruimte

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Ga naar ruimte { $name }
shortcuts-action-next-space = Volgende ruimte
shortcuts-action-prev-space = Vorige ruimte
shortcuts-fixed-go-space = Ga naar een ruimte

## Settings › Spaces

settings-tab-spaces = Ruimtes
# Before there are Spaces: what they are, under the page's title.
settings-spaces-lede = Houd werk en privé gescheiden: een ruimte groepeert je accounts en de navigatiekolom toont er één tegelijk.
settings-spaces-point-inbox = Een eigen inbox
settings-spaces-point-inbox-detail = De navigatiekolom, Alle inboxen, zoeken en het Van-menu tonen alleen de accounts van de ruimte.
settings-spaces-point-switch = Wissel in een oogwenk
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-point-switch-detail = Onderaan de navigatiekolom, met { $first } tot { $last } of door met twee vingers te vegen.
settings-spaces-point-mute = Stil wanneer gedempt
settings-spaces-point-mute-detail = Een gedempte ruimte stuurt geen meldingen en toont geen badge, alleen een grijze stip.
# Beside New Space.
settings-spaces-new-note = Kies de accounts wanneer je de ruimte maakt. De rest blijft zoals het is.
# With Spaces: beside the switcher at the top of the page. { $first } and { $last } as above.
settings-spaces-intro-short = Elke ruimte heeft een eigen inbox, zoekfunctie en Van-menu. Wissel onderaan de navigatiekolom, met { $first } tot { $last } of door met twee vingers te vegen.
settings-spaces-switcher = Toon de ruimtewisselaar
settings-spaces-switcher-detail = Staat onderaan de navigatiekolom, ook voordat je een ruimte maakt.
# The same setting while there are Spaces: then the switcher always shows.
settings-spaces-switcher-detail-on = Met een of meer ruimtes is hij altijd zichtbaar. Staat dit uit, dan verdwijnt hij zolang er geen zijn.
settings-spaces-count =
    { $n ->
        [0] Geen accounts
        [one] { $n } account
       *[other] { $n } accounts
    }
settings-spaces-muted = Gedempt
settings-spaces-off-badge = Niet in badge
settings-spaces-empty = Sleep accounts hierheen.

## An account's page in Settings › Accounts

settings-account-space = Ruimte
settings-account-space-detail = De e-mail ervan is alleen te zien als deze ruimte open is.
