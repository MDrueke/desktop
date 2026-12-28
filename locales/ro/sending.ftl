# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Se trimite…
sending-recovery-incomplete = Nimbra nu a putut verifica toate mesajele în așteptare. Verificați Trimise și Ciorne înainte de a trimite din nou.
sending-sent = Mesaj trimis.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = „{ $subject }”, care aștepta, a fost trimis.
sending-copy-later = Nimbra păstrează o copie și o pune în Trimise când serverul permite.
sending-copy-unconfirmed = Nimbra nu a putut verifica dacă Trimise are o copie.
sending-copy-no-sent = Acest cont nu are un dosar Trimise, așa că Nimbra păstrează o copie. Alegeți unul în Setări › Conturi și Nimbra o va pune acolo.
sending-choose-sent = Alege dosarul Trimise

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Atașamentele încă se mută în contul ales. Încercați din nou peste câteva momente.
sending-empty = Scrieți mai întâi un subiect sau un mesaj.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = „{ $address }” nu este o adresă de e-mail validă.
sending-no-recipient = Adăugați cel puțin un destinatar.
sending-too-large = Atașamentele pot avea în total 25 MB.
sending-sample-mode = Mod demonstrativ: mesajul nu a fost trimis nicăieri.
sending-not-connected = Contul nu este conectat. Încercați din nou peste câteva momente.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Netrimis: { $error }

# Offline
sending-offline-queued = Sunteți offline. Mesajul va fi trimis când revine conexiunea.
sending-offline-not-kept = Sunteți offline, iar mesajul nu poate fi păstrat pe acest { -device }. Nu închideți aplicația până nu este trimis.
sending-busy-queued = Serverul de e-mail este ocupat. Mesajul va fi trimis peste câteva momente.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Din nou online.
sending-back-online-kept =
    Din nou online. „{ $subject }” { $unsure ->
        [yes] poate a fost deja trimis: verificați Trimise
       *[no] nu a putut fi trimis
    }. { $saved ->
        [yes] Este în Ciorne.
       *[no] Este păstrat pe acest { -device }.
    }
sending-back-online-sent =
    { $n ->
        [one] Din nou online. { $n } mesaj în așteptare a fost trimis.
        [few] Din nou online. { $n } mesaje în așteptare au fost trimise.
       *[other] Din nou online. { $n } de mesaje în așteptare au fost trimise.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] Din nou online. O modificare nu a putut fi făcută pe server.
        [few] Din nou online. { $n } modificări nu au putut fi făcute pe server.
       *[other] Din nou online. { $n } de modificări nu au putut fi făcute pe server.
    }

# A message that could not be sent.
sending-maybe-sent = „{ $subject }” poate a fost deja trimis: verificați Trimise înainte de a-l trimite din nou.
sending-not-sent = „{ $subject }” nu a fost trimis.
sending-forwarded-gone = „{ $subject }” nu a fost trimis: mesajul redirecționat nu mai este pe server, așa că atașamentele lui au fost eliminate.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Este în Ciorne.
sending-why-kept = { $why } Este păstrat pe acest { -device }.
sending-why-lost = { $why } Nu a putut fi salvat nicăieri, așa că se pierde dacă închideți aplicația.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } Ce scriați va fi în Ciorne după ce vă conectați.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] Mesajul nu va fi trimis. Va ajunge în Ciorne când revine conexiunea.
       *[other] Mesajele nu vor fi trimise. Vor ajunge în Ciorne când revine conexiunea.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Un mesaj
sending-quoted-subject = „{ $subject }”
sending-quit-writing = { $what } a rămas neterminat.
sending-quit-unscheduled = { $what } nu fusese programat când Nimbra s-a închis.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Este salvat local și ajunge în Ciorne imediat ce serverul răspunde.
