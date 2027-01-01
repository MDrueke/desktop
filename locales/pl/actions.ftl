# A row's right-click menu in the message list.

actions-menu-mark-read = Oznacz jako przeczytane
actions-menu-mark-unread = Oznacz jako nieprzeczytane
actions-menu-star = Oznacz gwiazdką
actions-menu-unstar = Usuń gwiazdkę
actions-menu-mark-done = Oznacz jako gotowe
actions-menu-move-to-inbox = Przenieś do Odebranych
actions-menu-move-to-trash = Przenieś do kosza
actions-menu-delete-forever = Usuń trwale
actions-menu-report-spam = Zgłoś spam
actions-menu-open-in-gmail = Otwórz w Gmailu
actions-menu-find-from = Poczta od { $address }
actions-menu-find-with = Cała poczta z { $address }
actions-menu-find-subject = Poczta z tym tematem

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Pierwsze wczytywanie: { $service }…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Pierwsze wczytywanie poczty…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } wątek
        [few] { $n } wątki
        [many] { $n } wątków
       *[other] { $n } wątku
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Uruchom ponownie
actions-menu-update = Uaktualnij
actions-menu-updating = Uaktualnianie do Nimbry { $version }…
actions-menu-checking = Sprawdzanie Nimbry { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Zamknij
actions-notice-in-palette-a11y = { $action } jest też w palecie poleceń, { $key }.
actions-menu-undo = Cofnij
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Wysłano

# The composer's From menu.
actions-menu-edit-addresses = Edytuj adresy…

# The label picker.
actions-menu-search = Szukaj
actions-menu-no-matches = Brak wyników
actions-menu-labels-need-account = Etykiety wymagają połączonego konta.
actions-menu-one-account = Wybierz wątki z jednego konta.
actions-menu-no-labels = Nie masz jeszcze etykiet.
actions-menu-no-tags = Nie masz jeszcze znaczników.
actions-menu-create-new = Utwórz nową…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Odebrane
actions-menu-spam = Spam
actions-menu-nowhere = Na razie nie ma dokąd tego przenieść.

actions-menu-copy = Kopiuj
actions-menu-open-link = Otwórz link
actions-menu-copy-link = Kopiuj link
actions-menu-save-image = Zapisz obraz jako…
actions-menu-copy-image = Kopiuj obraz
actions-menu-open-image = Otwórz obraz
actions-menu-copy-nimbra-link = Kopiuj link Nimbra
actions-link-copied = Skopiowano link
actions-address-copied = Skopiowano adres

# The composer's signature menu.
actions-menu-no-signature = Bez podpisu
actions-menu-edit-signatures = Edytuj podpisy…
actions-menu-reset-signature = Przywróć zapisany podpis
# A signature saved without a name.
actions-menu-untitled-signature = Bez nazwy

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Edytuj…
actions-menu-new-folder-inside = Nowy folder w środku…
actions-menu-delete-folder = Usuń folder…
actions-menu-new-label-inside = Nowa etykieta w środku…
actions-menu-delete-label = Usuń etykietę…
actions-menu-delete-tag = Usuń znacznik…
actions-menu-move-up = Przesuń w górę
actions-menu-move-down = Przesuń w dół
actions-menu-mute-notifications = Wycisz powiadomienia
actions-menu-unmute-notifications = Wyłącz wyciszenie powiadomień

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Pokaż na pasku bocznym
actions-menu-show-mailbox = Pokaż { $name }
actions-menu-show-all-hidden = Pokaż wszystkie
actions-menu-sidebar-settings = Ustawienia paska bocznego…
actions-menu-hide-from-sidebar = Ukryj na pasku bocznym
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Przywróć kolejność kategorii odebranych
        [labels] Przywróć kolejność etykiet
        [folders] Przywróć kolejność folderów
       *[other] Przywróć kolejność skrzynek
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Opróżnij spam…
       *[trash] Opróżnij kosz…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Widok czytnika
actions-menu-original = Widok oryginalny
actions-menu-forward-attachment = Przekaż jako załącznik
actions-menu-print-conversation = Drukuj wątek
actions-menu-print = Drukuj
actions-menu-save-all-attachments = Zapisz wszystkie załączniki
actions-menu-avatar-color = Kolor awatara
actions-menu-always-show-in = Zawsze pokazuj w…
actions-menu-category-automatic = Automatycznie
actions-menu-category-put = { $name }: zawsze w { $category }
actions-menu-category-put-automatic = { $name }: znów sortowane automatycznie
actions-menu-filter-like-this = Filtruj podobne wiadomości
actions-menu-block-name = Zablokuj: { $name }
actions-menu-unblock-name = Odblokuj: { $name }
actions-menu-delete-message = Usuń tę wiadomość
actions-menu-restore-message = Przywróć tę wiadomość
actions-menu-mark-unread-from-here = Oznacz jako nieprzeczytane od tego miejsca
actions-menu-translate = Przetłumacz
actions-menu-remind-if-no-reply = Przypomnij, jeśli nie będzie odpowiedzi

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Opróżnianie: { $name }…
actions-empty-already = { $name } był już pusty.
actions-emptied =
    { $n ->
        [one] { $name }: trwale usunięto { $n } wiadomość.
        [few] { $name }: trwale usunięto { $n } wiadomości.
        [many] { $name }: trwale usunięto { $n } wiadomości.
       *[other] { $name }: trwale usunięto { $n } wiadomości.
    }
# Shown with the error that stopped it.
actions-empty-failed = Nie opróżniono: { $name }
# { $email } is another account's address.
actions-empty-other-account = Aby opróżnić folder { $name } w { $email }, otwórz to konto i opróżnij go tam raz.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Spam
actions-bin-trash = Kosz

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] Trwale usunięto { $n } wątek.
        [few] Trwale usunięto { $n } wątki.
        [many] Trwale usunięto { $n } wątków.
       *[other] Trwale usunięto { $n } wątku.
    }
# { $email } is another account's address.
actions-delete-other-account = Aby trwale usuwać z { $email }, otwórz to konto i usuń tam raz.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = Odrzucono: { $n }
actions-removed-many-trash = Do kosza: { $n }
actions-removed-many-inbox = Do Odebranych: { $n }
actions-removed-many-spam = Zgłoszono jako spam: { $n }
actions-removed-many-restored = Przywrócono: { $n }
actions-removed-many-done = Gotowe: { $n }

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Odrzucono wersję roboczą
actions-removed-trash = Przeniesiono do kosza
actions-removed-inbox = Przeniesiono do Odebranych
actions-removed-spam = Zgłoszono jako spam
actions-removed-restored = Przywrócono
actions-removed-done = Oznaczono jako gotowe

# The times offered when snoozing.
actions-snooze-later-today = Później dzisiaj
actions-snooze-in-three-hours = Za trzy godziny
actions-snooze-tomorrow-morning = Jutro rano
actions-snooze-this-weekend = W ten weekend
actions-snooze-next-week = W przyszłym tygodniu
actions-snooze-no-reply-three-days = Przypomnij, jeśli brak odpowiedzi w 3 dni
actions-snooze-no-reply-week = Przypomnij, jeśli brak odpowiedzi w tydzień

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Jeśli nikt nie odpowie, przywrócę go: { $when }
actions-snoozed-until = Odłożono do: { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] Nie udało się zmienić wiadomości „{ $subject }” i wróciła na listę: { $error }
       *[no] Nie udało się zmienić wiadomości „{ $subject }”: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Jeszcze bez odpowiedzi
actions-woke-back = Wraca po odłożeniu
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = To konto nie jest teraz połączone.
actions-not-in-mailbox = Tego wątku nie ma już w otwartej skrzynce.

# Marking done what may be done already.
actions-marked-done = Oznaczono jako gotowe.
actions-done-already =
    { $n ->
        [one] Ten wątek jest już gotowy.
        [few] Te wątki są już gotowe.
        [many] Te wątki są już gotowe.
       *[other] Te wątki są już gotowe.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Brak
actions-swipe-done = Gotowe
actions-swipe-snooze = Odłóż
actions-swipe-trash = Kosz
actions-swipe-read = Przeczytane
actions-swipe-star = Gwiazdka

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Odebrane
actions-swipe-button-inbox-tip = Przenieś do Odebranych
actions-swipe-button-done = Gotowe
actions-swipe-button-done-tip = Oznacz jako gotowe
actions-swipe-button-snooze = Odłóż
actions-swipe-button-snooze-tip = Odłóż
actions-swipe-button-delete = Usuń
actions-swipe-button-delete-tip = Usuń na zawsze
actions-swipe-button-trash = Kosz
actions-swipe-button-trash-tip = Przenieś do kosza
actions-swipe-button-read = Przeczytane
actions-swipe-button-read-tip = Oznacz jako przeczytane
actions-swipe-button-unread = Nieprzeczytane
actions-swipe-button-unread-tip = Oznacz jako nieprzeczytane
actions-swipe-button-star = Gwiazdka
actions-swipe-button-star-tip = Oznacz gwiazdką
actions-swipe-button-unstar = Bez gwiazdki
actions-swipe-button-unstar-tip = Usuń gwiazdkę
actions-message-deleted = Wiadomość przeniesiona do kosza
actions-menu-send-now = Wyślij teraz

actions-menu-view-source = Pokaż źródło
actions-menu-appearance = Wygląd

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Działania na wątku
actions-menu-mailbox-a11y = Działania skrzynki
actions-menu-account-a11y = Działania konta
actions-menu-label-a11y = Działania etykiety
actions-menu-image-a11y = Działania na obrazie
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Poprzedni miesiąc
actions-snooze-next-month-a11y = Następny miesiąc
