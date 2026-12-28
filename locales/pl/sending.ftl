# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Wysyłanie…
sending-recovery-incomplete = Nimbra nie mogła sprawdzić wszystkich oczekujących wiadomości. Zanim wyślesz ponownie, zajrzyj do folderów Wysłane i Wersje robocze.
sending-sent = Wiadomość wysłana.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = Wysłano oczekującą wiadomość „{ $subject }”.
sending-copy-later = Kopia jest zachowana i trafi do Wysłanych, gdy serwer na to pozwoli.
sending-copy-unconfirmed = Nie udało się sprawdzić, czy w Wysłanych jest kopia.
sending-copy-no-sent = To konto nie ma folderu Wysłane, więc kopia jest zachowana. Wybierz folder w Ustawieniach › Konta, a kopia do niego trafi.
sending-choose-sent = Wybierz folder Wysłane

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Załączniki wciąż są przenoszone do wybranego konta. Spróbuj ponownie za chwilę.
sending-empty = Najpierw napisz temat lub wiadomość.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = „{ $address }” nie jest prawidłowym adresem e-mail.
sending-no-recipient = Dodaj co najmniej jednego odbiorcę.
sending-too-large = Załączniki mogą mieć łącznie 25 MB.
sending-sample-mode = Tryb przykładowy: wiadomość nie została nigdzie wysłana.
sending-not-connected = To konto nie jest połączone. Spróbuj ponownie za chwilę.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Nie wysłano: { $error }

# Offline
sending-offline-queued = Jesteś offline. Wiadomość zostanie wysłana, gdy połączenie wróci.
sending-offline-not-kept = Jesteś offline, a wiadomości nie można zachować na tym { -device }. Nie zamykaj aplikacji, dopóki nie zostanie wysłana.
sending-busy-queued = Serwer poczty jest teraz zajęty. Wiadomość zostanie wysłana za chwilę.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Znowu online.
sending-back-online-kept =
    Znowu online. Wiadomość „{ $subject }” { $unsure ->
        [yes] mogła już zostać wysłana: sprawdź Wysłane
       *[no] nie mogła zostać wysłana
    }. { $saved ->
        [yes] Jest w wersjach roboczych.
       *[no] Jest zachowana na tym { -device }.
    }
sending-back-online-sent =
    { $n ->
        [one] Znowu online. Wysłano { $n } oczekującą wiadomość.
        [few] Znowu online. Wysłano { $n } oczekujące wiadomości.
        [many] Znowu online. Wysłano { $n } oczekujących wiadomości.
       *[other] Znowu online. Wysłano { $n } oczekującej wiadomości.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] Znowu online. Jednej zmiany nie udało się wprowadzić na serwerze.
        [few] Znowu online. Nie udało się wprowadzić na serwerze { $n } zmian.
        [many] Znowu online. Nie udało się wprowadzić na serwerze { $n } zmian.
       *[other] Znowu online. Nie udało się wprowadzić na serwerze { $n } zmiany.
    }

# A message that could not be sent.
sending-maybe-sent = Wiadomość „{ $subject }” mogła już zostać wysłana: sprawdź Wysłane, zanim wyślesz ją ponownie.
sending-not-sent = Wiadomość „{ $subject }” nie została wysłana.
sending-forwarded-gone = Wiadomość „{ $subject }” nie została wysłana: przekazywanej wiadomości nie ma już na serwerze, więc jej załączniki zostały usunięte.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Jest w wersjach roboczych.
sending-why-kept = { $why } Jest zachowana na tym { -device }.
sending-why-lost = { $why } Nie udało się jej nigdzie zapisać, więc zamknięcie aplikacji oznacza jej utratę.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } To, co było właśnie pisane, znajdzie się w wersjach roboczych po zalogowaniu.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] Wiadomość nie zostanie wysłana. Trafi do wersji roboczych, gdy połączenie wróci.
       *[other] Wiadomości nie zostaną wysłane. Trafią do wersji roboczych, gdy połączenie wróci.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Wiadomość
sending-quoted-subject = Wiadomość „{ $subject }”
sending-quit-writing = { $what } nie została dokończona.
sending-quit-unscheduled = { $what } nie została zaplanowana przed zamknięciem Nimbry.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Jest zapisana lokalnie i trafi do wersji roboczych, gdy serwer odpowie.
