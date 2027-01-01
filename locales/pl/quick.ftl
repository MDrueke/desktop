## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } wątek
        [few] { $n } wątki
        [many] { $n } wątków
       *[other] { $n } wątku
    }
# Everything was as the action would set it.
quick-nothing = { $name }: nie ma nic do zmiany.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } pozostał bez zmian: { $why }.
        [few] { $n } pozostały bez zmian: { $why }.
        [many] { $n } pozostało bez zmian: { $why }.
       *[other] { $n } pozostało bez zmian: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
        [one] konto { $accounts } nie ma folderu „{ $folder }”
       *[other] konta { $accounts } nie mają folderu „{ $folder }”
    }
quick-no-tag =
    { $count ->
        [one] konto { $accounts } nie ma etykiety „{ $tag }”
       *[other] konta { $accounts } nie mają etykiety „{ $tag }”
    }
quick-not-connected =
    { $count ->
        [one] konto { $accounts } nie jest połączone
       *[other] konta { $accounts } nie są połączone
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] foldery konta { $accounts } nie są jeszcze znane, otwórz je raz
       *[other] foldery kont { $accounts } nie są jeszcze znane, otwórz każde z nich raz
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = w Wersjach roboczych, Spamie lub Koszu
# Reminders are kept with the mail on this computer.
quick-no-reminders = poczty przechowywanej na tym { -device } nie można otworzyć, więc nic by ich nie przywróciło
# Several account names.
quick-two = { $one } i { $two }
quick-more = { $one }, { $two } i jeszcze { $n }

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Nowa
quick-edit = Edytuj
quick-delete = Usuń
quick-delete-question = Usunąć „{ $name }”?
# The page's title.
quick-title-new = Nowa szybka akcja
quick-title-edit = Edytuj szybką akcję
quick-name = Nazwa
# An example of a name.
quick-name-placeholder = Newslettery
quick-key = Klawisz
quick-key-detail = Działa na otwarty wątek lub na zaznaczone wątki.
quick-key-clear = Usuń klawisz
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } jest teraz używany przez: { $names }. Zapisanie go przejmie.
# The heading over the steps below.
quick-steps = Kroki
quick-step-read = Przeczytane lub nieprzeczytane
quick-step-star = Gwiazdka
quick-step-add-tags = Dodaj etykiety
quick-step-remove-tags = Usuń etykiety
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Przypomnij mi
quick-no-reminder = Bez przypomnienia
quick-remind-detail = Wątek opuści skrzynkę odbiorczą i wtedy wróci.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Odłóż: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Następnie
# A step's options; the first leaves the conversation as it is.
quick-as-is = Bez zmian
quick-mark-read = Oznacz jako przeczytane
quick-mark-unread = Oznacz jako nieprzeczytane
quick-star-on = Oznacz gwiazdką
quick-star-off = Usuń gwiazdkę
quick-choose-tag = Wybierz etykietę…
quick-no-tags = Nie ma jeszcze etykiet
quick-all-tags = Nie ma innych etykiet
# The ✕ on a tag in the list.
quick-tag-off = Usuń „{ $tag }” z listy
quick-then-stay = Zostaw na miejscu
quick-then-archive = Archiwizuj
quick-then-move = Przenieś
quick-folder = Folder
quick-folder-detail = Wyszukiwany po nazwie na koncie każdego wątku.
quick-choose-folder = Wybierz folder…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Nie ma teraz na żadnym koncie: { $names }
quick-save = Zapisz
quick-needs = Potrzebna jest nazwa i co najmniej jeden krok.
# Its steps in a line, under its name.
quick-sum-add = Dodaj { $tags }
quick-sum-remove = Usuń { $tags }
quick-sum-move = Przenieś do { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Więcej: Ustawienia › Skróty
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Edytuj szybkie akcje…

quick-step-copy = Skopiuj też do
quick-copy-detail = Druga kopia, niezależnie od tego, gdzie trafi sama rozmowa.
quick-no-copy = Bez kopii
quick-sum-copy = Kopiuj do { $folder }
quick-one-folder = na { $accounts } e-mail może być tylko w jednym folderze, więc kopia by go przeniosła
quick-step-save = Zapisz załączniki w
quick-save-detail = Najpierw; Cofnij zostawia pliki na miejscu.
quick-save-off = Nie zapisuj
quick-save-gone = Obecnie brak na tym komputerze: { $folder }
quick-sum-save = Zapisz załączniki w { $folder }
quick-saving = { $name }: zapisywanie załączników…
quick-saved = Pliki zapisane w { $folder }: { $n }. Cofnij je tam zostawia.
quick-saved-before = Załączniki są już w { $folder }.
quick-no-files = Brak załączników do zapisania.
quick-saved-only = Lista zmieniła się w międzyczasie, więc pozostałych kroków nie wykonano.
quick-no-save-folder = folder „{ $folder }” jest nieosiągalny
quick-not-saved = nie udało się zapisać „{ $file }” ({ $error })
quick-not-read = nie udało się odczytać załączników ({ $error })
quick-locked = zaszyfrowane i nie można tego tutaj otworzyć
