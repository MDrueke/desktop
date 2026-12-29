# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Küldés…
sending-recovery-incomplete = A Nimbra nem tudta ellenőrizni az összes várakozó üzenetet. Újraküldés előtt nézze meg az Elküldött és a Piszkozatok mappát.
sending-sent = Üzenet elküldve.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = Elküldve a várakozó üzenet: „{ $subject }”.
sending-copy-later = A Nimbra megőriz egy másolatot, és az Elküldött mappába teszi, amint a szerver engedi.
sending-copy-unconfirmed = A Nimbra nem tudta ellenőrizni, hogy van-e másolat az Elküldött mappában.
sending-copy-no-sent = Ennek a fióknak nincs Elküldött mappája, ezért a Nimbra megőriz egy másolatot. Válasszon egyet a Beállítások › Fiókok részben, és a Nimbra oda teszi.
sending-choose-sent = Elküldött mappa kiválasztása

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = A mellékletek még a kiválasztott fiókba kerülnek át. Próbálja újra egy pillanat múlva.
sending-empty = Előbb írjon tárgyat vagy üzenetet.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = Nem érvényes e-mail-cím: „{ $address }”.
sending-no-recipient = Adjon meg legalább egy címzettet.
sending-too-large = A mellékletek összesen legfeljebb 25 MB-osak lehetnek.
sending-sample-mode = Mintamód: az üzenet nem lett elküldve sehová.
sending-not-connected = Ez a fiók nincs csatlakoztatva. Próbálja újra egy pillanat múlva.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Nincs elküldve: { $error }

# Offline
sending-offline-queued = Offline állapotban van. Az üzenet akkor megy el, amikor visszatér a kapcsolat.
sending-offline-not-kept = Offline állapotban van, és az üzenetet nem lehet ezen a { -device } tárolni. Ne lépjen ki, amíg el nem ment.
sending-busy-queued = A levelezőszerver most túlterhelt. Az üzenet egy pillanat múlva elmegy.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Újra online.
sending-back-online-kept =
    Újra online. „{ $subject }”: { $unsure ->
        [yes] talán már elment, nézze meg az Elküldött mappát
       *[no] nem sikerült elküldeni
    }. { $saved ->
        [yes] A Piszkozatokban van.
       *[no] Ezen a { -device } van tárolva.
    }
sending-back-online-sent =
    { $n ->
        [one] Újra online. { $n } várakozó üzenet elküldve.
       *[other] Újra online. { $n } várakozó üzenet elküldve.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] Újra online. Egy módosítást nem sikerült végrehajtani a szerveren.
       *[other] Újra online. { $n } módosítást nem sikerült végrehajtani a szerveren.
    }

# A message that could not be sent.
sending-maybe-sent = Lehet, hogy már elment: „{ $subject }”. Újraküldés előtt nézze meg az Elküldött mappát.
sending-not-sent = Nincs elküldve: „{ $subject }”.
sending-forwarded-gone = Nincs elküldve: „{ $subject }”. A továbbított üzenet már nincs a szerveren, ezért a mellékletei el lettek távolítva.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } A Piszkozatokban van.
sending-why-kept = { $why } Ezen a { -device } van tárolva.
sending-why-lost = { $why } Sehová sem sikerült menteni, így kilépéskor elvész.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } Amit éppen írt, bejelentkezés után a Piszkozatokban lesz.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] Az üzenet nem megy el. A Piszkozatokba kerül, amikor visszatér a kapcsolat.
       *[other] Az üzenetek nem mennek el. A Piszkozatokba kerülnek, amikor visszatér a kapcsolat.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Egy üzenet
sending-quoted-subject = „{ $subject }”
sending-quit-writing = Befejezetlenül maradt: { $what }.
sending-quit-unscheduled = A Nimbra kilépett, mielőtt ez ütemezve lett volna: { $what }.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Helyben mentve, és a Piszkozatokba kerül, amint a szerver válaszol.
