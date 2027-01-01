# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Over Nimbra
menu-app-check-for-updates = Zoek naar updates…
menu-app-settings = Instellingen…
menu-app-hide-nimbra = Verberg Nimbra
menu-app-hide-others = Verberg andere
menu-app-show-all = Toon alles
menu-app-quit-nimbra = Stop Nimbra

menu-file = Archief
menu-file-new-message = Nieuw bericht
menu-file-check-for-mail = Haal e-mail op
menu-file-print-conversation = Druk gesprek af…
menu-file-print-this-message = Druk dit bericht af…
menu-file-close-window = Sluit venster

menu-edit = Wijzig
menu-edit-cut = Knip
menu-edit-copy = Kopieer
menu-edit-paste = Plak
menu-edit-select-all = Selecteer alles
menu-edit-find-mail = Zoek e-mail
menu-edit-command-palette = Opdrachtenpalet…

menu-view = Weergave
menu-view-show-or-hide-sidebar = Toon of verberg navigatiekolom
menu-view-show-or-hide-list = Toon of verberg lijst
menu-view-original-formatting-or-reader = Originele opmaak of lezer
menu-view-default-text-size = Standaardtekstgrootte
menu-view-bigger-text = Grotere tekst
menu-view-smaller-text = Kleinere tekst
menu-view-actual-size = Werkelijke grootte
menu-view-zoom-in = Zoom in
menu-view-zoom-out = Zoom uit

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Uiterlijk
menu-appearance-system = Systeem
menu-appearance-light = Licht
menu-appearance-dark = Donker
menu-appearance-switch-light-and-dark = Wissel licht en donker

menu-message = Bericht
menu-message-reply = Beantwoord
menu-message-reply-all = Beantwoord allen
menu-message-forward = Stuur door
menu-message-forward-as-attachment = Stuur door als bijlage
menu-message-mark-done = Markeer als klaar
menu-message-mark-read-or-unread = Markeer als gelezen of ongelezen
menu-message-star = Ster
menu-message-snooze = Stel uit…
menu-message-move-to = Verplaats naar…
menu-message-move-to-trash = Verplaats naar prullenmand
menu-message-report-spam = Meld als spam
menu-message-undo = Herstel

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Venster
menu-window-minimize = Minimaliseer
menu-window-close-window = Sluit venster

menu-window-button-minimize = Minimaliseer
menu-window-button-maximize = Maximaliseer
menu-window-button-restore = Herstel

menu-help = Help
menu-help-report-a-problem = Meld een probleem…
menu-help-keyboard-shortcuts = Sneltoetsen
menu-help-release-notes = Releasenotes
menu-help-diagnostics = Diagnose…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Nieuw bericht
menu-dock-inbox = Inbox
menu-dock-starred = Met ster
menu-dock-snoozed = Uitgesteld
menu-dock-drafts = Concepten
menu-dock-sent = Verstuurd

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Typ een opdracht, een postbus of zoekwoorden
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Map of label
        [one] Map of label
       *[other] Map of label voor { $n } gesprekken
    }
palette-move-to = Verplaats naar…
palette-hide-images = Verberg afbeeldingen in de lezerweergave
palette-show-images = Toon afbeeldingen in de lezerweergave
palette-snooze = Stel uit…
palette-all-inboxes = Alle inboxen
# Beside an account's row, dimmed.
palette-account = Account
# The last row while typing; $words is what was typed.
palette-search-mail = Zoek in e-mail naar “{ $words }”
palette-inbox = Inbox
palette-spam = Spam
palette-new-folder = Nieuwe map…
palette-new-label = Nieuw label…
# Group headings, shown in capitals.
palette-head-conversation = Dit gesprek
palette-head-commands = Opdrachten
palette-head-go-to = Ga naar
palette-head-mail = E-mail
palette-head-recent = Recent
palette-head-move-to = Verplaats naar
palette-head-everywhere = Overal
# The badge before the field in Move to.
palette-move-to-badge = Verplaats naar
palette-nowhere = Nog nergens om dit naartoe te verplaatsen.
palette-no-matches = Geen overeenkomsten
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Verplaats
palette-enter-open = Open
palette-enter-search = Zoek
palette-enter-run = Voer uit
palette-hint-navigate = Navigeer
palette-hint-commands = Opdrachten
palette-hint-close = Sluit
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = Wijzig sneltoets
palette-hint-remove = Verwijder sneltoets

menu-message-view-source = Bron weergeven
palette-view-source = Bron weergeven
palette-copy-source = Bron kopiëren

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = Opdrachtenpalet
palette-results-a11y = Resultaten
palette-count-a11y =
    { $n ->
        [one] { $n } overeenkomst
       *[other] { $n } overeenkomsten
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = Verplaatsen naar { $folder } in { $account }…
palette-across-moved = Verplaatst naar { $folder } in { $account }. Ongedaan maken haalt alleen het origineel terug.
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
        [one] Gekopieerd naar { $folder } in { $account }. Er is intussen iets veranderd, dus het origineel is niet verplaatst.
       *[other] Gekopieerd naar { $folder } in { $account }. { $n } ervan zijn intussen veranderd, dus hun originelen zijn niet verplaatst.
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = Verplaatst naar { $folder } in { $account }. Het origineel staat in de prullenmand.
palette-across-failed = Niet verplaatst naar { $account }, het origineel is ongewijzigd: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = Sommige berichten ervan staan al in { $account }.
palette-across-not-connected = { $account } is niet verbonden.
palette-across-copy-badge = Kopieer naar
palette-across-copy-placeholder =
    { $n ->
        [0] Map in een ander account voor een kopie
        [one] Map in een ander account voor een kopie
       *[other] Map in een ander account voor kopieën van { $n } gesprekken
    }
palette-across-enter-copy = Kopieer
palette-across-copying = Kopiëren naar { $folder } in { $account }…
palette-across-copy-done = Gekopieerd naar { $folder } in { $account }. Het origineel blijft waar het is.
palette-across-copy-failed = Niet gekopieerd naar { $account }: { $why }
palette-across-into-placeholder = Map in { $account }
palette-across-menu-account = Naar { $account }…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = Dit gesprek heeft een concept dat niet is verzonden. Verzend of verwijder het eerst, of kopieer het gesprek.
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = Dit gesprek heeft geen bericht om te verplaatsen of te kopiëren.
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
        [one] Eén staat in { $account }, de rest blijft zoals het was: { $why }
       *[other] { $n } staan in { $account }, de rest blijft zoals het was: { $why }
    }
