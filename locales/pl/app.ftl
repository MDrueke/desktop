# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Pokaż
app-cancel = Anuluj
app-settings-window = Ustawienia

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra nie mogła odczytać twoich danych logowania z { -secrets }. Nic nie usunięto, a logowanie pozostaje aktywne. Spróbuj ponownie i zezwól na dostęp, jeśli { $os ->
        [linux] twoje środowisko pulpitu
       *[other] { -os }
    } o to poprosi.
app-keychain-waiting = { $os ->
        [linux] Twoje środowisko pulpitu
       *[other] { -os }
    } może prosić o hasło lub pozwolenie, być może za innym oknem. Nimbra będzie kontynuować, gdy tylko dostanie odpowiedź.
app-store-unavailable = Nimbra nie mogła otworzyć danych zapisanych na tym { -device }. Nic nie usunięto. Zezwól na dostęp do { $os ->
        [macos] pęku kluczy
        [windows] Menedżera poświadczeń
       *[linux] bazy kluczy
    } i otwórz Nimbrę ponownie.
app-keyring-unavailable = Nimbra nie może zapisać ani odczytać Twojego logowania: baza kluczy nie uruchomiła się. Zainstaluj lub uruchom taką, która udostępnia Secret Service, na przykład GNOME Keyring, KWallet lub KeePassXC, i spróbuj ponownie.

## Mailbox names, as titles.

app-view-all-inboxes = Wszystkie odebrane
app-view-inbox = Odebrane
app-view-primary = Osoby
app-view-updates = Powiadomienia
app-view-promotions = Newslettery
app-view-social = Społeczności
app-view-other = Inne
app-view-starred = Oznaczone gwiazdką
app-view-snoozed = Odłożone
app-view-reminders = Przypomnienia
app-view-screener = Gatekeeper
app-view-scheduled = Zaplanowane
app-view-files = Pliki
app-view-drafts = Wersje robocze
app-view-sent = Wysłane
app-view-done = Gotowe
app-view-all-mail = Wszystkie
app-view-archive = Archiwum
app-view-important = Ważne
app-view-spam = Spam
app-view-trash = Kosz
# Settings › Appearance › Mailbox names: what Apple Mail (junk) and Outlook (the others) call
# Spam, Sent and Trash. Use the words those apps have in your language.
app-view-junk = Niechciane
app-view-junk-email = Wiadomości-śmieci
app-view-sent-items = Elementy wysłane
app-view-deleted-items = Elementy usunięte
app-view-search = Wyszukiwanie
# A label whose name is not known yet.
app-view-label = Etykieta
app-view-blocked = Zablokowane

## Search fields.

app-search-placeholder = Szukaj w poczcie
app-finder-placeholder = Szukaj wiadomości, osób i tematów
app-palette-placeholder = Wpisz polecenie, skrzynkę lub słowa do wyszukania
app-label-name = Nazwa etykiety

## Notices.

app-list-changed = Lista w międzyczasie się zmieniła, więc nic nie zrobiono.
# { $whose } is the account’s address.
app-other-sign-in-expired = Logowanie do { $whose } wygasło. Przełącz się na to konto, aby połączyć je ponownie.
app-another-sign-in-expired = Logowanie do innego konta wygasło. Przełącz się na nie, aby połączyć je ponownie.
app-portable-unguarded = Nimbra nie mogła ograniczyć dostępu do swoich folderów na tym dysku tylko do Ciebie. Inne osoby korzystające z tego komputera mogą je otwierać i zmieniać.
app-microsoft-expired = Twoje logowanie Microsoft wygasło. Zaloguj się ponownie, aby kontynuować.
app-password-refused = Serwer przestał przyjmować hasło tego konta. Zaloguj się ponownie, aby kontynuować.
app-token-refused = Serwer przestał przyjmować token API tego konta. Zaloguj się ponownie, aby kontynuować.
app-google-expired = Twoje logowanie Google wygasło. Połącz się ponownie, aby kontynuować.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Usunąć na zawsze?
        [few] Usunąć { $n } wątki na zawsze?
        [many] Usunąć { $n } wątków na zawsze?
       *[other] Usunąć { $n } wątku na zawsze?
    }
app-delete-forever-body = Zostaną trwale usunięte z serwera. Tego nie można cofnąć.
app-delete-forever = Usuń na zawsze
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Zezwolić aplikacji { $name }?
app-allow-assistant-body = { $name } chce używać narzędzi asystenta Nimbry. Ma dostęp tylko do kont, które włączysz w Ustawienia › Asystenci MCP, a Nimbra zapyta cię, zanim cokolwiek zostanie wysłane. Poczta, którą odczyta, trafia do dostawcy tego asystenta.
app-allow-assistant = Zezwól
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Wysłać wiadomość od asystenta { $name }?
app-assistant-send-body = Asystent { $name } napisał tę wiadomość z konta { $account }. Wyślij ją bez zmian albo najpierw ją edytuj. Po wysłaniu przez kilka sekund możesz to jeszcze cofnąć.
app-assistant-send = Wyślij
app-assistant-edit = Edytuj
app-assistant-send-new = nowy
app-assistant-send-from = Od
app-assistant-send-to = Do
app-assistant-send-cc = DW
app-assistant-send-bcc = UDW
app-assistant-send-subject = Temat
app-assistant-send-files = Pliki
app-assistant-delete-title = Usunąć tę wersję roboczą?
app-assistant-send-unknown = Nigdy nie pisano na adres { $people }.
app-assistant-send-in = Wysyłka za { $n } s
app-assistant-sending = Wysyłanie wiadomości od asystenta { $name }…
app-assistant-unsent = Nie wysłano. Wersja robocza nadal jest w Wersjach roboczych.
# Edit was pressed on an assistant's message while another one is being written in Nimbra.
app-assistant-edit-busy = Najpierw dokończ lub zamknij to, co jest otwarte w Nimbrze, a potem edytuj tę wiadomość.
# Edit was pressed on it, but its draft had been changed meanwhile: the composer shows that one.
app-assistant-edit-changed = Ta wersja robocza zmieniła się w międzyczasie. Oto jej obecna treść, bez zmian wprowadzonych przez ciebie w rozmowie.
# In the command palette, while an assistant's question waits in its own window: goes to it.
app-assistant-answer = Odpowiedz na pytanie asystenta
# How many people a message goes to, over a list too long to show whole. { $n } is 4 or more.
app-assistant-send-people =
    { $n ->
        [one] { $n } odbiorca
        [few] { $n } odbiorców
        [many] { $n } odbiorców
       *[other] { $n } odbiorcy
    }
app-assistant-filter-title = Pozwolić asystentowi { $name } dodać filtr?
app-assistant-filter-body = { $name } chce dodać ten filtr do konta { $account }. Od teraz będzie tam porządkować nową pocztę. Możesz go zmienić w Ustawienia › Filtry.
app-assistant-filter-delete-title = Pozwolić asystentowi { $name } usunąć filtr?
app-assistant-filter-delete-body = { $name } chce usunąć ten filtr z konta { $account }. Uporządkowana już poczta zostanie na swoim miejscu.
# An assistant asks to set up a smart mailbox or change a setting, which is shown below.
# { $name } is the assistant.
app-assistant-smart-title = Pozwolić asystentowi { $name } dodać inteligentną skrzynkę?
app-assistant-smart-body = { $name } chce dodać tę inteligentną skrzynkę do paska bocznego. Skrzynka tylko wyświetla pocztę i niczego nie przenosi.
app-assistant-smart-add = Dodaj inteligentną skrzynkę
app-assistant-smart-change-title = Pozwolić asystentowi { $name } zmienić inteligentną skrzynkę?
# { $mailbox } is the name it has now.
app-assistant-smart-change-body = { $name } chce zmienić skrzynkę „{ $mailbox }” w następujący sposób.
app-assistant-smart-delete-title = Pozwolić asystentowi { $name } usunąć inteligentną skrzynkę?
app-assistant-smart-delete-body = { $name } chce usunąć tę inteligentną skrzynkę. Wyświetlana w niej poczta zostanie na swoim miejscu.
# Before what else a smart mailbox lists: "Include messages from Trash".
app-assistant-smart-also = Dodatkowo
app-assistant-change = Zmień
app-assistant-setting-title = Pozwolić asystentowi { $name } zmienić ustawienie?
app-assistant-setting-body = { $name } chce zmienić to ustawienie. Możesz to cofnąć w Ustawieniach.
app-assistant-setting = Ustawienie
app-assistant-setting-now = Teraz
# Before the value the setting would have.
app-assistant-setting-then = Po zmianie
app-assistant-setting-on = Włączone
app-assistant-setting-off = Wyłączone
app-assistant-suggest-title = Pozwolić asystentowi { $name } zaproponować zmiany w tej wersji roboczej?
app-assistant-suggest-body = { $name } chce zaproponować zmiany w wiadomości „{ $subject }” na koncie { $account }. Zaakceptujesz je lub odrzucisz w wiadomości. Dopóki nie zamkniesz Nimbry, może czytać to, co piszesz w tej wersji roboczej, i proponować kolejne zmiany.
app-assistant-settings-title = { $n ->
        [1] Pozwolić asystentowi { $name } zmienić ustawienie?
        [few] Pozwolić asystentowi { $name } zmienić { $n } ustawienia?
       *[other] Pozwolić asystentowi { $name } zmienić { $n } ustawień?
    }
app-assistant-settings-body = { $n ->
        [1] { $name } chce zmienić to ustawienie. Możesz to cofnąć w Ustawieniach.
       *[other] { $name } chce zmienić te ustawienia, wszystkie naraz. Możesz to cofnąć w Ustawieniach.
    }
# A setting's value now, then the one an assistant would give it: "Off → On".
app-assistant-settings-change = { $from } → { $to }
# In place of a value: there is none, such as an action with no keys.
app-assistant-settings-none = Brak
# A keyboard shortcut an assistant would change. $action is what it does ("Archive").
app-assistant-settings-shortcut = Skrót: { $action }
app-assistant-settings-hide-sidebar = Ukryj pasek boczny
app-assistant-settings-hidden-mailboxes = Ukryte skrzynki
app-full-access-title = Jeszcze jedno uprawnienie
app-full-access-body = Trwałe usuwanie wymaga pełnego dostępu do poczty Google, o który Nimbra prosi dopiero wtedy, gdy jest potrzebny. Google otworzy się w przeglądarce, aby na to zezwolić; nic nie zostanie usunięte, dopóki tego nie zrobisz.
app-full-access-continue = Kontynuuj w przeglądarce
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Opróżnić spam?
       *[trash] Opróżnić kosz?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Wszystko w folderze Spam zostanie trwale usunięte z serwera. Tego nie można cofnąć.
            [few] Wszystko w folderze Spam zostanie trwale usunięte z serwera, we wszystkich { $n } kontach. Tego nie można cofnąć.
            [many] Wszystko w folderze Spam zostanie trwale usunięte z serwera, we wszystkich { $n } kontach. Tego nie można cofnąć.
           *[other] Wszystko w folderze Spam zostanie trwale usunięte z serwera, we wszystkich { $n } kontach. Tego nie można cofnąć.
        }
       *[trash] { $n ->
            [one] Wszystko w koszu zostanie trwale usunięte z serwera. Tego nie można cofnąć.
            [few] Wszystko w koszu zostanie trwale usunięte z serwera, we wszystkich { $n } kontach. Tego nie można cofnąć.
            [many] Wszystko w koszu zostanie trwale usunięte z serwera, we wszystkich { $n } kontach. Tego nie można cofnąć.
           *[other] Wszystko w koszu zostanie trwale usunięte z serwera, we wszystkich { $n } kontach. Tego nie można cofnąć.
        }
    }
app-empty-bin = { $bin ->
        [spam] Opróżnij spam
       *[trash] Opróżnij kosz
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Usunąć „{ $name }”?
app-delete-folder-body = To folder na serwerze tego konta: zostanie usunięty razem z pocztą, która w nim jest.
app-delete-label-body = Etykieta zostanie usunięta z Gmaila. Poczta, na której była, zostanie tam, gdzie jest.
# A label of a JMAP account (Fastmail): its server, not Gmail. “Done” is app-view-done.
app-delete-jmap-label-body = Etykieta zostanie usunięta z twojego serwera poczty. Poczta, która jest tylko w niej, trafi do Gotowe; reszta zostanie tam, gdzie jest.
app-delete-proton-label-body = Etykieta zostanie usunięta z Proton Maila. Poczta, na której była, zostanie tam, gdzie jest.
app-delete-proton-folder-body = Folder zostanie usunięty z Proton Maila. Poczta, która w nim jest, zostanie w „Wszystkich wiadomościach”.
# A tag of an IMAP account (a keyword on its messages).
app-delete-tag-body = Znacznik zostanie usunięty z poczty na twoim serwerze poczty. Poczta zostanie tam, gdzie jest.
app-delete-folder = Usuń folder
app-delete-label = Usuń etykietę
app-delete-tag = Usuń znacznik
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Zostanie usunięta z tego konta:
        [few] Mają ją { $n } konta. Wybierz, z których ją usunąć:
        [many] Ma ją { $n } kont. Wybierz, z których ją usunąć:
       *[other] Ma ją { $n } konta. Wybierz, z których ją usunąć:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Zaloguj się ponownie
app-status-sign-in = Zaloguj się
app-status-microsoft-ended = Microsoft zakończył logowanie tego konta. Nimbra otworzy Microsoft w przeglądarce, aby zalogować się ponownie.
app-status-waiting-microsoft = Oczekiwanie na Microsoft
app-status-waiting-google = Oczekiwanie na Google
app-status-finish-in-browser = Dokończ logowanie w przeglądarce, a potem wróć tutaj.
app-status-google-app-password = Google przestał przyjmować hasło aplikacji tego konta. Zaloguj się ponownie z nowym.
app-status-jmap-password = Serwer przestał przyjmować hasło tego konta. Zaloguj się ponownie albo użyj hasła aplikacji lub klucza API, jeśli serwer je tworzy.
app-status-jmap-token = Serwer przestał przyjmować token API tego konta. Zaloguj się ponownie z nowym.
app-status-own-servers = Serwer poczty przestał przyjmować hasło tego konta. Zaloguj się ponownie albo użyj hasła aplikacji, jeśli konto ma logowanie dwuetapowe.
app-status-connect = Połącz swoją skrzynkę
app-status-first-gmail = Dodaj Gmaila z hasłem aplikacji z Konta Google albo dowolny inny adres. Twoja poczta zostaje na tym { -device }, zaszyfrowana.
app-status-add-gmail = Dodaj Gmaila
app-status-google = Nimbra otworzy Google w przeglądarce, aby się zalogować. Może czytać i archiwizować twoją pocztę oraz wysyłać to, co napiszesz. Przed trwałym usunięciem poczty najpierw poprosi Google o twoją zgodę.
app-status-connect-gmail = Połącz Gmaila
app-status-failed = Coś poszło nie tak
app-status-try-again = Spróbuj ponownie
app-status-waiting-secrets = { $os ->
        [macos] Oczekiwanie na pęk kluczy
        [windows] Oczekiwanie na Menedżera poświadczeń
       *[linux] Oczekiwanie na bazę kluczy
    }
app-status-fetching = Pobieranie skrzynki odbiorczej
app-status-few-seconds = To potrwa kilka sekund.
app-welcome-private = Nimbra loguje się u twojego dostawcy. Twoja poczta zostaje na tym { -device }, zaszyfrowana.
app-status-other-address = Użyj innego adresu
app-google-before = Konto było już połączone przez Google?
app-use-google-sign-in = Użyj logowania Google
app-google-stuck = Strona Google się zacięła?
app-use-app-password = Użyj hasła aplikacji

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Powiadomienia działają.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] Jeszcze { $n } nowa wiadomość
        [few] Jeszcze { $n } nowe wiadomości
        [many] Jeszcze { $n } nowych wiadomości
       *[other] Jeszcze { $n } nowej wiadomości
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Jeszcze bez odpowiedzi
app-mailbox-back-from-snooze = Wraca po odłożeniu
# An account whose server has stopped answering, or several ("Work, Home +1"); { $time }
# is when it last answered: "9:41 PM", with the date when not today.
app-mailbox-last-updated = { $account }: ostatnia aktualizacja { $time }
# The same, when it has not answered since Nimbra started.
app-mailbox-not-checked = { $account }: nie udało się sprawdzić nowej poczty
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Nie usunięto wersji roboczej: { $error }
app-mailbox-account-offline = To konto jest offline. Zmiana zostanie wprowadzona, gdy wróci.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Dodaj konto, z którego wyślesz wiadomość, albo skopiuj raport.
app-diagnostics-composing = Dokończ lub zamknij wiadomość, którą piszesz, i spróbuj ponownie.
app-diagnostics-not-opened = Nie udało się otworzyć wiadomości. Skopiuj raport.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Co się stało i w jakiej sytuacji?{"\u000A"}{"\u000A"}{"\u000A"}Raport diagnostyczny jest w załączniku. Nie zawiera poczty, adresów ani haseł.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Podpowiada adresy, znajduje osoby w wyszukiwaniu i pokazuje ich zdjęcia na podstawie kontaktów na tym Macu. Nic nie jest nigdzie wysyłane.
app-contacts-restricted = Kontakty Apple nie są dostępne na tym Macu.
app-contacts-denied = Nimbra nie ma pozwolenia na odczyt kontaktów. Możesz na to zezwolić w Ustawieniach systemowych.
app-contacts-not-asked = Nimbra potrzebuje twojej zgody na odczyt kontaktów.
app-contacts-waiting = Oczekiwanie, aż macOS poprosi cię o dostęp.
app-contacts-not-read = Nie udało się odczytać kontaktów.
app-contacts-reading = Odczytywanie kontaktów.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Brak kontaktów z adresem e-mail na tym Macu.
        [one] { $count } kontakt z adresem e-mail.
        [few] { $count } kontakty z adresem e-mail.
        [many] { $count } kontaktów z adresem e-mail.
       *[other] { $count } kontaktu z adresem e-mail.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Najstarsza poczta: { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Liczenie poczty: na razie { $count } wątek
        [few] Liczenie poczty: na razie { $count } wątki
        [many] Liczenie poczty: na razie { $count } wątków
       *[other] Liczenie poczty: na razie { $count } wątku
    }
# With conversations off, after the conversations: their messages one by one, listed
# before they download. { $n } is the count, for the plural; { $count } is the same
# count as shown ("12,350").
app-kept-listing-messages = { $n ->
        [one] Wczytywanie listy wiadomości: na razie { $count } wiadomość
        [few] Wczytywanie listy wiadomości: na razie { $count } wiadomości
        [many] Wczytywanie listy wiadomości: na razie { $count } wiadomości
       *[other] Wczytywanie listy wiadomości: na razie { $count } wiadomości
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Pobieranie poczty: został { $count } wątek
        [few] Pobieranie poczty: zostały { $count } wątki
        [many] Pobieranie poczty: zostało { $count } wątków
       *[other] Pobieranie poczty: zostało { $count } wątku
    }
app-kept-paused-offline = Jesteś offline
app-kept-paused-signed-out = Wylogowano. Zaloguj się ponownie, aby kontynuować
app-kept-paused-slow-down = Serwer poprosił o zwolnienie
app-kept-paused-no-answer = Serwer nie odpowiada
app-kept-paused-daily-limit = Osiągnięto dzienny limit pobierania
app-kept-paused-retry = { $why }. Ponowna próba o { $time }
app-kept-paused-retry-day = { $why }. Ponowna próba { $when }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Pobrane

## The loading screen, while the first load waits for the server.

app-loading-slow = Serwer poczty długo nie odpowiada: duża skrzynka za pierwszym razem może zająć kilka minut. Nimbra sama ponawia próby; nic nie musisz robić.
app-loading-rate-limited = Usługa poczty poprosiła Nimbrę, by na chwilę zwolniła. Nimbra sama ponawia próby; nic nie musisz robić.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit), under app-cooldown-title. { $account } is its
# address.
app-cooldown-card = Osiągnięto limit usługi poczty: { $account }
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Ponowna próba za { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Ponawianie…
# The card's title, and the notification when that starts.
app-cooldown-title = Synchronizacja wstrzymana
app-cooldown-body = Konto { $account } osiągnęło limit swojej usługi poczty. Nimbra sama spróbuje ponownie za { $time }.

## For screen readers: the main window's panes.

# The list of conversations beside the sidebar.
app-list-a11y = Wątki
app-file-window-failed = Nie udało się otworzyć okna plików: { $error }
