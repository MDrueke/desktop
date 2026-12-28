# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Hapësirë e re
# Before there are Spaces: the switcher's one item, standing for every account (its tooltip,
# then what screen readers say), and the one row of its right-click menu.
spaces-home = Kreu
spaces-home-a11y = Kreu, të gjitha llogaritë
spaces-hide-switcher = Fshih ndërruesin e hapësirave
# The name of the Space the other accounts are in when the first Space is made.
spaces-first-name = Personale
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Hapësira { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Asnjë llogari
        [one] { $n } llogari
       *[other] { $n } llogari
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Puna
spaces-sample-side = Projekt anësor
palette-deliver-sample = Dërgo postë shembull

## New Space and Edit Space

spaces-new-title = Hapësirë e re
spaces-edit-title = Redakto hapësirën
spaces-name-placeholder = Emri
spaces-icon = Ikona
spaces-color = Ngjyra
spaces-accounts = Llogaritë
spaces-accounts-note = Llogaritë e shënuara zhvendosen këtu nga hapësira e tyre.
spaces-create = Krijo
spaces-save = Ruaj

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Bëjeni { $name } tuajën.
spaces-empty-list = Ende asnjë llogari në këtë hapësirë.
spaces-empty-sidebar = Ende pa llogari
spaces-empty-line = Një hapësirë ka kutinë e vet hyrëse, kërkimin dhe menynë Nga, veçmas hapësirave të tjera. Shtoni një llogari ose zhvendosni një këtu.
spaces-empty-add = Shtoni një llogari
spaces-empty-move-heading = Ose zhvendosni një këtu
spaces-empty-move = Zhvendose këtu
spaces-empty-move-a11y = Zhvendose { $address } te { $space }
spaces-empty-show-all = Shfaqi të { $n }
spaces-empty-keys = Ndërroni hapësirën me { $first } deri { $last }

## A Space's right-click menu

spaces-menu-rename = Riemërto…
spaces-menu-icon = Ikona
spaces-menu-color = Ngjyra
spaces-menu-mute = Hesht njoftimet
spaces-menu-unmute = Aktivizo njoftimet
spaces-menu-badge-hide = Fshih nga numëruesi
spaces-menu-badge-show = Shfaq në numërues
spaces-menu-delete = Fshi hapësirën…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, { $n } e palexuar
       *[other] { $name }, { $n } të palexuara
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, { $n } e palexuar, e heshtur
       *[other] { $name }, { $n } të palexuara, e heshtur
    }
# The handle a row is dragged by.
spaces-reorder = Rirendit
spaces-color-none = Pa ngjyrë
spaces-color-red = E kuqe
spaces-color-orange = Portokalli
spaces-color-yellow = E verdhë
spaces-color-green = E gjelbër
spaces-color-mint = Mente
spaces-color-teal = Gurkali
spaces-color-blue = Blu
spaces-color-purple = Vjollcë
spaces-color-pink = Rozë
spaces-color-gray = Gri
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Shkronjë
spaces-icon-house = Shtëpi
spaces-icon-briefcase = Çantë pune
spaces-icon-user = Person
spaces-icon-users = Njerëz
spaces-icon-heart = Zemër
spaces-icon-star = Yll
spaces-icon-rocket = Raketë
spaces-icon-code = Kod
spaces-icon-book-open = Libër
spaces-icon-sparkles = Xixëllima
spaces-icon-layers = Shtresa
spaces-icon-zap = Rrufe
spaces-icon-mail = Postë
spaces-icon-palette = Paletë

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Të fshihet “{ $name }”?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Llogaritë e saj kalojnë te { $first }. Nuk fshihet asnjë mesazh.
spaces-delete-confirm = Fshi hapësirën

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Shko te hapësira { $name }
shortcuts-action-next-space = Hapësira tjetër
shortcuts-action-prev-space = Hapësira e mëparshme
shortcuts-fixed-go-space = Shko te një hapësirë

## Settings › Spaces

settings-tab-spaces = Hapësirat
# Before there are Spaces: what they are, under the page's title.
settings-spaces-lede = Mbani të ndara punën dhe jetën: një hapësirë grupon llogaritë tuaja, dhe shiriti anësor shfaq një në një kohë.
settings-spaces-point-inbox = Kutia e vet hyrëse
settings-spaces-point-inbox-detail = Shiriti anësor, Të gjitha kutitë hyrëse, kërkimi dhe menyja Nga shfaqin vetëm llogaritë e hapësirës.
settings-spaces-point-switch = Kaloni në një çast
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-point-switch-detail = Nga fundi i shiritit anësor, me { $first } deri { $last }, ose duke rrëshqitur me dy gishta.
settings-spaces-point-mute = Qetësi kur heshtet
settings-spaces-point-mute-detail = Një hapësirë e heshtur nuk dërgon njoftime dhe nuk shfaq numërues, vetëm një pikë gri.
# Beside New Space.
settings-spaces-new-note = Zgjidhni llogaritë e saj kur e krijoni. Të tjerat mbeten siç janë.
# With Spaces: beside the switcher at the top of the page. { $first } and { $last } as above.
settings-spaces-intro-short = Çdo hapësirë ka kutinë e vet hyrëse, kërkimin dhe menynë Nga. Kaloni nga fundi i shiritit anësor, me { $first } deri { $last }, ose duke rrëshqitur me dy gishta.
settings-spaces-switcher = Shfaq ndërruesin e hapësirave
settings-spaces-switcher-detail = Shfaqet në fund të shiritit anësor, edhe para se të krijoni një hapësirë.
# The same setting while there are Spaces: then the switcher always shows.
settings-spaces-switcher-detail-on = Me një ose më shumë hapësira shfaqet gjithmonë. Kur është i çaktivizuar, fshihet sa kohë nuk ka asnjë.
settings-spaces-count =
    { $n ->
        [0] Asnjë llogari
        [one] { $n } llogari
       *[other] { $n } llogari
    }
settings-spaces-muted = E heshtur
settings-spaces-off-badge = Jashtë numëruesit
settings-spaces-empty = Tërhiqni llogaritë këtu.

## An account's page in Settings › Accounts

settings-account-space = Hapësira
settings-account-space-detail = Posta e saj shfaqet vetëm kur kjo hapësirë është e hapur.
