# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = O programie Nimbra
menu-app-check-for-updates = Sprawdź uaktualnienia…
menu-app-settings = Ustawienia…
menu-app-hide-nimbra = Ukryj Nimbrę
menu-app-hide-others = Ukryj pozostałe
menu-app-show-all = Pokaż wszystkie
menu-app-quit-nimbra = Zakończ Nimbrę

menu-file = Plik
menu-file-new-message = Nowa wiadomość
menu-file-check-for-mail = Sprawdź pocztę
menu-file-print-conversation = Drukuj wątek…
menu-file-print-this-message = Drukuj tę wiadomość…
menu-file-close-window = Zamknij okno

menu-edit = Edycja
menu-edit-cut = Wytnij
menu-edit-copy = Kopiuj
menu-edit-paste = Wklej
menu-edit-select-all = Zaznacz wszystko
menu-edit-find-mail = Znajdź wiadomości
menu-edit-command-palette = Paleta poleceń…

menu-view = Widok
menu-view-show-or-hide-sidebar = Pokaż lub ukryj pasek boczny
menu-view-show-or-hide-list = Pokaż lub ukryj listę
menu-view-original-formatting-or-reader = Oryginalne formatowanie lub czytnik
menu-view-default-text-size = Domyślny rozmiar tekstu
menu-view-bigger-text = Większy tekst
menu-view-smaller-text = Mniejszy tekst
menu-view-actual-size = Rzeczywisty rozmiar
menu-view-zoom-in = Powiększ
menu-view-zoom-out = Pomniejsz

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Wygląd
menu-appearance-system = Systemowy
menu-appearance-light = Jasny
menu-appearance-dark = Ciemny
menu-appearance-switch-light-and-dark = Przełącz jasny i ciemny

menu-message = Wiadomość
menu-message-reply = Odpowiedz
menu-message-reply-all = Odpowiedz wszystkim
menu-message-forward = Przekaż dalej
menu-message-forward-as-attachment = Przekaż jako załącznik
menu-message-mark-done = Oznacz jako gotowe
menu-message-mark-read-or-unread = Oznacz jako przeczytane lub nie
menu-message-star = Oznacz gwiazdką
menu-message-snooze = Odłóż…
menu-message-move-to = Przenieś do…
menu-message-move-to-trash = Przenieś do kosza
menu-message-report-spam = Zgłoś spam
menu-message-undo = Cofnij

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Okno
menu-window-minimize = Minimalizuj
menu-window-close-window = Zamknij okno

menu-window-button-minimize = Minimalizuj
menu-window-button-maximize = Maksymalizuj
menu-window-button-restore = Przywróć

menu-help = Pomoc
menu-help-report-a-problem = Zgłoś problem…
menu-help-keyboard-shortcuts = Skróty klawiszowe
menu-help-release-notes = Informacje o wersji
menu-help-diagnostics = Diagnostyka…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Nowa wiadomość
menu-dock-inbox = Odebrane
menu-dock-starred = Oznaczone gwiazdką
menu-dock-snoozed = Odłożone
menu-dock-drafts = Wersje robocze
menu-dock-sent = Wysłane

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Wpisz polecenie, skrzynkę lub słowa do wyszukania
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Folder lub etykieta
        [one] Folder lub etykieta
        [few] Folder lub etykieta dla { $n } wątków
        [many] Folder lub etykieta dla { $n } wątków
       *[other] Folder lub etykieta dla { $n } wątku
    }
palette-move-to = Przenieś do…
palette-hide-images = Ukryj obrazy w widoku czytnika
palette-show-images = Pokaż obrazy w widoku czytnika
palette-snooze = Odłóż…
palette-all-inboxes = Wszystkie odebrane
# Beside an account's row, dimmed.
palette-account = Konto
# The last row while typing; $words is what was typed.
palette-search-mail = Szukaj w poczcie „{ $words }”
palette-inbox = Odebrane
palette-spam = Spam
palette-new-folder = Nowy folder…
palette-new-label = Nowa etykieta…
# Group headings, shown in capitals.
palette-head-conversation = Ten wątek
palette-head-commands = Polecenia
palette-head-go-to = Przejdź do
palette-head-mail = Poczta
palette-head-recent = Ostatnie
palette-head-move-to = Przenieś do
palette-head-everywhere = Wszędzie
# The badge before the field in Move to.
palette-move-to-badge = Przenieś do
palette-nowhere = Na razie nie ma dokąd tego przenieść.
palette-no-matches = Brak wyników
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Przenieś
palette-enter-open = Otwórz
palette-enter-search = Szukaj
palette-enter-run = Uruchom
palette-hint-navigate = Nawigacja
palette-hint-commands = Polecenia
palette-hint-close = Zamknij
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = Zmień skrót
palette-hint-remove = Usuń skrót

menu-message-view-source = Pokaż źródło
palette-view-source = Pokaż źródło
palette-copy-source = Kopiuj źródło

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = Paleta poleceń
palette-results-a11y = Wyniki
palette-count-a11y =
    { $n ->
        [one] { $n } wynik
        [few] { $n } wyniki
        [many] { $n } wyników
       *[other] { $n } wyniku
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = Przenoszenie do { $folder } w { $account }…
palette-across-moved = Przeniesiono do { $folder } w { $account }. Cofnięcie przywraca tylko oryginał.
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
        [one] Skopiowano do { $folder } w { $account }. W międzyczasie coś się zmieniło, więc oryginału nie przeniesiono.
        [few] Skopiowano do { $folder } w { $account }. { $n } z nich zmieniły się w międzyczasie, więc ich oryginałów nie przeniesiono.
        [many] Skopiowano do { $folder } w { $account }. { $n } z nich zmieniło się w międzyczasie, więc ich oryginałów nie przeniesiono.
       *[other] Skopiowano do { $folder } w { $account }. { $n } z nich zmieniło się w międzyczasie, więc ich oryginałów nie przeniesiono.
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = Przeniesiono do { $folder } w { $account }. Oryginał jest w koszu.
palette-across-failed = Nie przeniesiono do { $account }, oryginał pozostał bez zmian: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = Część jego wiadomości jest już w { $account }.
palette-across-not-connected = Konto { $account } nie jest połączone.
palette-across-copy-badge = Kopiuj do
palette-across-copy-placeholder =
    { $n ->
        [0] Folder na innym koncie na kopię
        [one] Folder na innym koncie na kopię
        [few] Folder na innym koncie na kopie { $n } wątków
        [many] Folder na innym koncie na kopie { $n } wątków
       *[other] Folder na innym koncie na kopie { $n } wątku
    }
palette-across-enter-copy = Kopiuj
palette-across-copying = Kopiowanie do { $folder } w { $account }…
palette-across-copy-done = Skopiowano do { $folder } w { $account }. Oryginał zostaje na swoim miejscu.
palette-across-copy-failed = Nie skopiowano do { $account }: { $why }
palette-across-into-placeholder = Folder w { $account }
palette-across-menu-account = Do { $account }…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = Ten wątek ma niewysłaną wersję roboczą. Najpierw ją wyślij lub odrzuć albo skopiuj wątek.
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = Ten wątek nie ma żadnej wiadomości do przeniesienia ani skopiowania.
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
        [one] Jeden jest w { $account }, reszta pozostaje bez zmian: { $why }
        [few] { $n } są w { $account }, reszta pozostaje bez zmian: { $why }
        [many] { $n } jest w { $account }, reszta pozostaje bez zmian: { $why }
       *[other] { $n } jest w { $account }, reszta pozostaje bez zmian: { $why }
    }
