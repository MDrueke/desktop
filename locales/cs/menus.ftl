# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = O aplikaci Nimbra
menu-app-check-for-updates = Vyhledat aktualizace…
menu-app-settings = Nastavení…
menu-app-hide-nimbra = Skrýt Nimbru
menu-app-hide-others = Skrýt ostatní
menu-app-show-all = Zobrazit vše
menu-app-quit-nimbra = Ukončit Nimbru

menu-file = Soubor
menu-file-new-message = Nová zpráva
menu-file-check-for-mail = Zkontrolovat poštu
menu-file-print-conversation = Tisknout konverzaci…
menu-file-print-this-message = Tisknout tuto zprávu…
menu-file-close-window = Zavřít okno

menu-edit = Úpravy
menu-edit-cut = Vyjmout
menu-edit-copy = Kopírovat
menu-edit-paste = Vložit
menu-edit-select-all = Vybrat vše
menu-edit-find-mail = Hledat poštu
menu-edit-command-palette = Paleta příkazů…

menu-view = Zobrazení
menu-view-show-or-hide-sidebar = Zobrazit nebo skrýt postranní panel
menu-view-show-or-hide-list = Zobrazit nebo skrýt seznam
menu-view-original-formatting-or-reader = Původní formátování nebo čtečka
menu-view-default-text-size = Výchozí velikost textu
menu-view-bigger-text = Větší text
menu-view-smaller-text = Menší text
menu-view-actual-size = Skutečná velikost
menu-view-zoom-in = Zvětšit
menu-view-zoom-out = Zmenšit

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Vzhled
menu-appearance-system = Systém
menu-appearance-light = Světlý
menu-appearance-dark = Tmavý
menu-appearance-switch-light-and-dark = Přepnout světlý a tmavý

menu-message = Zpráva
menu-message-reply = Odpovědět
menu-message-reply-all = Odpovědět všem
menu-message-forward = Přeposlat
menu-message-forward-as-attachment = Přeposlat jako přílohu
menu-message-mark-done = Označit jako hotové
menu-message-mark-read-or-unread = Označit jako přečtené nebo nepřečtené
menu-message-star = Označit hvězdičkou
menu-message-snooze = Odložit…
menu-message-move-to = Přesunout do…
menu-message-move-to-trash = Přesunout do koše
menu-message-report-spam = Nahlásit spam
menu-message-undo = Zpět

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Okno
menu-window-minimize = Minimalizovat
menu-window-close-window = Zavřít okno

menu-window-button-minimize = Minimalizovat
menu-window-button-maximize = Maximalizovat
menu-window-button-restore = Obnovit

menu-help = Nápověda
menu-help-report-a-problem = Nahlásit problém…
menu-help-keyboard-shortcuts = Klávesové zkratky
menu-help-release-notes = Poznámky k verzi
menu-help-diagnostics = Diagnostika…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Nová zpráva
menu-dock-inbox = Doručená pošta
menu-dock-starred = S hvězdičkou
menu-dock-snoozed = Odložené
menu-dock-drafts = Koncepty
menu-dock-sent = Odeslané

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Zadej příkaz, schránku nebo slova k vyhledání
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Složka nebo štítek
        [one] Složka nebo štítek
        [few] Složka nebo štítek pro { $n } konverzace
        [many] Složka nebo štítek pro { $n } konverzace
       *[other] Složka nebo štítek pro { $n } konverzací
    }
palette-move-to = Přesunout do…
palette-hide-images = Skrýt obrázky v zobrazení čtečky
palette-show-images = Zobrazit obrázky v zobrazení čtečky
palette-snooze = Odložit…
palette-all-inboxes = Všechny doručené
# Beside an account's row, dimmed.
palette-account = Účet
# The last row while typing; $words is what was typed.
palette-search-mail = Hledat v poště „{ $words }“
palette-inbox = Doručená pošta
palette-spam = Spam
palette-new-folder = Nová složka…
palette-new-label = Nový štítek…
# Group headings, shown in capitals.
palette-head-conversation = Tato konverzace
palette-head-commands = Příkazy
palette-head-go-to = Přejít na
palette-head-mail = Pošta
palette-head-recent = Nedávné
palette-head-move-to = Přesunout do
palette-head-everywhere = Všude
# The badge before the field in Move to.
palette-move-to-badge = Přesunout do
palette-nowhere = Zatím to není kam přesunout.
palette-no-matches = Žádné shody
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Přesunout
palette-enter-open = Otevřít
palette-enter-search = Hledat
palette-enter-run = Spustit
palette-hint-navigate = Pohyb
palette-hint-commands = Příkazy
palette-hint-close = Zavřít
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = Změnit zkratku
palette-hint-remove = Odebrat zkratku

menu-message-view-source = Zobrazit zdroj
palette-view-source = Zobrazit zdroj
palette-copy-source = Kopírovat zdroj

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = Paleta příkazů
palette-results-a11y = Výsledky
palette-count-a11y =
    { $n ->
        [one] { $n } shoda
        [few] { $n } shody
        [many] { $n } shody
       *[other] { $n } shod
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = Přesouvá se do { $folder } v { $account }…
palette-across-moved = Přesunuto do { $folder } v { $account }. Vrácením zpět se obnoví jen originál.
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
        [one] Zkopírováno do { $folder } v { $account }. Mezitím se něco změnilo, takže originál nebyl přesunut.
        [few] Zkopírováno do { $folder } v { $account }. { $n } z nich se mezitím změnily, takže jejich originály nebyly přesunuty.
        [many] Zkopírováno do { $folder } v { $account }. { $n } z nich se mezitím změnilo, takže jejich originály nebyly přesunuty.
       *[other] Zkopírováno do { $folder } v { $account }. { $n } z nich se mezitím změnilo, takže jejich originály nebyly přesunuty.
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = Přesunuto do { $folder } v { $account }. Originál je v koši.
palette-across-failed = Nepřesunuto do { $account }, originál zůstal beze změny: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = Některé její zprávy už v { $account } jsou.
palette-across-not-connected = Účet { $account } není připojen.
palette-across-copy-badge = Kopírovat do
palette-across-copy-placeholder =
    { $n ->
        [0] Složka v jiném účtu pro kopii
        [one] Složka v jiném účtu pro kopii
        [few] Složka v jiném účtu pro kopie { $n } konverzací
        [many] Složka v jiném účtu pro kopie { $n } konverzace
       *[other] Složka v jiném účtu pro kopie { $n } konverzací
    }
palette-across-enter-copy = Kopírovat
palette-across-copying = Kopíruje se do { $folder } v { $account }…
palette-across-copy-done = Zkopírováno do { $folder } v { $account }. Originál zůstává, kde je.
palette-across-copy-failed = Nezkopírováno do { $account }: { $why }
palette-across-into-placeholder = Složka v { $account }
palette-across-menu-account = Do { $account }…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = Tato konverzace obsahuje neodeslaný koncept. Nejdřív ho odešlete nebo zahoďte, nebo konverzaci zkopírujte.
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = Tato konverzace nemá žádnou zprávu k přesunutí nebo zkopírování.
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
        [one] Jedna je v { $account }, ostatní zůstávají, jak byly: { $why }
        [few] { $n } jsou v { $account }, ostatní zůstávají, jak byly: { $why }
        [many] { $n } je v { $account }, ostatní zůstávají, jak byly: { $why }
       *[other] { $n } je v { $account }, ostatní zůstávají, jak byly: { $why }
    }
