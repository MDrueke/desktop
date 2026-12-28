# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Skickar…
sending-recovery-incomplete = Nimbra kunde inte kontrollera alla väntande meddelanden. Titta i Skickat och Utkast innan du skickar igen.
sending-sent = Meddelandet har skickats.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = Skickade ”{ $subject }”, som väntade.
sending-copy-later = Nimbra sparar en kopia och lägger den i Skickat när servern tillåter det.
sending-copy-unconfirmed = Nimbra kunde inte kontrollera att Skickat har en kopia.
sending-copy-no-sent = Det här kontot har ingen Skickat-mapp, så Nimbra sparar en kopia. Välj en i Inställningar › Konton så lägger Nimbra den där.
sending-choose-sent = Välj Skickat-mapp

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Bilagorna flyttas fortfarande till kontot du valde. Försök igen om en stund.
sending-empty = Skriv ett ämne eller ett meddelande först.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = ”{ $address }” är inte en giltig e-postadress.
sending-no-recipient = Lägg till minst en mottagare.
sending-too-large = Bilagorna får vara högst 25 MB totalt.
sending-sample-mode = Exempelläge: meddelandet skickades ingenstans.
sending-not-connected = Kontot är inte anslutet. Försök igen om en stund.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Inte skickat: { $error }

# Offline
sending-offline-queued = Du är offline. Meddelandet skickas när anslutningen är tillbaka.
sending-offline-not-kept = Du är offline, och meddelandet kan inte sparas på din { -device }. Avsluta inte förrän det har skickats.
sending-busy-queued = E-postservern är upptagen. Meddelandet skickas om en stund.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Online igen.
sending-back-online-kept =
    Online igen. ”{ $subject }” { $unsure ->
        [yes] kan redan ha skickats: titta i Skickat
       *[no] kunde inte skickas
    }. { $saved ->
        [yes] Det ligger i Utkast.
       *[no] Det sparas på din { -device }.
    }
sending-back-online-sent =
    { $n ->
        [one] Online igen. { $n } väntande meddelande skickades.
       *[other] Online igen. { $n } väntande meddelanden skickades.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] Online igen. En ändring kunde inte göras på servern.
       *[other] Online igen. { $n } ändringar kunde inte göras på servern.
    }

# A message that could not be sent.
sending-maybe-sent = ”{ $subject }” kan redan ha skickats: titta i Skickat innan du skickar det igen.
sending-not-sent = ”{ $subject }” skickades inte.
sending-forwarded-gone = ”{ $subject }” skickades inte: det vidarebefordrade meddelandet finns inte längre på servern, så dess bilagor togs bort.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Det ligger i Utkast.
sending-why-kept = { $why } Det sparas på din { -device }.
sending-why-lost = { $why } Det kunde inte sparas någonstans, så det går förlorat om du avslutar.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } Det du skrev på ligger i Utkast när du har loggat in.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] Meddelandet skickas inte. Det läggs i Utkast när anslutningen är tillbaka.
       *[other] Meddelandena skickas inte. De läggs i Utkast när anslutningen är tillbaka.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Ett meddelande
sending-quoted-subject = ”{ $subject }”
sending-quit-writing = { $what } blev inte färdigt.
sending-quit-unscheduled = { $what } hann inte schemaläggas innan Nimbra avslutades.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Det är sparat lokalt och hamnar i Utkast så snart servern svarar.
