# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Zaznaczono wszystkie ({ $n })
# Some threads are picked; { $n } is how many.
list-selected = Zaznaczono: { $n }
list-select-all = Zaznacz wszystko
list-clear-selection = Wyczyść zaznaczenie
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Zaznaczono pierwszy { $count } wątek.
        [few] Zaznaczono pierwsze { $count } wątki.
        [many] Zaznaczono pierwszych { $count } wątków.
       *[other] Zaznaczono pierwsze { $count } wątku.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } wątek, zaznaczony
        [few] { $n } wątki, zaznaczone
        [many] { $n } wątków, zaznaczonych
       *[other] { $n } wątku, zaznaczone
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Oznacz jako gotowe
list-move-to-inbox = Przenieś do Odebranych
list-read-or-unread = Przeczytane lub nie
list-star = Gwiazdka
list-label = Etykieta
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Odebrano
list-move-to = Przenieś do
list-snooze = Odłóż
list-spam = Spam
list-trash = Kosz
list-select = Zaznacz
list-deselect = Odznacz
list-saving-to-drafts = Zapisywanie w wersjach roboczych
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Zapisano lokalnie, czeka na synchronizację
list-scheduled-to-send = Zaplanowano wysłanie
list-remind-if-no-reply = Przypomnij, jeśli brak odpowiedzi w 3 dni

## Pull to refresh

list-pull-to-refresh = Pociągnij, aby odświeżyć
list-release-to-refresh = Puść, aby odświeżyć
list-checking-for-mail = Sprawdzanie poczty…
# Shown when a refresh has finished.
list-pull-done = Gotowe

## The list's header

# Filter: every thread.
list-filter-all = Wszystkie
# Filter: unread threads only.
list-filter-unread = Nieprzeczytane
list-filter-needs-reply = Czeka na odpowiedź
list-compose = Napisz
list-new-message = Nowa wiadomość

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Brak nieprzeczytanych: { $mailbox }
list-empty-unread-line = Przeczytane wiadomości nadal tu są.
list-empty-search-title = Brak wyników
# { $query } is what was searched for.
list-empty-search-line = Nic nie pasuje do „{ $query }”.
list-search-for = Wyniki dla „{ $query }”
list-create-filter = Utwórz filtr
list-search-count =
    { $n ->
        [one] { $count } wynik
        [few] { $count } wyniki
        [many] { $count } wyników
       *[other] { $count } wyniku
    }
list-search-about =
    { $n ->
        [one] Około { $count } wyniku
        [few] Około { $count } wyników
        [many] Około { $count } wyników
       *[other] Około { $count } wyniku
    }
list-empty-unlisted-title = Jeszcze nie wszystko tu jest
list-empty-unlisted-line = Reszty nie udało się sprawdzić. Odśwież, aby spróbować ponownie.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = { $mailbox }: pusto
list-empty-snoozed-line = Naciśnij H na wątku, aby odłożyć go na później.
new-senders-show-all = Pokaż wszystko ({ $n })
list-empty-screener-title = Nikt nie czeka
list-empty-screener-line = Poczta od osób, których nie znasz, czeka tu na Twoją odpowiedź.
list-empty-scheduled-line = Wiadomości wysyłane później czekają tu, aż wyjdą.
list-empty-reminders-line = Naciśnij H i wybierz „Przypomnij, jeśli brak odpowiedzi”, aby dowiedzieć się, gdy nikt nie odpowie.
list-empty-line = Tu pojawią się wątki.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Nic nieprzeczytanego.
        [one] { $count } nieprzeczytany wątek.
        [few] { $count } nieprzeczytane wątki.
        [many] { $count } nieprzeczytanych wątków.
       *[other] { $count } nieprzeczytanego wątku.
    }
list-idle-drafts-line = Rozpoczęte wiadomości czekają tu, aż je wyślesz.
# Beside the J and K keys: they move through the list.
list-idle-move = Przeglądaj
# Beside the Return key: it opens the conversation.
list-idle-open = Otwórz

## Inbox Zero

list-inbox-zero = Inbox Zero.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Naciśnij
list-undo-after = aby cofnąć
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Zaplanowane
list-mailbox-trash = Kosz
list-mailbox-spam = Spam
list-mailbox-inbox = Odebrane
list-mailbox-drafts = Wersje robocze
list-mailbox-sent = Wysłane
list-mailbox-done = Gotowe

## The list's sections

list-section-senders = NOWI NADAWCY
list-section-starred = OZNACZONE GWIAZDKĄ
list-section-rest = CAŁA RESZTA

## Dragging threads

list-drag-other-account = Te wątki należą do innego konta, a to konto nie może ich przyjąć.
list-drag-already-in-inbox = Już w Odebranych.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Ja

## Screen readers

list-filters-a11y = Filtr
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Nieprzeczytane
list-row-starred-a11y = Oznaczone gwiazdką
list-row-draft = Wersja robocza
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } i { $n } inna osoba
        [few] { $sender } i { $n } inne osoby
        [many] { $sender } i { $n } innych osób
       *[other] { $sender } i { $n } innej osoby
    }
list-row-snoozed-a11y = Odłożone do { $when }
list-row-reminder-a11y = Wróci { $when }, jeśli nikt nie odpowie
list-row-messages-a11y =
    { $n ->
        [one] { $n } wiadomość
        [few] { $n } wiadomości
        [many] { $n } wiadomości
       *[other] { $n } wiadomości
    }
list-row-group-a11y = Grupa
list-group-count-more-a11y = { $n } lub więcej
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Wróć do Odebranych
list-group-done-title =
    { $n ->
        [one] Oznaczyć { $n } wątek jako gotowy?
        [few] Oznaczyć { $n } wątki jako gotowe?
        [many] Oznaczyć { $n } wątków jako gotowe?
       *[other] Oznaczyć { $n } wątku jako gotowe?
    }
list-group-trash-title =
    { $n ->
        [one] Przenieść { $n } wątek do kosza?
        [few] Przenieść { $n } wątki do kosza?
        [many] Przenieść { $n } wątków do kosza?
       *[other] Przenieść { $n } wątku do kosza?
    }
list-group-ask-starred = Z gwiazdką: { $n }.
list-group-ask-older = Starsze wątki z tym nadawcą zostaną.
list-row-invite-a11y = Zaproszenie
list-row-attachments-a11y = Załączniki
list-row-note-a11y = Notatka: { $note }
list-loading-a11y = Wczytywanie poczty
list-loading-more-a11y = Wczytywanie kolejnych wątków

list-duplicate-also-in = Także w { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Wszystkie pliki
files-kind-image = Obrazy
files-kind-pdf = PDF-y
files-kind-document = Dokumenty
files-kind-sheet = Arkusze
files-kind-slides = Prezentacje
files-kind-video = Wideo
files-kind-audio = Audio
files-kind-archive = Pliki ZIP
files-kind-invite = Zaproszenia
files-kind-code = Kod
files-kind-other = Inne pliki
files-anyone = Ktokolwiek
files-you = Ja
files-find = Znajdź plik
files-kinds-a11y = Typ pliku
files-senders-a11y = Od
files-since = Pliki od { $date }
files-everything = Wszystkie pliki
files-kept = Pliki z zachowanej poczty każdego konta
files-keep-more = Zachowaj starszą pocztę
files-downloading = Starsza poczta wciąż się pobiera.
files-empty = Jeszcze nie ma plików
files-empty-line = Pliki, które wysłano i odebrano.
files-empty-match = Brak pasujących plików
files-show-all = Pokaż wszystkie pliki
files-save-all = Zapisz wszystkie
files-clear = Wyczyść
files-picked = { $n ->
    [one] Wybrano 1 plik
    [few] Wybrano { $n } pliki
    [many] Wybrano { $n } plików
   *[other] Wybrano { $n } pliku
}
files-saved = { $n ->
    [one] Zapisano 1 plik w { $folder }.
    [few] Zapisano { $n } pliki w { $folder }.
    [many] Zapisano { $n } plików w { $folder }.
   *[other] Zapisano { $n } pliku w { $folder }.
}
