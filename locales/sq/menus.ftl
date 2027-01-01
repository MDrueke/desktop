# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Rreth Nimbra-s
menu-app-check-for-updates = Kontrollo për përditësime…
menu-app-settings = Preferencat…
menu-app-hide-nimbra = Fshih Nimbra
menu-app-hide-others = Fshih të tjerat
menu-app-show-all = Shfaqi të gjitha
menu-app-quit-nimbra = Dil nga Nimbra

menu-file = Skedari
menu-file-new-message = Mesazh i ri
menu-file-check-for-mail = Kontrollo postën
menu-file-print-conversation = Printo bisedën…
menu-file-print-this-message = Printo këtë mesazh…
menu-file-close-window = Mbyll dritaren

menu-edit = Redakto
menu-edit-cut = Prit
menu-edit-copy = Kopjo
menu-edit-paste = Ngjit
menu-edit-select-all = Përzgjidh të gjitha
menu-edit-find-mail = Gjej postë
menu-edit-command-palette = Paleta e komandave…

menu-view = Pamja
menu-view-show-or-hide-sidebar = Shfaq ose fshih shiritin anësor
menu-view-show-or-hide-list = Shfaq ose fshih listën
menu-view-original-formatting-or-reader = Formatimi origjinal ose pamja e leximit
menu-view-default-text-size = Madhësia e parazgjedhur e tekstit
menu-view-bigger-text = Tekst më i madh
menu-view-smaller-text = Tekst më i vogël
menu-view-actual-size = Madhësia reale
menu-view-zoom-in = Zmadho
menu-view-zoom-out = Zvogëlo

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Paraqitja
menu-appearance-system = Sistemi
menu-appearance-light = E çelët
menu-appearance-dark = E errët
menu-appearance-switch-light-and-dark = Ndërro të çelët dhe të errët

menu-message = Mesazhi
menu-message-reply = Përgjigju
menu-message-reply-all = Përgjigju të gjithëve
menu-message-forward = Përcill
menu-message-forward-as-attachment = Përcill si bashkëngjitje
menu-message-mark-done = Shëno si të kryer
menu-message-mark-read-or-unread = Shëno si të lexuar ose të palexuar
menu-message-star = Vendos yll
menu-message-snooze = Shtyj…
menu-message-move-to = Zhvendos te…
menu-message-move-to-trash = Zhvendos në kosh
menu-message-report-spam = Raporto si spam
menu-message-undo = Zhbëj

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Dritarja
menu-window-minimize = Minimizo
menu-window-close-window = Mbyll dritaren

menu-window-button-minimize = Minimizo
menu-window-button-maximize = Maksimizo
menu-window-button-restore = Rikthe

menu-help = Ndihmë
menu-help-report-a-problem = Raporto një problem…
menu-help-keyboard-shortcuts = Shkurtoret e tastierës
menu-help-release-notes = Shënimet e versionit
menu-help-diagnostics = Diagnostikimi…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Mesazh i ri
menu-dock-inbox = Kutia hyrëse
menu-dock-starred = Të preferuarat
menu-dock-snoozed = Të shtyrat
menu-dock-drafts = Skicat
menu-dock-sent = Të dërguarat

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Shkruani një komandë, një kuti ose fjalë për të kërkuar
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Dosje ose etiketë
        [one] Dosje ose etiketë
       *[other] Dosje ose etiketë për { $n } biseda
    }
palette-move-to = Zhvendos te…
palette-hide-images = Fshih imazhet në pamjen e leximit
palette-show-images = Shfaq imazhet në pamjen e leximit
palette-snooze = Shtyj…
palette-all-inboxes = Të gjitha kutitë hyrëse
# Beside an account's row, dimmed.
palette-account = Llogari
# The last row while typing; $words is what was typed.
palette-search-mail = Kërko në postë për “{ $words }”
palette-inbox = Kutia hyrëse
palette-spam = Spam
palette-new-folder = Dosje e re…
palette-new-label = Etiketë e re…
# Group headings, shown in capitals.
palette-head-conversation = Kjo bisedë
palette-head-commands = Komandat
palette-head-go-to = Shko te
palette-head-mail = Posta
palette-head-recent = Së fundi
palette-head-move-to = Zhvendos te
palette-head-everywhere = Kudo
# The badge before the field in Move to.
palette-move-to-badge = Zhvendos te
palette-nowhere = Ende s’ka ku të zhvendoset.
palette-no-matches = Asnjë përputhje
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Zhvendos
palette-enter-open = Hap
palette-enter-search = Kërko
palette-enter-run = Ekzekuto
palette-hint-navigate = Lëviz
palette-hint-commands = Komandat
palette-hint-close = Mbyll
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = Ndrysho shkurtoren
palette-hint-remove = Hiq shkurtoren

menu-message-view-source = Shfaq burimin
palette-view-source = Shfaq burimin
palette-copy-source = Kopjo burimin

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = Paleta e komandave
palette-results-a11y = Rezultate
palette-count-a11y =
    { $n ->
        [one] { $n } përputhje
       *[other] { $n } përputhje
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = Po zhvendoset te { $folder } në { $account }…
palette-across-moved = U zhvendos te { $folder } në { $account }. Zhbërja kthen vetëm origjinalin.
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
        [one] U kopjua te { $folder } në { $account }. Ndërkohë diçka ndryshoi, prandaj origjinali nuk u zhvendos.
       *[other] U kopjuan te { $folder } në { $account }. { $n } prej tyre ndryshuan ndërkohë, prandaj origjinalet e tyre nuk u zhvendosën.
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = U zhvendos te { $folder } në { $account }. Origjinali është në kosh.
palette-across-failed = Nuk u zhvendos në { $account }, origjinali është i pandryshuar: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = Disa nga mesazhet e saj janë tashmë në { $account }.
palette-across-not-connected = { $account } nuk është e lidhur.
palette-across-copy-badge = Kopjo te
palette-across-copy-placeholder =
    { $n ->
        [0] Dosje në një llogari tjetër për një kopje
        [one] Dosje në një llogari tjetër për një kopje
       *[other] Dosje në një llogari tjetër për kopjet e { $n } bisedave
    }
palette-across-enter-copy = Kopjo
palette-across-copying = Po kopjohet te { $folder } në { $account }…
palette-across-copy-done = U kopjua te { $folder } në { $account }. Origjinali mbetet aty ku është.
palette-across-copy-failed = Nuk u kopjua në { $account }: { $why }
palette-across-into-placeholder = Dosje në { $account }
palette-across-menu-account = Te { $account }…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = Kjo bisedë ka një skicë të padërguar. Dërgoje ose hidhe poshtë më parë, ose kopjo bisedën.
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = Kjo bisedë nuk ka asnjë mesazh për të zhvendosur ose kopjuar.
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
        [one] Një është në { $account }, të tjerat mbeten siç ishin: { $why }
       *[other] { $n } janë në { $account }, të tjerat mbeten siç ishin: { $why }
    }
