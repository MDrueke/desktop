# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Despre Nimbra
menu-app-check-for-updates = Caută actualizări…
menu-app-settings = Setări…
menu-app-hide-nimbra = Ascunde Nimbra
menu-app-hide-others = Ascunde celelalte
menu-app-show-all = Afișează tot
menu-app-quit-nimbra = Ieși din Nimbra

menu-file = Fișier
menu-file-new-message = Mesaj nou
menu-file-check-for-mail = Verifică mesajele noi
menu-file-print-conversation = Tipărește conversația…
menu-file-print-this-message = Tipărește acest mesaj…
menu-file-close-window = Închide fereastra

menu-edit = Editare
menu-edit-cut = Taie
menu-edit-copy = Copiază
menu-edit-paste = Lipește
menu-edit-select-all = Selectează tot
menu-edit-find-mail = Caută e-mailuri
menu-edit-command-palette = Paleta de comenzi…

menu-view = Afișare
menu-view-show-or-hide-sidebar = Afișează sau ascunde bara laterală
menu-view-show-or-hide-list = Afișează sau ascunde lista
menu-view-original-formatting-or-reader = Formatare originală sau cititor
menu-view-default-text-size = Mărimea implicită a textului
menu-view-bigger-text = Text mai mare
menu-view-smaller-text = Text mai mic
menu-view-actual-size = Mărime reală
menu-view-zoom-in = Mărește
menu-view-zoom-out = Micșorează

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Aspect
menu-appearance-system = Sistem
menu-appearance-light = Luminos
menu-appearance-dark = Întunecat
menu-appearance-switch-light-and-dark = Comută între luminos și întunecat

menu-message = Mesaj
menu-message-reply = Răspunde
menu-message-reply-all = Răspunde tuturor
menu-message-forward = Redirecționează
menu-message-forward-as-attachment = Redirecționează ca atașament
menu-message-mark-done = Marchează ca finalizat
menu-message-mark-read-or-unread = Marchează ca citit sau necitit
menu-message-star = Stea
menu-message-snooze = Amână…
menu-message-move-to = Mută în…
menu-message-move-to-trash = Mută la coș
menu-message-report-spam = Raportează ca spam
menu-message-undo = Anulează

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Fereastră
menu-window-minimize = Minimizează
menu-window-close-window = Închide fereastra

menu-window-button-minimize = Minimizează
menu-window-button-maximize = Maximizează
menu-window-button-restore = Restaurează

menu-help = Ajutor
menu-help-report-a-problem = Raportează o problemă…
menu-help-keyboard-shortcuts = Scurtături de tastatură
menu-help-release-notes = Note de lansare
menu-help-diagnostics = Diagnosticare…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Mesaj nou
menu-dock-inbox = Inbox
menu-dock-starred = Cu stea
menu-dock-snoozed = Amânate
menu-dock-drafts = Ciorne
menu-dock-sent = Trimise

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Scrieți o comandă, o căsuță sau cuvinte de căutat
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Dosar sau etichetă
        [one] Dosar sau etichetă
        [few] Dosar sau etichetă pentru { $n } conversații
       *[other] Dosar sau etichetă pentru { $n } de conversații
    }
palette-move-to = Mută în…
palette-hide-images = Ascunde imaginile în vizualizarea cititor
palette-show-images = Afișează imaginile în vizualizarea cititor
palette-snooze = Amână…
palette-all-inboxes = Toate inboxurile
# Beside an account's row, dimmed.
palette-account = Cont
# The last row while typing; $words is what was typed.
palette-search-mail = Caută „{ $words }” în e-mailuri
palette-inbox = Inbox
palette-spam = Spam
palette-new-folder = Dosar nou…
palette-new-label = Etichetă nouă…
# Group headings, shown in capitals.
palette-head-conversation = Această conversație
palette-head-commands = Comenzi
palette-head-go-to = Mergi la
palette-head-mail = E-mail
palette-head-recent = Recente
palette-head-move-to = Mută în
palette-head-everywhere = Peste tot
# The badge before the field in Move to.
palette-move-to-badge = Mută în
palette-nowhere = Încă nu există unde să mutați asta.
palette-no-matches = Niciun rezultat
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Mută
palette-enter-open = Deschide
palette-enter-search = Caută
palette-enter-run = Rulează
palette-hint-navigate = Navigare
palette-hint-commands = Comenzi
palette-hint-close = Închide
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = Schimbă scurtătura
palette-hint-remove = Elimină scurtătura

menu-message-view-source = Vezi sursa
palette-view-source = Vezi sursa
palette-copy-source = Copiază sursa

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = Paleta de comenzi
palette-results-a11y = Rezultate
palette-count-a11y =
    { $n ->
        [one] { $n } rezultat
        [few] { $n } rezultate
       *[other] { $n } de rezultate
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = Se mută în { $folder } din { $account }…
palette-across-moved = Mutată în { $folder } din { $account }. Anularea readuce doar originalul.
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
        [one] Copiată în { $folder } din { $account }. Între timp s-a schimbat ceva, așa că originalul nu a fost mutat.
        [few] Copiate în { $folder } din { $account }. { $n } s-au schimbat între timp, așa că originalele lor nu au fost mutate.
       *[other] Copiate în { $folder } din { $account }. { $n } dintre ele s-au schimbat între timp, așa că originalele lor nu au fost mutate.
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = Mutată în { $folder } din { $account }. Originalul este la coș.
palette-across-failed = Nu a fost mutată în { $account }, originalul este neschimbat: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = Unele dintre mesajele ei sunt deja în { $account }.
palette-across-not-connected = { $account } nu este conectat.
palette-across-copy-badge = Copiază în
palette-across-copy-placeholder =
    { $n ->
        [0] Dosar din alt cont pentru o copie
        [one] Dosar din alt cont pentru o copie
        [few] Dosar din alt cont pentru copiile a { $n } conversații
       *[other] Dosar din alt cont pentru copiile a { $n } de conversații
    }
palette-across-enter-copy = Copiază
palette-across-copying = Se copiază în { $folder } din { $account }…
palette-across-copy-done = Copiată în { $folder } din { $account }. Originalul rămâne unde este.
palette-across-copy-failed = Nu a fost copiată în { $account }: { $why }
palette-across-into-placeholder = Dosar din { $account }
palette-across-menu-account = În { $account }…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = Această conversație are o ciornă netrimisă. Trimite-o sau renunță la ea mai întâi, sau copiază conversația.
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = Această conversație nu are niciun mesaj de mutat sau de copiat.
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
        [one] Una este în { $account }, restul rămân cum erau: { $why }
        [few] { $n } sunt în { $account }, restul rămân cum erau: { $why }
       *[other] { $n } sunt în { $account }, restul rămân cum erau: { $why }
    }
