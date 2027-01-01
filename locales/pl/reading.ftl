# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Gotowe
reading-delete = Usuń
reading-mark-done = Oznacz jako gotowe
reading-snooze = Odłóż
reading-star = Oznacz gwiazdką
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = Przeczytane
reading-word-unread = Nieprzeczytane
reading-word-move = Przenieś
reading-remove-star = Usuń gwiazdkę
reading-labels = Etykiety
reading-tags = Znaczniki
reading-move-to = Przenieś do
reading-move-to-trash = Przenieś do kosza
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Odrzuć wersję roboczą
reading-more-actions = Więcej czynności
reading-back-to-list = Wróć do listy
reading-toggle-list = Pokaż lub ukryj listę wiadomości
reading-edit-draft = Edytuj wersję roboczą
reading-edit-draft-tip = Otwórz tę wersję roboczą w edytorze
reading-previous-thread = Poprzedni wątek
reading-next-thread = Następny wątek

# The bar that finds words in the open conversation.
reading-find-placeholder = Znajdź w tym wątku
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } z { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } z { $total }+
reading-find-none = Brak wyników
reading-find-previous = Poprzedni wynik
reading-find-next = Następny wynik
reading-find-close = Zamknij
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = Pokaż wyniki w zwiniętym tekście

## A message's header

reading-reply-to-message = Odpowiedz na tę wiadomość
reading-reply-all-to-message = Odpowiedz wszystkim na tę wiadomość
reading-forward-message = Przekaż dalej tę wiadomość
reading-text-size = Rozmiar tekstu
reading-message-actions = Więcej czynności dla tej wiadomości
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Do: { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = do: { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = do: { $first }, { $second } i jeszcze { $n }
reading-to-you = do ciebie
reading-to-undisclosed = do nieujawnionych odbiorców
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = ja
# The sender, when it is one of the user's own addresses without a name.
reading-me = Ja

## The details card under a message's header

reading-field-from = Od
reading-field-to = Do
reading-field-cc = DW
reading-field-reply-to = Odpowiedź do
reading-field-date = Data
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Od: { $value }
reading-copied-to = Do: { $value }
reading-copied-cc = DW: { $value }
reading-copied-reply-to = Odpowiedź do: { $value }
reading-copied-date = Data: { $value }
# A pill beside the user's own address.
reading-you = Ty
reading-copied = Skopiowano
reading-copy-all = Kopiuj wszystko
reading-copy-address = Kopiuj adres
reading-copy-date = Kopiuj datę
reading-code = Kod weryfikacyjny
reading-copy-code = Kopiuj kod

## Attachments

reading-quick-look = Szybki przegląd
reading-show-in-folder = Pokaż w folderze
reading-add-to-calendar = Dodaj do kalendarza
reading-event-all-day = Cały dzień
reading-event-range = { $start } – { $end }
reading-event-cancelled = Odwołane
reading-event-join = Dołącz
reading-event-copy-phone = Kopiuj numer
reading-saved = Zapisano
reading-save-ask = Zapisz…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Zapisano w: { $folder }
reading-save-to = Zapisz w: { $folder }
reading-save-all = Zapisz wszystkie
reading-save-picked = Zapisz { $n }
reading-files-dragged = { $n ->
    [one] 1 plik
    [few] { $n } pliki
    [many] { $n } plików
   *[other] { $n } pliku
}
reading-save-all-to = Zapisz wszystkie w folderze { $folder }
reading-drag-not-ready = { $name } wciąż się pobiera. Przeciągnij go ponownie za chwilę.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = PLIK
reading-attachments-need-account = Załączniki wymagają połączonego konta.
reading-preview-failed = Nie udało się wyświetlić podglądu pliku: { $error }
reading-save-failed = Nie udało się zapisać załącznika: { $error }
reading-ask-save-failed = Nie udało się zapytać, gdzie zapisać: { $error }
reading-download-failed = Nie udało się pobrać załącznika: { $error }
reading-image-failed = Nie udało się pobrać obrazu: { $error }
reading-open-not-what-it-says = Ten załącznik nie jest tym, na co wskazuje jego nazwa, więc nie został otwarty.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = Folder { $folder } nie istnieje, więc zapisano w Pobranych.

## The thread

reading-remove-label = Usuń etykietę
reading-remove-tag = Usuń znacznik
reading-in-trash-own-server = W koszu. Twój serwer poczty może ją po pewnym czasie usunąć.
reading-in-trash-gmail = W koszu. Gmail usunie ją trwale po 30 dniach.
reading-restore = Przywróć
reading-in-spam = Ta wiadomość jest w spamie. Uważaj na jej linki i załączniki.
reading-not-spam = To nie spam
reading-unsubscribe = Wypisz się
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Otwiera { $host } w przeglądarce, aby wypisać się z listy
reading-unsubscribe-opens-page = Otwiera stronę listy w przeglądarce, aby wypisać się z listy
reading-unsubscribe-prepares = Przygotowuje wiadomość z prośbą o wypisanie do wysłania
reading-unsubscribe-invalid = Adres wypisania z tej listy jest nieprawidłowy.
reading-unsubscribe-busy = Dokończ lub zamknij to, co piszesz, i ponownie kliknij Wypisz się.
reading-unsubscribe-asks = Prosi { $host } o wypisanie cię, bez otwierania strony
reading-unsubscribed = Wypisano
reading-unsubscribe-sent = Wysłano do { $host } prośbę o wypisanie cię.
reading-unsubscribe-refused = { $host } nie przyjmuje tej prośby. Kliknij ponownie Wypisz się, aby otworzyć stronę.
reading-expand-all = Rozwiń wszystko
reading-collapse-all = Zwiń wszystko
# The button on a reply's quoted history.
reading-quoted-show = Pokaż przyciętą treść
reading-quoted-hide = Ukryj rozwiniętą treść
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } wiadomość poza koszem
        [few] { $n } wiadomości poza koszem
        [many] { $n } wiadomości poza koszem
       *[other] { $n } wiadomości poza koszem
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } wiadomość poza spamem
        [few] { $n } wiadomości poza spamem
        [many] { $n } wiadomości poza spamem
       *[other] { $n } wiadomości poza spamem
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } usunięta wiadomość
        [few] { $n } usunięte wiadomości
        [many] { $n } usuniętych wiadomości
       *[other] { $n } usuniętej wiadomości
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } wiadomość w spamie
        [few] { $n } wiadomości w spamie
        [many] { $n } wiadomości w spamie
       *[other] { $n } wiadomości w spamie
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } wiadomość w koszu lub spamie
        [few] { $n } wiadomości w koszu lub spamie
        [many] { $n } wiadomości w koszu lub spamie
       *[other] { $n } wiadomości w koszu lub spamie
    }
reading-aside-show = Pokaż
reading-message-deleted = Usunięta
reading-message-in-spam = W spamie
reading-message-draft = Wersja robocza
reading-aside-hide = Ukryj
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } ukryta wiadomość
        [few] { $n } ukryte wiadomości
        [many] { $n } ukrytych wiadomości
       *[other] { $n } ukrytej wiadomości
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = od: { $names }
reading-senders-two = { $a } i { $b }
reading-senders-three = { $a }, { $b } i { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } i { $n } inna osoba
        [few] { $a }, { $b } i { $n } inne osoby
        [many] { $a }, { $b } i { $n } innych osób
       *[other] { $a }, { $b } i { $n } innej osoby
    }

## A message's body

reading-long-message = Ta wiadomość jest długa, więc jej reszta nie jest pokazana.
reading-show-whole-message = Pokaż całą wiadomość
reading-images-hidden = Zdalne obrazy są ukryte, aby chronić twoją prywatność.
reading-load-images = Wczytaj obrazy
reading-images-off = Obrazy są ukryte w widoku czytnika.
reading-show-images = Pokaż obrazy
reading-images-shown = Obrazy są pokazane w widoku czytnika.
reading-hide-images = Ukryj obrazy
reading-images-always-from = Zawsze od { $sender }
reading-images-unverified = Nimbra nie mogła zweryfikować tego nadawcy.
reading-images-failed = Ten e-mail nie przeszedł weryfikacji nadawcy, więc jego obrazy nie załadują się automatycznie.
# An image that is not shown, with its description.
reading-image-alt = Obraz: { $alt }
reading-no-content = Brak treści
reading-load-failed = Nie udało się wczytać tej wiadomości.
reading-message-gone = Tej wiadomości nie ma już na serwerze.
reading-show-failed = Nie udało się wyświetlić tej wiadomości.
reading-try-again = Spróbuj ponownie
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Streszczenie
reading-brief-from =
    { $n ->
        [one] z { $n } wiadomości
        [few] z { $n } wiadomości
        [many] z { $n } wiadomości
       *[other] z { $n } wiadomości
    }

## Notices

reading-no-html = Ta wiadomość nie ma wersji HTML do pokazania.
reading-original-unavailable = Widok oryginału nie jest dostępny w tym systemie.
reading-still-loading = Wiadomość wciąż się wczytuje. Spróbuj ponownie za chwilę.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Wydrukowano z Nimbry: { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Wątek · { $n } wiadomość
        [few] Wątek · { $n } wiadomości
        [many] Wątek · { $n } wiadomości
       *[other] Wątek · { $n } wiadomości
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Wiadomość { $place } z { $n }
reading-print-message = Wiadomość
reading-print-no-subject = (bez tematu)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = do: { $names }
reading-print-cc = dw: { $names }
reading-print-opened-pdf = Ten pulpit nie ma okna drukowania, więc otworzył się plik PDF. Wydrukuj go stamtąd.
reading-print-failed = Nie udało się przygotować stron do druku. Spróbuj ponownie za chwilę.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Ta wiadomość jest zbyt duża, by ją tu pokazać.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Podpisano
reading-smime-signed-encrypted = Podpisano i zaszyfrowano
reading-smime-unverified = Podpis niezweryfikowany
reading-smime-mismatch = Niezgodny podpisujący
reading-smime-invalid = Nieprawidłowy podpis
reading-smime-encrypted = Zaszyfrowano
reading-smime-locked = Nie można odszyfrować
reading-smime-trusted-detail = Podpis jest prawidłowy, a jego certyfikat jest zaufany. Wiadomość nie zmieniła się od podpisania.
reading-smime-unverified-detail = Podpis jest prawidłowy, ale jego certyfikat pochodzi od wystawcy, który nie jest zaufany na tym { -device }.
reading-smime-mismatch-detail = Podpis jest prawidłowy, ale jego certyfikat dotyczy innego adresu niż adres nadawcy.
reading-smime-invalid-detail = Wiadomość zmieniła się po podpisaniu albo podpis jest uszkodzony.
reading-smime-encrypted-detail = Ta wiadomość została zaszyfrowana dla ciebie i odszyfrowana na tym { -device }.
reading-smime-locked-detail = Ta wiadomość jest zaszyfrowana dla certyfikatu, którego nie ma na tym { -device }. Zaimportuj go w Ustawieniach, aby ją przeczytać.
reading-openpgp-unverified = Podpisano, klucz niezweryfikowany
reading-openpgp-trusted-detail = Podpis jest prawidłowy, a ten klucz OpenPGP został przez ciebie zweryfikowany. Wiadomość nie zmieniła się od podpisania.
reading-openpgp-unverified-detail = Podpis jest prawidłowy. Aby mieć pewność, że klucz należy do nadawcy, porównaj z nadawcą odcisk klucza, a potem oznacz klucz jako zweryfikowany w Ustawieniach.
reading-openpgp-mismatch-detail = Podpis jest prawidłowy, ale jego klucz OpenPGP dotyczy innego adresu niż adres nadawcy.
reading-openpgp-locked-detail = Ta wiadomość jest zaszyfrowana za pomocą OpenPGP. Dodaj swój klucz OpenPGP w Ustawieniach, aby ją przeczytać.
reading-openpgp-changed = Klucz OpenPGP dla { $address } się zmienił. Zanim mu zaufasz, sprawdź z właścicielem adresu, że nowy odcisk należy do niego.
reading-openpgp-changed-before = Wcześniej: { $fingerprint }
reading-openpgp-changed-now = Teraz: { $fingerprint }
reading-openpgp-attached-key = Do tej wiadomości dołączono klucz OpenPGP. Dodaj go, aby pisać do jego właściciela w sposób zaszyfrowany.
reading-openpgp-add-key = Dodaj klucz
reading-openpgp-key-added = Dodano klucz OpenPGP dla { $address }.
reading-openpgp-key-not-added = Nie udało się dodać tego klucza.

reading-view-eml = Pokaż źródło
reading-source-title = Źródło wiadomości
reading-source-tab-full = Cała wiadomość
reading-source-tab-headers = Nagłówki
reading-source-copy-eml = Kopiuj źródło
reading-source-copy-headers = Kopiuj nagłówki
reading-source-save-eml = Zapisz źródło
reading-source-loading = Wczytywanie źródła…
reading-source-unavailable = Źródło nie jest dostępne dla tej wiadomości.
reading-source-failed = Nie udało się wczytać źródła: { $error }
reading-source-truncated = Pokazano pierwsze 256 KB, aby zachować płynność. Użyj Kopiuj źródło lub Zapisz źródło, aby uzyskać pełną wiadomość.
reading-source-too-large = Ta wiadomość ma więcej niż 10 MB, więc nie została skopiowana do schowka. Użyj Zapisz źródło.
reading-source-copied = Skopiowano źródło
reading-source-saved = Zapisano: { $name }
notes-add = Dodaj notatkę
notes-edit = Edytuj notatkę
notes-placeholder = Napisz notatkę dla siebie…
notes-save = Zapisz notatkę
notes-delete = Usuń notatkę
notes-deleted = Notatka usunięta


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = Odpowiedz później
reply-later-remove = Usuń z Odpowiedz później
reply-later-added = { $n ->
    [one] Dodano do Odpowiedz później
    [few] Dodano { $n } do Odpowiedz później
    [many] Dodano { $n } do Odpowiedz później
   *[other] Dodano { $n } do Odpowiedz później
}
reply-later-removed = { $n ->
    [one] Usunięto z Odpowiedz później
    [few] Usunięto { $n } z Odpowiedz później
    [many] Usunięto { $n } z Odpowiedz później
   *[other] Usunięto { $n } z Odpowiedz później
}
# Over the pile's list.
reply-later-count = { $n ->
    [one] 1 do odpowiedzi
    [few] { $n } do odpowiedzi
    [many] { $n } do odpowiedzi
   *[other] { $n } do odpowiedzi
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = Odpowiadaj po kolei
reply-later-skip = Pomiń
reply-later-stop = Zatrzymaj
reply-later-all-answered = Na wszystko odpowiedziano
reply-later-empty-title = Nic do odpowiedzi
reply-later-empty-line = Wątki dodane do Odpowiedz później czekają tutaj.

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = Wiadomość od { $sender }, { $when }
reading-message-draft-a11y = Wersja robocza od { $sender }, { $when }
reading-attachments-a11y = Załączniki
reading-more-files = +{ $n } więcej
reading-more-files-a11y =
    { $n ->
        [one] Pokaż { $n } załącznik więcej
        [few] Pokaż { $n } załączniki więcej
        [many] Pokaż { $n } załączników więcej
       *[other] Pokaż { $n } załącznika więcej
    }
reading-labels-a11y = Etykiety

reading-also-in = Także w { $accounts }

screener-ask = { $name } pisze do Ciebie po raz pierwszy. Przyjmować pocztę od tego nadawcy?
screener-yes = Przyjmij
screener-no = Zablokuj
screener-yes-tip = Przyjmij: poczta od tego nadawcy będzie trafiać do Odebranych
screener-no-tip = Zablokuj: poczta od tego nadawcy będzie trafiać do Zablokowanych
screener-let-in = { $name } może już do Ciebie pisać
screener-offline = Jesteś offline. Zablokowanie nadawcy wymaga połączenia.
screener-not-saved = Nie udało się zmienić tego ustawienia.
scam-careful = Uważaj na tę wiadomość.
scam-title = Ta wiadomość może być oszustwem
scam-title-company = Ta wiadomość może nie być od { $company }
scam-look-alike = Wiadomość przyszła z { $domain }. Wygląda to jak { $like }, ale to inna witryna.
scam-name-in-domain = Wiadomość przyszła z { $domain }. Używa to nazwy { $like }, ale to inna witryna.
scam-other-ending = Wiadomość przyszła z { $domain }, a nie z { $like }.
scam-claims-company = Nazwa nadawcy to „{ $name }”, ale wiadomość przyszła z { $domain }.
scam-personal-mailbox = Nazwa nadawcy to „{ $name }”, ale wiadomość przyszła z prywatnej skrzynki { $address }.
scam-unreadable-sender = Nazwa nadawcy to „{ $name }”, ale jego adresu nie da się odczytać.
scam-hosted-page = Link prowadzi do { $opens }, usługi, w której każdy może utworzyć stronę.
scam-link-mismatch = Link pokazuje { $shown }, ale otwiera { $opens }.
scam-link-look-alike = Link pokazuje { $shown }, ale otwiera { $opens }, co tylko wygląda jak ta sama witryna.
scam-opens-look-alike = Link otwiera { $opens }, co ma przypominać { $like }.
scam-number-link = Link otwiera sam adres liczbowy, { $opens }.
scam-known-name = { $name } zwykle pisze z { $usual }, a nie z { $address }.
scam-failed-checks = Wiadomość podaje się za wysłaną z { $domain }, ale nie przeszła kontroli, które by to potwierdziły.
scam-address-in-name = Nazwa nadawcy pokazuje adres e-mail, który do niego nie należy: { $name }.
scam-risky-file = Plik { $name } może zaszkodzić Twojemu komputerowi.
scam-replies-elsewhere = Odpowiedzi trafiają na inny adres, { $address }.
scam-first-from-domain = Zwykle nie dostajesz poczty z { $domain }.
scam-nameless = Wiadomość przyszła z { $domain }, ale jej linki prowadzą do { $opens }, a treść nie wspomina o żadnym z nich.
scam-hidden-text = Wiadomość ukrywa dużo tekstu, co jest sztuczką na ominięcie filtrów spamu.
scam-impossible-address = Adres nadawcy, { $address }, nie może być prawdziwy.
scam-odd-letters = W „{ $text }” ukryto niewidoczne lub łudząco podobne litery.
scam-your-name = Nazwa nadawcy to { $name }, czyli Twoja, ale wiadomość przyszła skądinąd.
scam-mailbox-notice = Wiadomość dotyczy Twojej skrzynki, ale nic nie wskazuje, że wysłał ją Twój dostawca poczty.
scam-greets-by-address = Wiadomość zwraca się do Ciebie adresem e-mail, a nie imieniem.
scam-only-picture = Wiadomość to tylko obraz i nic nie potwierdza, kto ją wysłał.
scam-to-spam = Przenieś do spamu
scam-trust = Ufaj temu nadawcy
scam-link-title = Ten link prowadzi gdzie indziej
scam-link-detail = W tekście jest { $shown }, ale link otwiera { $opens }.
scam-link-stay = Nie otwieraj
scam-link-open = Otwórz mimo to

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = Historia: { $name }
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = Pokaż wszystkie
reading-person-none = Brak innych wątków
reading-person-about = O nadawcy
reading-person-count =
    { $n ->
        [one] { $n } inny wątek
        [few] { $n } inne wątki
        [many] { $n } innych wątków
       *[other] { $n } innego wątku
    }
reading-person-count-over = Ponad { $n } innych wątków
reading-person-show-in = Zawsze pokazuj w
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }: { $text }
