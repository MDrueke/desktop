# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Neuer Bereich
# Before there are Spaces: the switcher's one item, standing for every account (its tooltip,
# then what screen readers say), and the one row of its right-click menu.
spaces-home = Start
spaces-home-a11y = Start, alle Konten
spaces-hide-switcher = Bereichsumschalter ausblenden
# The name of the Space the other accounts are in when the first Space is made.
spaces-first-name = Privat
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Bereich { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Keine Konten
        [one] { $n } Konto
       *[other] { $n } Konten
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Arbeit
spaces-sample-side = Nebenprojekt
palette-deliver-sample = Beispiel-E-Mail zustellen

## New Space and Edit Space

spaces-new-title = Neuer Bereich
spaces-edit-title = Bereich bearbeiten
spaces-name-placeholder = Name
spaces-icon = Symbol
spaces-color = Farbe
spaces-accounts = Konten
spaces-accounts-note = Markierte Konten wechseln aus ihrem Bereich hierher.
spaces-create = Erstellen
spaces-save = Speichern

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Mach { $name } zu deinem.
spaces-empty-list = Noch keine Konten in diesem Bereich.
spaces-empty-sidebar = Noch keine Konten
spaces-empty-line = Ein Bereich hat seinen eigenen Posteingang, seine eigene Suche und sein eigenes Von-Menü, getrennt von deinen anderen Bereichen. Füge ein Konto hinzu oder verschiebe eines hierher.
spaces-empty-add = Konto hinzufügen
spaces-empty-move-heading = Oder eines hierher verschieben
spaces-empty-move = Hierher verschieben
spaces-empty-move-a11y = { $address } nach { $space } verschieben
spaces-empty-show-all = Alle { $n } anzeigen
spaces-empty-keys = Bereiche wechseln mit { $first } bis { $last }

## A Space's right-click menu

spaces-menu-rename = Umbenennen …
spaces-menu-icon = Symbol
spaces-menu-color = Farbe
spaces-menu-mute = Benachrichtigungen stummschalten
spaces-menu-unmute = Benachrichtigungen einschalten
spaces-menu-badge-hide = Im Kennzeichen ausblenden
spaces-menu-badge-show = Im Kennzeichen zeigen
spaces-menu-delete = Bereich löschen …

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, { $n } ungelesen
       *[other] { $name }, { $n } ungelesen
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, { $n } ungelesen, stummgeschaltet
       *[other] { $name }, { $n } ungelesen, stummgeschaltet
    }
# The handle a row is dragged by.
spaces-reorder = Neu anordnen
spaces-color-none = Keine Farbe
spaces-color-red = Rot
spaces-color-orange = Orange
spaces-color-yellow = Gelb
spaces-color-green = Grün
spaces-color-mint = Mint
spaces-color-teal = Türkis
spaces-color-blue = Blau
spaces-color-purple = Lila
spaces-color-pink = Rosa
spaces-color-gray = Grau
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Buchstabe
spaces-icon-house = Haus
spaces-icon-briefcase = Aktentasche
spaces-icon-user = Person
spaces-icon-users = Personen
spaces-icon-heart = Herz
spaces-icon-star = Stern
spaces-icon-rocket = Rakete
spaces-icon-code = Code
spaces-icon-book-open = Buch
spaces-icon-sparkles = Funkeln
spaces-icon-layers = Ebenen
spaces-icon-zap = Blitz
spaces-icon-mail = E-Mail
spaces-icon-palette = Palette

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = „{ $name }“ löschen?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Seine Konten kommen nach { $first }. Es werden keine E-Mails gelöscht.
spaces-delete-confirm = Bereich löschen

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Gehe zu Bereich { $name }
shortcuts-action-next-space = Nächster Bereich
shortcuts-action-prev-space = Vorheriger Bereich
shortcuts-fixed-go-space = Gehe zu einem Bereich

## Settings › Spaces

settings-tab-spaces = Bereiche
# Before there are Spaces: what they are, under the page's title.
settings-spaces-lede = Trenne Arbeit und Privates: Ein Bereich gruppiert deine Konten, und die Seitenleiste zeigt jeweils einen.
settings-spaces-point-inbox = Ein eigener Posteingang
settings-spaces-point-inbox-detail = Seitenleiste, Alle Posteingänge, Suche und Von-Menü zeigen nur die Konten des Bereichs.
settings-spaces-point-switch = Im Nu wechseln
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-point-switch-detail = Unten in der Seitenleiste, mit { $first } bis { $last } oder per Wischen mit zwei Fingern.
settings-spaces-point-mute = Ruhe, wenn stummgeschaltet
settings-spaces-point-mute-detail = Ein stummgeschalteter Bereich sendet keine Benachrichtigungen und zeigt kein Kennzeichen, nur einen grauen Punkt.
# Beside New Space.
settings-spaces-new-note = Wähle seine Konten beim Erstellen. Die übrigen bleiben, wo sie sind.
# With Spaces: beside the switcher at the top of the page. { $first } and { $last } as above.
settings-spaces-intro-short = Jeder Bereich hat seinen eigenen Posteingang, seine eigene Suche und sein eigenes Von-Menü. Wechsle unten in der Seitenleiste, mit { $first } bis { $last } oder per Wischen mit zwei Fingern.
settings-spaces-switcher = Bereichsumschalter zeigen
settings-spaces-switcher-detail = Erscheint unten in der Seitenleiste, schon bevor du einen Bereich erstellst.
# The same setting while there are Spaces: then the switcher always shows.
settings-spaces-switcher-detail-on = Sobald es einen Bereich gibt, wird er immer angezeigt. Ist die Option aus, wird er ausgeblendet, solange es keine gibt.
settings-spaces-count =
    { $n ->
        [0] Keine Konten
        [one] { $n } Konto
       *[other] { $n } Konten
    }
settings-spaces-muted = Stummgeschaltet
settings-spaces-off-badge = Nicht im Kennzeichen
settings-spaces-empty = Konten hierher ziehen.

## An account's page in Settings › Accounts

settings-account-space = Bereich
settings-account-space-detail = Seine E-Mails erscheinen nur, solange dieser Bereich offen ist.
