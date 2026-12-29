# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Uusi tila
# Before there are Spaces: the switcher's one item, standing for every account (its tooltip,
# then what screen readers say), and the one row of its right-click menu.
spaces-home = Koti
spaces-home-a11y = Koti, kaikki tilit
spaces-hide-switcher = Piilota tilojen vaihdin
# The name of the Space the other accounts are in when the first Space is made.
spaces-first-name = Henkilökohtainen
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Tila { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Ei tilejä
        [one] { $n } tili
       *[other] { $n } tiliä
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Työ
spaces-sample-side = Sivuprojekti
palette-deliver-sample = Toimita esimerkkiposti

## New Space and Edit Space

spaces-new-title = Uusi tila
spaces-edit-title = Muokkaa tilaa
spaces-name-placeholder = Nimi
spaces-icon = Kuvake
spaces-color = Väri
spaces-accounts = Tilit
spaces-accounts-note = Valitut tilit siirtyvät tänne omasta tilastaan.
spaces-create = Luo
spaces-save = Tallenna

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Tee tilasta { $name } omasi.
spaces-empty-list = Tässä tilassa ei ole vielä tilejä.
spaces-empty-sidebar = Ei vielä tilejä
spaces-empty-line = Tilalla on oma saapuneet-kansio, haku ja Lähettäjä-valikko, erillään muista tiloistasi. Lisää tili tai siirrä sellainen tänne.
spaces-empty-add = Lisää tili
spaces-empty-move-heading = Tai siirrä sellainen tänne
spaces-empty-move = Siirrä tänne
spaces-empty-move-a11y = Siirrä { $address } tilaan { $space }
spaces-empty-show-all = Näytä kaikki { $n }
spaces-empty-keys = Vaihda tilaa näppäimillä { $first }–{ $last }

## A Space's right-click menu

spaces-menu-rename = Nimeä uudelleen…
spaces-menu-icon = Kuvake
spaces-menu-color = Väri
spaces-menu-mute = Mykistä ilmoitukset
spaces-menu-unmute = Poista ilmoitusten mykistys
spaces-menu-badge-hide = Piilota merkistä
spaces-menu-badge-show = Näytä merkissä
spaces-menu-delete = Poista tila…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, { $n } lukematon
       *[other] { $name }, { $n } lukematonta
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, { $n } lukematon, mykistetty
       *[other] { $name }, { $n } lukematonta, mykistetty
    }
# The handle a row is dragged by.
spaces-reorder = Järjestä uudelleen
spaces-color-none = Ei väriä
spaces-color-red = Punainen
spaces-color-orange = Oranssi
spaces-color-yellow = Keltainen
spaces-color-green = Vihreä
spaces-color-mint = Minttu
spaces-color-teal = Sinivihreä
spaces-color-blue = Sininen
spaces-color-purple = Violetti
spaces-color-pink = Pinkki
spaces-color-gray = Harmaa
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Kirjain
spaces-icon-house = Talo
spaces-icon-briefcase = Salkku
spaces-icon-user = Henkilö
spaces-icon-users = Ihmiset
spaces-icon-heart = Sydän
spaces-icon-star = Tähti
spaces-icon-rocket = Raketti
spaces-icon-code = Koodi
spaces-icon-book-open = Kirja
spaces-icon-sparkles = Kimallus
spaces-icon-layers = Tasot
spaces-icon-zap = Salama
spaces-icon-mail = Posti
spaces-icon-palette = Paletti

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Poistetaanko ”{ $name }”?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Sen tilit siirtyvät tilaan { $first }. Viestejä ei poisteta.
spaces-delete-confirm = Poista tila

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Siirry tilaan { $name }
shortcuts-action-next-space = Seuraava tila
shortcuts-action-prev-space = Edellinen tila
shortcuts-fixed-go-space = Siirry tilaan

## Settings › Spaces

settings-tab-spaces = Tilat
# Before there are Spaces: what they are, under the page's title.
settings-spaces-lede = Pidä työ ja vapaa-aika erillään: tila ryhmittelee tilisi, ja sivupalkki näyttää yhden kerrallaan.
settings-spaces-point-inbox = Oma saapuneet-kansio
settings-spaces-point-inbox-detail = Sivupalkki, Kaikki saapuneet, haku ja Lähettäjä-valikko näyttävät vain tilan tilit.
settings-spaces-point-switch = Vaihda hetkessä
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-point-switch-detail = Sivupalkin alareunasta, näppäimillä { $first } … { $last } tai pyyhkäisemällä kahdella sormella.
settings-spaces-point-mute = Hiljaa mykistettynä
settings-spaces-point-mute-detail = Mykistetty tila ei lähetä ilmoituksia eikä näytä merkkiä, vain harmaan pisteen.
# Beside New Space.
settings-spaces-new-note = Valitse sen tilit, kun luot sen. Muut pysyvät ennallaan.
# With Spaces: beside the switcher at the top of the page. { $first } and { $last } as above.
settings-spaces-intro-short = Jokaisella tilalla on oma saapuneet-kansio, haku ja Lähettäjä-valikko. Vaihda sivupalkin alareunasta, näppäimillä { $first } … { $last } tai pyyhkäisemällä kahdella sormella.
settings-spaces-switcher = Näytä tilojen vaihdin
settings-spaces-switcher-detail = Näkyy sivupalkin alareunassa jo ennen kuin luot tilan.
# The same setting while there are Spaces: then the switcher always shows.
settings-spaces-switcher-detail-on = Kun tiloja on yksi tai enemmän, se näkyy aina. Pois päältä se piiloutuu, kun tiloja ei ole.
settings-spaces-count =
    { $n ->
        [0] Ei tilejä
        [one] { $n } tili
       *[other] { $n } tiliä
    }
settings-spaces-muted = Mykistetty
settings-spaces-off-badge = Ei merkissä
settings-spaces-empty = Vedä tilejä tähän.

## An account's page in Settings › Accounts

settings-account-space = Tila
settings-account-space-detail = Tilin viestit näkyvät vain, kun tämä tila on auki.
