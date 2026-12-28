# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Sender…
sending-recovery-incomplete = Nimbra kunne ikke tjekke alle ventende beskeder. Se i Sendt og Kladder, før du sender igen.
sending-sent = Beskeden er sendt.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = “{ $subject }”, som ventede, er sendt.
sending-copy-later = Nimbra gemmer en kopi og lægger den i Sendt, når serveren tillader det.
sending-copy-unconfirmed = Nimbra kunne ikke tjekke, om Sendt har en kopi.
sending-copy-no-sent = Denne konto har ingen Sendt-mappe, så Nimbra gemmer en kopi. Vælg en i Indstillinger › Konti, så lægger Nimbra den der.
sending-choose-sent = Vælg Sendt-mappe

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Bilagene flyttes stadig til den konto, du valgte. Prøv igen om et øjeblik.
sending-empty = Skriv et emne eller en besked først.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = “{ $address }” er ikke en gyldig mailadresse.
sending-no-recipient = Tilføj mindst én modtager.
sending-too-large = Bilag må i alt fylde 25 MB.
sending-sample-mode = Eksempeltilstand: beskeden blev ikke sendt nogen steder hen.
sending-not-connected = Den konto er ikke forbundet. Prøv igen om et øjeblik.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Ikke sendt: { $error }

# Offline
sending-offline-queued = Du er offline. Beskeden sendes, når forbindelsen er tilbage.
sending-offline-not-kept = Du er offline, og beskeden kan ikke gemmes på denne { -device }. Afslut ikke, før den er sendt.
sending-busy-queued = Mailserveren har travlt. Beskeden sendes om lidt.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Online igen.
sending-back-online-kept =
    Online igen. “{ $subject }” { $unsure ->
        [yes] er måske allerede sendt: tjek Sendt
       *[no] kunne ikke sendes
    }. { $saved ->
        [yes] Den ligger i Kladder.
       *[no] Den gemmes på denne { -device }.
    }
sending-back-online-sent =
    { $n ->
        [one] Online igen. { $n } ventende besked blev sendt.
       *[other] Online igen. { $n } ventende beskeder blev sendt.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] Online igen. Én ændring kunne ikke foretages på serveren.
       *[other] Online igen. { $n } ændringer kunne ikke foretages på serveren.
    }

# A message that could not be sent.
sending-maybe-sent = “{ $subject }” er måske allerede sendt: tjek Sendt, før du sender den igen.
sending-not-sent = “{ $subject }” blev ikke sendt.
sending-forwarded-gone = “{ $subject }” blev ikke sendt: den videresendte besked er ikke længere på serveren, så dens bilag blev fjernet.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Den ligger i Kladder.
sending-why-kept = { $why } Den gemmes på denne { -device }.
sending-why-lost = { $why } Den kunne ikke gemmes nogen steder, så den går tabt, hvis du afslutter.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } Det, du var ved at skrive, ligger i Kladder, når du er logget ind.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] Beskeden sendes ikke. Den lægges i Kladder, når forbindelsen er tilbage.
       *[other] Beskederne sendes ikke. De lægges i Kladder, når forbindelsen er tilbage.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = En besked
sending-quoted-subject = “{ $subject }”
sending-quit-writing = { $what } blev ikke gjort færdig.
sending-quit-unscheduled = { $what } blev ikke planlagt, før Nimbra blev afsluttet.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Den er gemt lokalt og kommer i Kladder, så snart serveren svarer.
