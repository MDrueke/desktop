# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Sender…
sending-recovery-incomplete = Nimbra kunne ikke sjekke alle ventende meldinger. Se i Sendt og Utkast før du sender på nytt.
sending-sent = Meldingen er sendt.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = Sendte «{ $subject }», som ventet.
sending-copy-later = Nimbra tar vare på en kopi og legger den i Sendt når serveren tillater det.
sending-copy-unconfirmed = Nimbra kunne ikke sjekke at Sendt har en kopi.
sending-copy-no-sent = Denne kontoen har ingen Sendt-mappe, så Nimbra tar vare på en kopi. Velg en i Innstillinger › Kontoer, så legger Nimbra den der.
sending-choose-sent = Velg Sendt-mappe

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Vedleggene flyttes fortsatt til kontoen du valgte. Prøv igjen om et øyeblikk.
sending-empty = Skriv et emne eller en melding først.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = «{ $address }» er ikke en gyldig e-postadresse.
sending-no-recipient = Legg til minst én mottaker.
sending-too-large = Vedlegg kan være på 25 MB til sammen.
sending-sample-mode = Eksempelmodus: meldingen ble ikke sendt noe sted.
sending-not-connected = Den kontoen er ikke tilkoblet. Prøv igjen om et øyeblikk.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Ikke sendt: { $error }

# Offline
sending-offline-queued = Du er frakoblet. Meldingen sendes når tilkoblingen er tilbake.
sending-offline-not-kept = Du er frakoblet, og meldingen kan ikke lagres på denne { -device }. Ikke avslutt før den er sendt.
sending-busy-queued = E-postserveren er opptatt. Meldingen sendes om litt.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Tilkoblet igjen.
sending-back-online-kept =
    Tilkoblet igjen. «{ $subject }» { $unsure ->
        [yes] kan allerede være sendt: sjekk Sendt
       *[no] kunne ikke sendes
    }. { $saved ->
        [yes] Den ligger i Utkast.
       *[no] Den er lagret på denne { -device }.
    }
sending-back-online-sent =
    { $n ->
        [one] Tilkoblet igjen. { $n } ventende melding ble sendt.
       *[other] Tilkoblet igjen. { $n } ventende meldinger ble sendt.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] Tilkoblet igjen. Én endring kunne ikke gjøres på tjeneren.
       *[other] Tilkoblet igjen. { $n } endringer kunne ikke gjøres på tjeneren.
    }

# A message that could not be sent.
sending-maybe-sent = «{ $subject }» kan allerede være sendt: sjekk Sendt før du sender den igjen.
sending-not-sent = «{ $subject }» ble ikke sendt.
sending-forwarded-gone = «{ $subject }» ble ikke sendt: den videresendte meldingen finnes ikke lenger på serveren, så vedleggene ble fjernet.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Den ligger i Utkast.
sending-why-kept = { $why } Den er lagret på denne { -device }.
sending-why-lost = { $why } Den kunne ikke lagres noe sted, så den går tapt hvis du avslutter.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } Det du holdt på å skrive, ligger i Utkast når du har logget på.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] Meldingen sendes ikke. Den legges i Utkast når tilkoblingen er tilbake.
       *[other] Meldingene sendes ikke. De legges i Utkast når tilkoblingen er tilbake.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = En melding
sending-quoted-subject = «{ $subject }»
sending-quit-writing = { $what } ble ikke gjort ferdig.
sending-quit-unscheduled = { $what } ble ikke planlagt før Nimbra ble avsluttet.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Den er lagret lokalt og havner i Utkast så snart serveren svarer.
