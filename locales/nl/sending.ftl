# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Versturen…
sending-recovery-incomplete = Nimbra kon niet alle wachtende berichten controleren. Kijk in Verstuurd en Concepten voordat je opnieuw verstuurt.
sending-sent = Bericht verstuurd.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = “{ $subject }” verstuurd, dat stond te wachten.
sending-copy-later = Nimbra bewaart een kopie en zet die in Verstuurd zodra de server dat toestaat.
sending-copy-unconfirmed = Nimbra kon niet controleren of Verstuurd een kopie heeft.
sending-copy-no-sent = Dit account heeft geen map Verstuurd, dus Nimbra bewaart een kopie. Kies er een in Instellingen › Accounts, dan zet Nimbra die daar.
sending-choose-sent = Kies map Verstuurd

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = De bijlagen worden nog naar het gekozen account verplaatst. Probeer het zo opnieuw.
sending-empty = Schrijf eerst een onderwerp of een bericht.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = “{ $address }” is geen geldig e-mailadres.
sending-no-recipient = Voeg minstens één ontvanger toe.
sending-too-large = Bijlagen mogen samen 25 MB zijn.
sending-sample-mode = Voorbeeldmodus: het bericht is nergens heen gestuurd.
sending-not-connected = Dat account is niet verbonden. Probeer het zo opnieuw.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Niet verstuurd: { $error }

# Offline
sending-offline-queued = Je bent offline. Het bericht wordt verstuurd zodra de verbinding terug is.
sending-offline-not-kept = Je bent offline en het bericht kan niet op deze { -device } worden bewaard. Stop Nimbra niet voordat het verstuurd is.
sending-busy-queued = De mailserver is even druk. Het bericht wordt zo verstuurd.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Weer online.
sending-back-online-kept =
    Weer online. “{ $subject }” { $unsure ->
        [yes] is misschien al verstuurd: kijk in Verstuurd
       *[no] kon niet worden verstuurd
    }. { $saved ->
        [yes] Het staat in Concepten.
       *[no] Het wordt bewaard op deze { -device }.
    }
sending-back-online-sent =
    { $n ->
        [one] Weer online. { $n } wachtend bericht is verstuurd.
       *[other] Weer online. { $n } wachtende berichten zijn verstuurd.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] Weer online. Eén wijziging kon niet op de server worden doorgevoerd.
       *[other] Weer online. { $n } wijzigingen konden niet op de server worden doorgevoerd.
    }

# A message that could not be sent.
sending-maybe-sent = “{ $subject }” is misschien al verstuurd: kijk in Verstuurd voordat je het opnieuw verstuurt.
sending-not-sent = “{ $subject }” is niet verstuurd.
sending-forwarded-gone = “{ $subject }” is niet verstuurd: het doorgestuurde bericht staat niet meer op de server, dus de bijlagen ervan zijn verwijderd.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Het staat in Concepten.
sending-why-kept = { $why } Het wordt bewaard op deze { -device }.
sending-why-lost = { $why } Het kon nergens worden bewaard, dus stoppen betekent dat het verloren gaat.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } Wat je aan het schrijven was, staat na het inloggen in Concepten.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] Het bericht wordt niet verstuurd. Het komt in Concepten zodra de verbinding terug is.
       *[other] De berichten worden niet verstuurd. Ze komen in Concepten zodra de verbinding terug is.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Een bericht
sending-quoted-subject = “{ $subject }”
sending-quit-writing = { $what } is niet afgemaakt.
sending-quit-unscheduled = { $what } was nog niet gepland toen Nimbra stopte.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Het is lokaal bewaard en gaat naar Concepten zodra de server antwoordt.
