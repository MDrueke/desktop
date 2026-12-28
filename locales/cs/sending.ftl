# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Odesílání…
sending-recovery-incomplete = Nimbra nemohla zkontrolovat všechny čekající zprávy. Než pošleš znovu, podívej se do Odeslaných a Konceptů.
sending-sent = Zpráva odeslána.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = Čekající zpráva „{ $subject }“ byla odeslána.
sending-copy-later = Kopie zůstává uložená a do Odeslaných se přesune, jakmile to server dovolí.
sending-copy-unconfirmed = Nepodařilo se ověřit, že je kopie v Odeslaných.
sending-copy-no-sent = Tento účet nemá složku Odeslané, proto kopie zůstává uložená. Vyber ji v Nastavení › Účty a kopie se do ní přesune.
sending-choose-sent = Vybrat složku Odeslané

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Přílohy se ještě přesouvají do vybraného účtu. Zkus to za chvíli znovu.
sending-empty = Nejdřív napiš předmět nebo zprávu.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = „{ $address }“ není platná e-mailová adresa.
sending-no-recipient = Přidej aspoň jednoho příjemce.
sending-too-large = Přílohy mohou mít celkem 25 MB.
sending-sample-mode = Ukázkový režim: zpráva se nikam neodeslala.
sending-not-connected = Tento účet není připojený. Zkus to za chvíli znovu.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Neodesláno: { $error }

# Offline
sending-offline-queued = Jsi offline. Zpráva se odešle, až bude připojení zpět.
sending-offline-not-kept = Jsi offline a zprávu nejde uložit na { $os ->
        [macos] tomto Macu
        [windows] tomto PC
       *[linux] tomto počítači
    }. Neukončuj aplikaci, dokud se neodešle.
sending-busy-queued = Poštovní server je teď zaneprázdněný. Zpráva se odešle za chvíli.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Opět online.
sending-back-online-kept =
    Opět online. Zpráva „{ $subject }“ { $unsure ->
        [yes] už možná odešla: zkontroluj Odeslané
       *[no] se nedala odeslat
    }. { $saved ->
        [yes] Je v konceptech.
       *[no] Je uložená na { $os ->
            [macos] tomto Macu
            [windows] tomto PC
           *[linux] tomto počítači
        }.
    }
sending-back-online-sent =
    { $n ->
        [one] Opět online. Odeslala se { $n } čekající zpráva.
        [few] Opět online. Odeslaly se { $n } čekající zprávy.
        [many] Opět online. Odeslalo se { $n } čekající zprávy.
       *[other] Opět online. Odeslalo se { $n } čekajících zpráv.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] Opět online. Jednu změnu nešlo na serveru provést.
        [few] Opět online. { $n } změny nešlo na serveru provést.
        [many] Opět online. { $n } změny nešlo na serveru provést.
       *[other] Opět online. { $n } změn nešlo na serveru provést.
    }

# A message that could not be sent.
sending-maybe-sent = Zpráva „{ $subject }“ už možná odešla: než ji pošleš znovu, zkontroluj Odeslané.
sending-not-sent = Zpráva „{ $subject }“ se neodeslala.
sending-forwarded-gone = Zpráva „{ $subject }“ se neodeslala: přeposílaná zpráva už na serveru není, takže její přílohy byly odebrány.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Je v konceptech.
sending-why-kept = { $why } Je uložená na { $os ->
        [macos] tomto Macu
        [windows] tomto PC
       *[linux] tomto počítači
    }.
sending-why-lost = { $why } Nešlo ji nikam uložit, takže ukončením aplikace se ztratí.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } Rozepsanou zprávu najdeš po přihlášení v konceptech.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] Zpráva se neodešle. Až bude připojení zpět, uloží se do konceptů.
       *[other] Zprávy se neodešlou. Až bude připojení zpět, uloží se do konceptů.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Zpráva
sending-quoted-subject = Zpráva „{ $subject }“
sending-quit-writing = { $what } zůstala nedokončená.
sending-quit-unscheduled = { $what } nebyla naplánována, než se Nimbra ukončila.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Je uložená místně a do konceptů se přesune, jakmile server odpoví.
