# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Ta wersja nie uaktualnia się sama.
system-update-not-here-notice = Ta wersja nie uaktualnia się sama. Aby otrzymywać uaktualnienia, pobierz Nimbrę z nimbra.me.
system-update-checking = Sprawdzanie uaktualnień…
# Linux: while the system installs the newer version.
system-update-installing = Uaktualnianie…
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version } jest gotowa.
system-update-available = Dostępna jest Nimbra { $version }.
system-update-current = Nimbra jest aktualna.
system-update-check-failed = Nie udało się sprawdzić uaktualnień.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Nie udało się sprawdzić uaktualnień: { $error }.
system-update-install-failed = Nie udało się uaktualnić.
system-update-install-failed-notice = Nie udało się uaktualnić Nimbry: { $error }.
# The update's card.
system-update-card-checking = Sprawdzanie uaktualnień…
system-update-card-current = Masz najnowszą wersję
system-update-card-ready = Nimbra { $version } jest gotowa. Uruchom ponownie, aby uaktualnić.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = wersja uaktualnienia nie jest prawidłowym numerem wersji
system-update-error-not-ours = uaktualnienie nie pochodzi z wydań Nimbry
system-update-error-no-checksum = uaktualnienie nie ma prawidłowej sumy kontrolnej
system-update-error-not-here = ta wersja nie uaktualnia się sama
system-update-error-not-bundle = aplikacja nie działa z Nimbra.app
system-update-error-asking = pytanie o najnowszą wersję
system-update-error-reading = odczyt najnowszej wersji
system-update-error-no-folder = brak folderu
system-update-error-folder = Nimbra nie może się uaktualnić w folderze { $folder }
system-update-error-no-home = brak folderu domowego
system-update-error-making-folder = tworzenie folderu uaktualnienia
system-update-error-too-large = uaktualnienie jest zbyt duże
system-update-error-damaged = uaktualnienie jest uszkodzone (niezgodna suma kontrolna)
system-update-error-not-signed = uaktualnienie nie jest podpisane przez Nimbrę
system-update-error-not-notarized = uaktualnienie nie jest notaryzowane
system-update-error-wrong-version = uaktualnienie nie ma wersji { $version }
system-update-error-quarantine = zdejmowanie kwarantanny z uaktualnienia
system-update-error-system-installs = ten system sam instaluje uaktualnienia
system-update-error-downloading = pobieranie uaktualnienia
system-update-error-saving = zapisywanie uaktualnienia
system-update-error-not-deb = tylko Nimbra z pakietu .deb może instalować uaktualnienia
system-update-error-reaching-system = łączenie z systemem
system-update-error-not-in-source = Nimbry { $version } nie ma jeszcze w źródle pakietów. Spróbuj ponownie za kilka minut
system-update-error-not-installed = system nie zainstalował Nimbry { $version }
system-update-error-no-packagekit = PackageKit nie jest dostępny ({ $error }). Uaktualnij Nimbrę w Aktualizatorze oprogramowania
system-update-error-asking-packagekit = wysyłanie zapytania do PackageKit
system-update-error-listening-packagekit = nasłuchiwanie PackageKit
system-update-error-asking-packagekit-to = wysyłanie do PackageKit żądania { $method }
system-update-error-reading-packagekit = odczyt z PackageKit
system-update-error-unfinished = system nie dokończył uaktualnienia
system-update-error-packagekit-stopped = PackageKit zatrzymał się przed końcem uaktualnienia
system-update-error-reaching-packagekit = łączenie z PackageKit

# A mailto: link opened from another app.
system-mailto-invalid = Ten link e-mail jest nieprawidłowy.
system-mailto-busy = Dokończ lub zamknij wiadomość, którą piszesz, a potem otwórz link ponownie.
system-link-not-found = Nimbra nie znalazła tej wiadomości na Twoich kontach.
system-link-not-understood = Nimbra nie może otworzyć tego linku.
system-eml-unreadable = Nimbra nie może otworzyć pliku { $name }: to nie jest e-mail, który potrafi odczytać.
system-eml-too-big = Plik { $name } jest za duży, by otworzyć go jako e-mail.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Otwórz
system-notification-archive = Archiwizuj
system-notification-mark-read = Oznacz jako przeczytane
system-notification-trash = Usuń
system-notification-mark-read-failed = Nie udało się oznaczyć wiadomości jako przeczytanej.
system-notification-archive-failed = Nie udało się zarchiwizować wiadomości.
system-notification-trash-failed = Nie udało się usunąć wiadomości.
system-notification-code-copied = Skopiowano kod weryfikacyjny
system-notification-code-failed = Nie udało się skopiować kodu.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Nimbra nie może zachować niewysłanej poczty: nie może odczytać swojego klucza z pęku kluczy. Zakończ ponownie, aby zamknąć aplikację i ją utracić.
        [windows] Nimbra nie może zachować niewysłanej poczty: nie może odczytać swojego klucza z Menedżera poświadczeń. Zakończ ponownie, aby zamknąć aplikację i ją utracić.
       *[linux] Nimbra nie może zachować niewysłanej poczty: nie może odczytać swojego klucza z bazy kluczy. Zakończ ponownie, aby zamknąć aplikację i ją utracić.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Otwieranie po zalogowaniu działa z Nimbra.app.
system-login-item-needs-macos-13 = Otwieranie po zalogowaniu wymaga systemu macOS 13 lub nowszego.
system-login-item-unavailable = Otwieranie po zalogowaniu jest niedostępne.
system-login-item-refused-macos = macOS nie pozwolił na otwieranie Nimbry po zalogowaniu. Sprawdź Ustawienia systemowe › Ogólne › Rzeczy otwierane podczas logowania.
system-login-item-off-failed = Nie udało się wyłączyć otwierania po zalogowaniu.
system-login-item-macos-only = Otwieranie po zalogowaniu jest na razie dostępne tylko w macOS.
# Linux.
system-login-item-no-settings-folder = Nie udało się znaleźć folderu ustawień.
system-login-item-no-program = Nie udało się znaleźć pliku programu Nimbry.
system-login-item-save-failed = Nie udało się zapisać elementu logowania.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Nimbra nie jest zainstalowana dla tego środowiska pulpitu.
system-mail-app-failed = Nie udało się ustawić Nimbry jako domyślnej aplikacji pocztowej.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = Nieprzeczytane: { $n }

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Nimbra jest wolnym oprogramowaniem na licencji GNU General Public License v3.0 lub nowszej, BEZ ŻADNEJ GWARANCJI. Jej kod źródłowy jest dostępny pod linkiem poniżej. Powstała na bazie GPUI i innych bibliotek open source, każdej na własnej licencji.
system-about-source-code = Kod źródłowy
system-about-license = Licencja
system-about-changelog = Lista zmian

# A mailbox that took more than a minute to load.
system-checking-too-slow = Serwer poczty zbyt długo nie odpowiadał. Odśwież, aby spróbować ponownie.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Otwórz Nimbrę
tray-check = Sprawdź pocztę
tray-quit = Zakończ Nimbrę
tray-still-running = Nimbra nadal działa
tray-still-running-detail = Sprawdza pocztę i powiadamia cię. Otwórz Nimbrę ponownie, aby przywrócić okno, lub naciśnij w nim { -mod }Q, aby ją zakończyć.
