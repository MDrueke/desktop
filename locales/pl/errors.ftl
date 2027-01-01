# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Jesteś offline. Nimbra nadrobi zaległości, gdy połączenie wróci.
errors-no-answer = { $host } zbyt długo nie odpowiadał. Spróbuj ponownie za chwilę.
errors-signed-out = Twoje logowanie wygasło
errors-rate-limited = Gmail jest teraz zajęty (zbyt wiele żądań). Spróbuj ponownie za minutę.
errors-busy = Serwer poczty jest teraz zajęty. Spróbuj ponownie za chwilę.
errors-other-mailbox = Nie można jeszcze przenosić poczty między udostępnioną skrzynką a inną skrzynką.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Ta wiadomość nie ma Message-ID, więc nie można jej umieścić na innym koncie.
errors-not-kept = Serwer przyjął tę wiadomość, ale nie ma jej w tym folderze.
errors-all-mail-hidden = Gmail nie może wyjąć poczty ze skrzynki, dopóki Wszystkie jest ukryte w IMAP. W ustawieniach Gmaila, w sekcji Etykiety, włącz Pokaż w IMAP dla Wszystkich.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft nie pozwolił otworzyć { $address }. Sprawdź, czy masz do niej pełny dostęp i czy jest dla niej włączony IMAP (administrator może sprawdzić jedno i drugie). Nowe uprawnienie może zacząć działać dopiero po godzinie.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = To nie jest adres e-mail.
errors-shared-mailbox-own-address = To jest własny adres tego konta. Dodaj skrzynkę, która jest mu udostępniona.
errors-shared-mailbox-already-there = Ta udostępniona skrzynka już tu jest.
errors-shared-mailbox-not-microsoft = Tylko konto Microsoft może w ten sposób otworzyć udostępnioną skrzynkę.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Konto może otworzyć najwyżej { $most } udostępnionych skrzynek.
errors-shared-mailbox-no-id = Nimbra nie mogła jej dodać. Spróbuj ponownie.
errors-may-have-arrived = Odpowiedź Gmaila nie dotarła. Sprawdź połączenie.
errors-too-large = Ten wątek jest zbyt duży, aby otworzyć go w Nimbra.
errors-draft-gone = Tej wersji roboczej nie ma już w Gmailu.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud wymaga tu hasła dla aplikacji, a nie hasła do Konta Apple.
       *[other] { $name } wymaga tu hasła aplikacji, a nie hasła do samego konta.
    }
errors-auth-failed = Serwer nie zaakceptował nazwy użytkownika lub hasła.
errors-smtp-turned-off = Zaloguj się ponownie do Microsoftu, aby wysyłać pocztę z tego konta: jego organizacja wyłączyła wysyłanie przez SMTP.
errors-needs-full-access = Trwałe usuwanie wymaga jeszcze jednego uprawnienia od Google.
errors-needs-consent = Zaloguj się ponownie do Microsoftu, aby pokazać zdjęcie konta.
errors-alias-not-an-address = To nie jest adres e-mail.
errors-alias-own-address = To jest własny adres tego konta.
errors-alias-already-there = Ten adres już tu jest.
# A background request stopped because what started it was paused.
errors-held = żądanie w tle ustąpiło
