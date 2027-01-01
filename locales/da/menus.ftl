# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Om Nimbra
menu-app-check-for-updates = Søg efter opdateringer…
menu-app-settings = Indstillinger…
menu-app-hide-nimbra = Skjul Nimbra
menu-app-hide-others = Skjul andre
menu-app-show-all = Vis alle
menu-app-quit-nimbra = Slut Nimbra

menu-file = Arkiv
menu-file-new-message = Ny besked
menu-file-check-for-mail = Tjek for ny mail
menu-file-print-conversation = Udskriv samtale…
menu-file-print-this-message = Udskriv denne besked…
menu-file-close-window = Luk vindue

menu-edit = Rediger
menu-edit-cut = Klip
menu-edit-copy = Kopiér
menu-edit-paste = Sæt ind
menu-edit-select-all = Vælg alle
menu-edit-find-mail = Find mail
menu-edit-command-palette = Kommandopalet…

menu-view = Vis
menu-view-show-or-hide-sidebar = Vis eller skjul indholdsoversigt
menu-view-show-or-hide-list = Vis eller skjul liste
menu-view-original-formatting-or-reader = Original formatering eller læsevisning
menu-view-default-text-size = Standardtekststørrelse
menu-view-bigger-text = Større tekst
menu-view-smaller-text = Mindre tekst
menu-view-actual-size = Faktisk størrelse
menu-view-zoom-in = Zoom ind
menu-view-zoom-out = Zoom ud

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Udseende
menu-appearance-system = System
menu-appearance-light = Lys
menu-appearance-dark = Mørk
menu-appearance-switch-light-and-dark = Skift mellem lys og mørk

menu-message = Besked
menu-message-reply = Svar
menu-message-reply-all = Svar alle
menu-message-forward = Videresend
menu-message-forward-as-attachment = Videresend som bilag
menu-message-mark-done = Marker som færdig
menu-message-mark-read-or-unread = Marker som læst eller ulæst
menu-message-star = Stjernemarker
menu-message-snooze = Udsæt…
menu-message-move-to = Flyt til…
menu-message-move-to-trash = Flyt til papirkurv
menu-message-report-spam = Rapportér spam
menu-message-undo = Fortryd

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Vindue
menu-window-minimize = Minimer
menu-window-close-window = Luk vindue

menu-window-button-minimize = Minimer
menu-window-button-maximize = Maksimer
menu-window-button-restore = Gendan

menu-help = Hjælp
menu-help-report-a-problem = Rapportér et problem…
menu-help-keyboard-shortcuts = Tastaturgenveje
menu-help-release-notes = Nyheder i versionen
menu-help-diagnostics = Diagnosticering…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Ny besked
menu-dock-inbox = Indbakke
menu-dock-starred = Stjernemarkeret
menu-dock-snoozed = Udsat
menu-dock-drafts = Kladder
menu-dock-sent = Sendt

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Skriv en kommando, en postkasse eller ord at søge efter
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Mappe eller etiket
        [one] Mappe eller etiket
       *[other] Mappe eller etiket til { $n } samtaler
    }
palette-move-to = Flyt til…
palette-hide-images = Skjul billeder i læsevisning
palette-show-images = Vis billeder i læsevisning
palette-snooze = Udsæt…
palette-all-inboxes = Alle indbakker
# Beside an account's row, dimmed.
palette-account = Konto
# The last row while typing; $words is what was typed.
palette-search-mail = Søg i mail efter “{ $words }”
palette-inbox = Indbakke
palette-spam = Spam
palette-new-folder = Ny mappe…
palette-new-label = Ny etiket…
# Group headings, shown in capitals.
palette-head-conversation = Denne samtale
palette-head-commands = Kommandoer
palette-head-go-to = Gå til
palette-head-mail = Mail
palette-head-recent = Seneste
palette-head-move-to = Flyt til
palette-head-everywhere = Overalt
# The badge before the field in Move to.
palette-move-to-badge = Flyt til
palette-nowhere = Der er ikke noget sted at flytte dette til endnu.
palette-no-matches = Ingen resultater
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Flyt
palette-enter-open = Åbn
palette-enter-search = Søg
palette-enter-run = Udfør
palette-hint-navigate = Naviger
palette-hint-commands = Kommandoer
palette-hint-close = Luk
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = Skift genvej
palette-hint-remove = Fjern genvej

menu-message-view-source = Vis kildekode
palette-view-source = Vis kildekode
palette-copy-source = Kopiér kildekode

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = Kommandopalet
palette-results-a11y = Resultater
palette-count-a11y =
    { $n ->
        [one] { $n } resultat
       *[other] { $n } resultater
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = Flytter til { $folder } i { $account }…
palette-across-moved = Flyttet til { $folder } i { $account }. Fortryd henter kun originalen tilbage.
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
        [one] Kopieret til { $folder } i { $account }. Noget ændrede sig imens, så originalen blev ikke flyttet.
       *[other] Kopieret til { $folder } i { $account }. { $n } af dem ændrede sig imens, så deres originaler blev ikke flyttet.
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = Flyttet til { $folder } i { $account }. Originalen ligger i papirkurven.
palette-across-failed = Ikke flyttet til { $account }, originalen er uændret: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = Nogle af dens mails er allerede i { $account }.
palette-across-not-connected = { $account } er ikke forbundet.
palette-across-copy-badge = Kopiér til
palette-across-copy-placeholder =
    { $n ->
        [0] Mappe i en anden konto til en kopi
        [one] Mappe i en anden konto til en kopi
       *[other] Mappe i en anden konto til kopier af { $n } samtaler
    }
palette-across-enter-copy = Kopiér
palette-across-copying = Kopierer til { $folder } i { $account }…
palette-across-copy-done = Kopieret til { $folder } i { $account }. Originalen bliver, hvor den er.
palette-across-copy-failed = Ikke kopieret til { $account }: { $why }
palette-across-into-placeholder = Mappe i { $account }
palette-across-menu-account = Til { $account }…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = Denne samtale har en kladde, der ikke er sendt. Send eller kassér den først, eller kopiér samtalen.
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = Denne samtale har ingen mail at flytte eller kopiere.
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
        [one] Én er i { $account }, resten er, som de var: { $why }
       *[other] { $n } er i { $account }, resten er, som de var: { $why }
    }
