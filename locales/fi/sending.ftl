# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Lähetetään…
sending-recovery-incomplete = Nimbra ei voinut tarkistaa kaikkia odottavia viestejä. Katso Lähetetyt ja Luonnokset ennen kuin lähetät uudelleen.
sending-sent = Viesti lähetetty.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = Odottanut viesti ”{ $subject }” lähetettiin.
sending-copy-later = Kopio säilytetään, ja se viedään Lähetettyihin, kun palvelin sallii sen.
sending-copy-unconfirmed = Ei voitu tarkistaa, onko Lähetetyissä kopio.
sending-copy-no-sent = Tällä tilillä ei ole Lähetetyt-kansiota, joten kopio säilytetään. Valitse kansio kohdassa Asetukset › Tilit, niin kopio viedään sinne.
sending-choose-sent = Valitse Lähetetyt-kansio

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Liitteitä siirretään vielä valitsemallesi tilille. Yritä hetken päästä uudelleen.
sending-empty = Kirjoita ensin aihe tai viesti.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = ”{ $address }” ei ole kelvollinen sähköpostiosoite.
sending-no-recipient = Lisää vähintään yksi vastaanottaja.
sending-too-large = Liitteiden enimmäiskoko on yhteensä 25 Mt.
sending-sample-mode = Esittelytila: viestiä ei lähetetty minnekään.
sending-not-connected = Tiliä ei ole yhdistetty. Yritä hetken päästä uudelleen.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Ei lähetetty: { $error }

# Offline
sending-offline-queued = Olet offline-tilassa. Viesti lähetetään, kun yhteys palaa.
sending-offline-not-kept = Olet offline-tilassa, eikä viestiä voi säilyttää tässä { -device }. Älä lopeta ennen kuin se on lähetetty.
sending-busy-queued = Sähköpostipalvelin on kiireinen. Viesti lähetetään hetken päästä.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Taas verkossa.
sending-back-online-kept =
    Taas verkossa. ”{ $subject }” { $unsure ->
        [yes] on ehkä jo lähetetty: tarkista Lähetetyt
       *[no] ei lähtenyt
    }. { $saved ->
        [yes] Se on luonnoksissa.
       *[no] Se säilytetään tässä { -device }.
    }
sending-back-online-sent =
    { $n ->
        [one] Taas verkossa. { $n } odottanut viesti lähetettiin.
       *[other] Taas verkossa. { $n } odottanutta viestiä lähetettiin.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] Taas verkossa. Yhtä muutosta ei voitu tehdä palvelimella.
       *[other] Taas verkossa. { $n } muutosta ei voitu tehdä palvelimella.
    }

# A message that could not be sent.
sending-maybe-sent = ”{ $subject }” on ehkä jo lähetetty: tarkista Lähetetyt ennen kuin lähetät sen uudelleen.
sending-not-sent = Viestiä ”{ $subject }” ei lähetetty.
sending-forwarded-gone = Viestiä ”{ $subject }” ei lähetetty: välitettävää viestiä ei ole enää palvelimella, joten sen liitteet poistettiin.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Se on luonnoksissa.
sending-why-kept = { $why } Se säilytetään tässä { -device }.
sending-why-lost = { $why } Sitä ei voitu tallentaa minnekään, joten se katoaa, jos lopetat.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } Kesken jäänyt viestisi on luonnoksissa, kun olet kirjautunut.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] Viestiä ei lähetetä. Se siirtyy luonnoksiin, kun yhteys palaa.
       *[other] Viestejä ei lähetetä. Ne siirtyvät luonnoksiin, kun yhteys palaa.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Viesti
sending-quoted-subject = ”{ $subject }”
sending-quit-writing = { $what } jäi kesken.
sending-quit-unscheduled = { $what } jäi ajastamatta, kun Nimbra lopetettiin.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Se on tallennettu paikallisesti ja siirtyy luonnoksiin, kun palvelin vastaa.
