# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Wird gesendet …
sending-recovery-incomplete = Nimbra konnte nicht alle wartenden Nachrichten prüfen. Sieh in Gesendet und Entwürfe nach, bevor du erneut sendest.
sending-sent = Nachricht gesendet.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = Wartende Nachricht „{ $subject }“ gesendet.
sending-copy-later = Nimbra behält eine Kopie und legt sie unter „Gesendet“ ab, sobald der Server es zulässt.
sending-copy-unconfirmed = Nimbra konnte nicht prüfen, ob „Gesendet“ eine Kopie hat.
sending-copy-no-sent = Dieses Konto hat keinen Ordner „Gesendet“, daher behält Nimbra eine Kopie. Wähle einen in Einstellungen › Konten, dann legt Nimbra sie dort ab.
sending-choose-sent = Ordner für „Gesendet“ wählen

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Die Anhänge werden noch in das gewählte Konto übernommen. Versuch es gleich noch einmal.
sending-empty = Schreib zuerst einen Betreff oder eine Nachricht.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = „{ $address }“ ist keine gültige E-Mail-Adresse.
sending-no-recipient = Füge mindestens einen Empfänger hinzu.
sending-too-large = Anhänge dürfen insgesamt 25 MB groß sein.
sending-sample-mode = Beispielmodus: Die Nachricht wurde nirgendwohin gesendet.
sending-not-connected = Dieses Konto ist nicht verbunden. Versuch es gleich noch einmal.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Nicht gesendet: { $error }

# Offline
sending-offline-queued = Du bist offline. Die Nachricht wird gesendet, sobald die Verbindung wieder da ist.
sending-offline-not-kept = Du bist offline, und die Nachricht kann nicht auf diesem { -device } behalten werden. Beende Nimbra nicht, bevor sie gesendet wurde.
sending-busy-queued = Der Mailserver ist gerade ausgelastet. Die Nachricht wird gleich gesendet.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Wieder online.
sending-back-online-kept =
    Wieder online. „{ $subject }“ { $unsure ->
        [yes] wurde eventuell schon gesendet: Sieh unter „Gesendet“ nach
       *[no] konnte nicht gesendet werden
    }. { $saved ->
        [yes] Sie liegt in den Entwürfen.
       *[no] Sie wird auf diesem { -device } behalten.
    }
sending-back-online-sent =
    { $n ->
        [one] Wieder online. { $n } wartende Nachricht wurde gesendet.
       *[other] Wieder online. { $n } wartende Nachrichten wurden gesendet.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] Wieder online. Eine Änderung konnte auf dem Server nicht vorgenommen werden.
       *[other] Wieder online. { $n } Änderungen konnten auf dem Server nicht vorgenommen werden.
    }

# A message that could not be sent.
sending-maybe-sent = „{ $subject }“ wurde eventuell schon gesendet: Sieh unter „Gesendet“ nach, bevor du sie erneut sendest.
sending-not-sent = „{ $subject }“ wurde nicht gesendet.
sending-forwarded-gone = „{ $subject }“ wurde nicht gesendet: Die weitergeleitete Nachricht ist nicht mehr auf dem Server, deshalb wurden ihre Anhänge entfernt.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Sie liegt in den Entwürfen.
sending-why-kept = { $why } Sie wird auf diesem { -device } behalten.
sending-why-lost = { $why } Sie konnte nirgends gespeichert werden, Beenden verwirft sie also.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } Was du gerade geschrieben hast, liegt nach der Anmeldung in den Entwürfen.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] Die Nachricht wird nicht gesendet. Sie kommt in die Entwürfe, sobald die Verbindung wieder da ist.
       *[other] Die Nachrichten werden nicht gesendet. Sie kommen in die Entwürfe, sobald die Verbindung wieder da ist.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Eine Nachricht
sending-quoted-subject = „{ $subject }“
sending-quit-writing = { $what } ist unfertig geblieben.
sending-quit-unscheduled = { $what } wurde nicht geplant, bevor Nimbra beendet wurde.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Sie ist lokal gespeichert und kommt in die Entwürfe, sobald der Server antwortet.
