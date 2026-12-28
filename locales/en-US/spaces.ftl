# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = New Space
# Before there are Spaces: the switcher's one item, standing for every account (its tooltip,
# then what screen readers say), and the one row of its right-click menu.
spaces-home = Home
spaces-home-a11y = Home, all accounts
spaces-hide-switcher = Hide the Space switcher
# The name of the Space the other accounts are in when the first Space is made.
spaces-first-name = Personal
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Space { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] No accounts
        [one] { $n } account
       *[other] { $n } accounts
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Work
spaces-sample-side = Side project
# The command palette, in the sample mail with Spaces only: its next new message now.
palette-deliver-sample = Deliver sample mail

## New Space and Edit Space

spaces-new-title = New Space
spaces-edit-title = Edit Space
spaces-name-placeholder = Name
spaces-icon = Icon
spaces-color = Color
spaces-accounts = Accounts
spaces-accounts-note = Checked accounts move here from their Space.
spaces-create = Create
spaces-save = Save

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Make { $name } yours.
spaces-empty-list = No accounts in this Space yet.
spaces-empty-sidebar = No accounts yet
spaces-empty-line = A Space has its own inbox, search and From menu, apart from your other Spaces. Add an account or move one here.
# Overlines over the two columns, upper-cased in the app.
spaces-empty-add = Add an account
spaces-empty-move-heading = Or move one here
spaces-empty-move = Move here
# For screen readers: a "Move here" row. { $address } is the account, { $space } the Space shown.
spaces-empty-move-a11y = Move { $address } to { $space }
spaces-empty-show-all = Show all { $n }
# Under an empty Space. { $first } and { $last } are drawn as keys (⌃1, ⌃4).
spaces-empty-keys = Switch Spaces with { $first } to { $last }

## A Space's right-click menu

spaces-menu-rename = Rename…
spaces-menu-icon = Icon
spaces-menu-color = Color
spaces-menu-mute = Mute notifications
spaces-menu-unmute = Unmute notifications
spaces-menu-badge-hide = Hide from badge
spaces-menu-badge-show = Show on badge
spaces-menu-delete = Delete Space…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, { $n } unread
       *[other] { $name }, { $n } unread
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, { $n } unread, muted
       *[other] { $name }, { $n } unread, muted
    }
# The handle a row is dragged by.
spaces-reorder = Reorder
spaces-color-none = No color
spaces-color-red = Red
spaces-color-orange = Orange
spaces-color-yellow = Yellow
spaces-color-green = Green
spaces-color-mint = Mint
spaces-color-teal = Teal
spaces-color-blue = Blue
spaces-color-purple = Purple
spaces-color-pink = Pink
spaces-color-gray = Gray
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Letter
spaces-icon-house = House
spaces-icon-briefcase = Briefcase
spaces-icon-user = Person
spaces-icon-users = People
spaces-icon-heart = Heart
spaces-icon-star = Star
spaces-icon-rocket = Rocket
spaces-icon-code = Code
spaces-icon-book-open = Book
spaces-icon-sparkles = Sparkles
spaces-icon-layers = Layers
spaces-icon-zap = Lightning
spaces-icon-mail = Mail
spaces-icon-palette = Palette

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Delete “{ $name }”?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Its accounts move to { $first }. No mail is deleted.
spaces-delete-confirm = Delete Space

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Go to Space { $name }
shortcuts-action-next-space = Next Space
shortcuts-action-prev-space = Previous Space
shortcuts-fixed-go-space = Go to a Space

## Settings › Spaces

settings-tab-spaces = Spaces
# Before there are Spaces: what they are, under the page's title.
settings-spaces-lede = Keep work and life apart: a Space groups your accounts, and the sidebar shows one at a time.
settings-spaces-point-inbox = Its own inbox
settings-spaces-point-inbox-detail = The sidebar, All inboxes, search and the From menu show only the Space's accounts.
settings-spaces-point-switch = Switch in a moment
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-point-switch-detail = At the bottom of the sidebar, with { $first } to { $last }, or a two-finger swipe.
settings-spaces-point-mute = Quiet when muted
settings-spaces-point-mute-detail = A muted Space sends no notifications and shows no badge, only a gray dot.
# Beside New Space.
settings-spaces-new-note = Pick its accounts when you make it. The rest stay as they are.
# With Spaces: beside the switcher at the top of the page. { $first } and { $last } as above.
settings-spaces-intro-short = Each Space has its own inbox, search and From menu. Switch at the bottom of the sidebar, with { $first } to { $last }, or a two-finger swipe.
settings-spaces-switcher = Show the Space switcher
settings-spaces-switcher-detail = Shown at the bottom of the sidebar, even before you make a Space.
# The same setting while there are Spaces: then the switcher always shows.
settings-spaces-switcher-detail-on = With a Space or more it always shows. Off, it hides while there are none.
settings-spaces-count =
    { $n ->
        [0] No accounts
        [one] { $n } account
       *[other] { $n } accounts
    }
settings-spaces-muted = Muted
settings-spaces-off-badge = Not on badge
settings-spaces-empty = Drag accounts here.

## An account's page in Settings › Accounts

settings-account-space = Space
settings-account-space-detail = Its mail shows only while this Space is open.
