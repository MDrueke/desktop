# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Nowa wiadomość
compose-reply = Odpowiedź
compose-pill-draft = Wersja robocza

# Fields
compose-from = Od
compose-from-tip = Wyślij z innego adresu
compose-add-account = Dodaj konto
compose-to = Do
compose-cc = DW
compose-bcc = UDW
compose-subject = Temat
compose-body-placeholder = Napisz wiadomość…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = DW UDW
compose-add-cc-bcc = Dodaj DW i UDW
compose-hide-cc-bcc = Ukryj DW i UDW
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = Pokaż pola adresów
compose-hide-addresses = Ukryj pola adresów
compose-moving-attachments = Przenoszenie załączników…

# The formatting toolbar (tooltips).
compose-format-bold = Pogrubienie
compose-format-italic = Kursywa
compose-format-underline = Podkreślenie
compose-format-link = Link
compose-format-bullets = Lista punktowana
compose-format-numbers = Lista numerowana
compose-format-quote = Cytat
compose-format-clear = Wyczyść formatowanie

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Wysuń
compose-dock = Pod wątkiem
compose-open-window = Otwórz w osobnym oknie
compose-close = Zamknij
compose-back-into-window = Z powrotem do okna

# Attachments
compose-attach = Załącz
compose-attach-files = Załącz pliki
compose-preview-file = Podgląd
compose-remove-file = Usuń
compose-files-fold = Pokaż jeden wiersz
compose-files-unfold = Pokaż wszystkie załączniki
compose-no-folders = Nie można załączać folderów. Najpierw je spakuj.
compose-too-large = Załączniki mogą mieć łącznie 25 MB.
compose-paste-picture-failed = Nie udało się wkleić obrazu.
compose-paste-file-failed = Nie udało się odczytać skopiowanego pliku.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Wysyłanie…
compose-status-saving = Zapisywanie…
compose-status-saved = Zapisano w wersjach roboczych
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = Zapisano lokalnie
compose-status-sample = Tryb przykładowy: nic nie jest wysyłane.
# The account it would be sent from is signed out.
compose-status-signed-out = Zaloguj się ponownie, aby wysłać.
compose-status-drop = Upuść tu pliki, aby je załączyć.
compose-discard-draft = Odrzuć wersję roboczą
compose-send-later = Wyślij później
compose-send-later-tip = Wysyłane przez Nimbrę na tym { -device }, gdy jest uruchomiona
compose-send = Wyślij

# Asked when a composer with something written is closed.
compose-save-title = Zapisać wersję roboczą?
compose-save-detail = Zachowaj ją w wersjach roboczych, by dokończyć później, albo odrzuć napisany tekst.
compose-discard = Odrzuć
compose-cancel = Anuluj
compose-save-draft = Zapisz wersję roboczą

# Notices and errors
compose-draft-discarded = Odrzucono wersję roboczą
compose-draft-saved = Zapisano wersję roboczą
compose-desk-busy = Najpierw dokończ wiadomość w tamtym oknie, a potem wstaw tę z powrotem.
compose-not-connected = To konto nie jest jeszcze połączone. Spróbuj ponownie za chwilę.
compose-sample-mode-drafts = Tryb przykładowy: wersje robocze nie są zapisywane.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Nie zapisano wersji roboczej: { $error }
compose-not-deleted = Nie usunięto wersji roboczej: { $error }
compose-from-not-changed = Nie zmieniono nadawcy: nie udało się odczytać załączników ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = „{ $subject }” wymaga uwagi: { $error }
compose-still-saving = Ta wersja robocza wciąż się zapisuje. Spróbuj ponownie za chwilę.
compose-draft-deleted-elsewhere = Ta wersja robocza została usunięta na innym urządzeniu. Pisz dalej, aby zapisać ją jako nową.
compose-draft-gone-on-send = Nie wysłano: ta wersja robocza została wysłana lub usunięta na innym urządzeniu. Wyślij ponownie, aby wysłać ją jako nową wiadomość.
compose-sent-elsewhere = Ta wiadomość została już wysłana z innego urządzenia. Pisz dalej, aby zapisać zmiany jako nową wersję roboczą.
compose-forwarded-gone = Przekazywanej wiadomości nie ma już na serwerze, więc jej załączniki zostały usunięte. Wyślij swoją wiadomość bez nich albo przekaż wiadomość ponownie z miejsca, w którym jest teraz.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Wklej lub napisz kod HTML podpisu
compose-editor-signature-tip = Wybierz podpis
compose-editor-quote-remove = Usuń cytat
compose-editor-signature-add = Dodaj podpis
compose-editor-signature-edited = Edytowano
compose-editor-quote-tip = Pokaż cytowaną wiadomość
compose-editor-label = Wiadomość
compose-editor-link-placeholder = Wklej lub wpisz link i naciśnij { $os ->
        [macos] Return
       *[other] Enter
    }
compose-smime-sign = Podpisz swoim certyfikatem
compose-smime-signed = Podpisano twoim certyfikatem
compose-smime-encrypt = Zaszyfruj
compose-smime-encrypted = Zaszyfrowano dla odbiorców
compose-smime-no-certificate = Ta wiadomość ma być podpisana lub zaszyfrowana, ale to konto nie ma certyfikatu na tym { -device }. Wyłącz obie opcje albo zaimportuj certyfikat w Ustawieniach.
compose-smime-missing =
    { $count ->
        [one] Nie można zaszyfrować dla { $addresses }: nie ma jeszcze certyfikatu dla tego adresu. Przyniesie go podpisana wiadomość z tego adresu.
        [few] Nie można zaszyfrować dla { $addresses }: nie ma jeszcze certyfikatów dla tych adresów. Przyniesie je podpisana wiadomość z każdego z nich.
        [many] Nie można zaszyfrować dla { $addresses }: nie ma jeszcze certyfikatów dla tych adresów. Przyniesie je podpisana wiadomość z każdego z nich.
       *[other] Nie można zaszyfrować dla { $addresses }: nie ma jeszcze certyfikatów dla tych adresów. Przyniesie je podpisana wiadomość z każdego z nich.
    }
compose-openpgp-sign = Podpisz swoim kluczem OpenPGP
compose-openpgp-signed = Podpisano twoim kluczem OpenPGP
compose-openpgp-attach-key = Dołącz mój klucz publiczny
compose-openpgp-key-attached = Twój klucz publiczny jest dołączony
compose-openpgp-key-not-attached = Nie udało się dołączyć twojego klucza publicznego.
compose-openpgp-no-key = Ta wiadomość ma być podpisana lub zaszyfrowana, ale to konto nie ma klucza OpenPGP na tym { -device }. Wyłącz obie opcje albo dodaj klucz w Ustawieniach.
compose-openpgp-missing =
    { $count ->
        [one] Nie można zaszyfrować dla { $addresses }: nie ma jeszcze klucza OpenPGP dla tego adresu.
        [few] Nie można zaszyfrować dla { $addresses }: nie ma jeszcze kluczy OpenPGP dla tych adresów.
        [many] Nie można zaszyfrować dla { $addresses }: nie ma jeszcze kluczy OpenPGP dla tych adresów.
       *[other] Nie można zaszyfrować dla { $addresses }: nie ma jeszcze kluczy OpenPGP dla tych adresów.
    }
compose-openpgp-find =
    { $count ->
        [one] Znajdź klucz
        [few] Znajdź klucze
        [many] Znajdź klucze
       *[other] Znajdź klucze
    }
compose-openpgp-finding =
    { $count ->
        [one] Szukam klucza…
        [few] Szukam kluczy…
        [many] Szukam kluczy…
       *[other] Szukam kluczy…
    }
compose-openpgp-none-on-domain =
    { $count ->
        [one] Domena tego adresu nie publikuje klucza. Możesz poszukać w keys.openpgp.org, który dowie się wtedy, czyjego klucza szukasz.
        [few] Domeny tych adresów nie publikują kluczy. Możesz poszukać w keys.openpgp.org, który dowie się wtedy, czyich kluczy szukasz.
        [many] Domeny tych adresów nie publikują kluczy. Możesz poszukać w keys.openpgp.org, który dowie się wtedy, czyich kluczy szukasz.
       *[other] Domeny tych adresów nie publikują kluczy. Możesz poszukać w keys.openpgp.org, który dowie się wtedy, czyich kluczy szukasz.
    }
compose-openpgp-none-on-server =
    { $count ->
        [one] keys.openpgp.org też nie ma klucza dla tego adresu. Poproś o przesłanie klucza albo wyłącz Zaszyfruj.
        [few] keys.openpgp.org też nie ma kluczy dla tych adresów. Poproś o przesłanie kluczy albo wyłącz Zaszyfruj.
        [many] keys.openpgp.org też nie ma kluczy dla tych adresów. Poproś o przesłanie kluczy albo wyłącz Zaszyfruj.
       *[other] keys.openpgp.org też nie ma kluczy dla tych adresów. Poproś o przesłanie kluczy albo wyłącz Zaszyfruj.
    }
compose-openpgp-search-server = Szukaj w keys.openpgp.org
compose-openpgp-search-failed = Wyszukiwanie nie powiodło się: { $error }
compose-openpgp-found = Znaleziono klucze. Możesz teraz wysłać wiadomość zaszyfrowaną.
compose-format-undo = Cofnij
compose-format-redo = Ponów
compose-format-font = Czcionka
compose-format-size = Rozmiar
compose-format-strikethrough = Przekreślenie
compose-format-color = Kolor tekstu
compose-format-align = Wyrównaj
compose-format-outdent = Zmniejsz wcięcie
compose-format-indent = Zwiększ wcięcie
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Stała szerokość
compose-font-wide = Szeroka
compose-font-narrow = Wąska
compose-size-small = Mały
compose-size-normal = Normalny
compose-size-large = Duży
compose-size-huge = Ogromny
compose-color-background = Kolor tła
compose-color-text = Kolor tekstu
compose-color-default = Kolor domyślny
compose-align-left = Wyrównaj do lewej
compose-align-center = Wyśrodkuj
compose-align-right = Wyrównaj do prawej
compose-editor-link-go = Przejdź do linku:
compose-editor-link-change = Zmień
compose-editor-link-remove = Usuń
compose-image-small = Mały
compose-image-fit = Najlepsze dopasowanie
compose-image-original = Oryginalny rozmiar
compose-image-full = Pełna szerokość
compose-image-beside = Obok tekstu
compose-image-inline = W tekście
compose-image-alt = Tekst alternatywny
compose-image-alt-edit = Edytuj tekst alternatywny
compose-image-alt-placeholder = Opisz obraz dla osób, które go nie widzą
compose-image-remove = Usuń
compose-forgot-attachment = Napisano „{ $word }”, ale nic nie jest załączone. Czy chcesz załączyć pliki?
compose-forgot-subject = Ta wiadomość nie ma tematu.
compose-add-subject = Dodaj temat
compose-send-anyway = Wyślij mimo to
compose-attachment-words = w załączniku, załącznik, załączniki, załączam, załączony, załączona
compose-answer-reply = Odpowiedz
compose-answer-reply-all = Odpowiedz wszystkim
compose-answer-forward = Przekaż dalej
compose-answer-tip = Odpowiedz, odpowiedz wszystkim lub przekaż dalej

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = Wiadomość
compose-toolbar-a11y = Formatowanie
compose-remove-recipient-a11y = Usuń { $address }
compose-attachments-a11y = Załączniki
compose-suggestions-a11y = Podpowiedzi
compose-signature-a11y = Podpis
compose-quoted-a11y = Cytowana wiadomość
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position } z { $count }
compose-suggestion-address-a11y = { $address }, { $position } z { $count }

compose-editor-quote-failed = Podgląd niedostępny. Cytat zostanie wysłany.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Szablony
compose-templates-search = Szukaj szablonów
compose-templates-none = Brak zapisanych szablonów
compose-templates-none-yet = Nie ma jeszcze szablonów. Utwórz szablon przyciskiem „Nowy szablon” w Ustawieniach › Pisanie albo poleceniem „Zapisz jako szablon” podczas pisania wiadomości.
compose-templates-save = Zapisz jako szablon…
compose-templates-manage = Zarządzaj szablonami…
compose-templates-save-title = Zapisz jako szablon
compose-templates-save-detail = Zapisuje temat i treść wiadomości. Odbiorcy, załączniki, podpis i cytowany tekst nie są zapisywane.
compose-templates-name = Nazwa szablonu
# The name a template gets when none is typed.
compose-templates-untitled = Bez nazwy
compose-templates-replace = Zastąp
compose-templates-do-save = Zapisz
compose-templates-replaces = Szablon o tej nazwie już istnieje. Zastąpić go?
# Under the name field until a name already used is typed.
compose-templates-replace-how = Aby zastąpić istniejący szablon, wpisz jego nazwę.
compose-templates-saved = Zapisano jako szablon „{ $name }”
compose-templates-empty = Napisz coś w wiadomości, aby zapisać ją jako szablon.
compose-templates-too-large = Za duże na szablon. Usuń obraz i spróbuj ponownie.
compose-templates-full = Możesz mieć najwyżej { $n } szablonów. Usuń jeden w Ustawieniach › Pisanie.
compose-templates-no-room = Brak miejsca na kolejne szablony. Usuń któryś w Ustawieniach › Pisanie.
compose-templates-taken = Inny szablon ma już tę nazwę.
scam-reply-note = Tę wiadomość wysłano od { $name } <{ $address }>, ale odpowiedzi trafiają na { $reply }, adres, na który nigdy nie pisano z tego konta.
scam-reply-warned = Wiadomość, na którą odpowiadasz, może być oszustwem. Odpowiedź trafiłaby na { $reply }, adres, na który nigdy nie pisano z tego konta, a nie na { $address }.
scam-reply-instead = Odpowiedz zamiast tego na { $address }
