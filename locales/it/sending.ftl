# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Invio…
sending-recovery-incomplete = Nimbra non ha potuto controllare tutti i messaggi in attesa. Guarda in Inviati e Bozze prima di inviare di nuovo.
sending-sent = Messaggio inviato.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = «{ $subject }», che era in attesa, è stato inviato.
sending-copy-later = Nimbra ne tiene una copia e la mette in Inviati appena il server lo consente.
sending-copy-unconfirmed = Nimbra non è riuscita a verificare che Inviati ne abbia una copia.
sending-copy-no-sent = Questo account non ha una cartella Inviati, quindi Nimbra ne tiene una copia. Scegline una in Impostazioni › Account e Nimbra la metterà lì.
sending-choose-sent = Scegli la cartella Inviati

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Gli allegati si stanno ancora spostando sull’account scelto. Riprova tra un momento.
sending-empty = Scrivi prima un oggetto o un messaggio.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = «{ $address }» non è un indirizzo email valido.
sending-no-recipient = Aggiungi almeno un destinatario.
sending-too-large = Gli allegati possono essere al massimo 25 MB in totale.
sending-sample-mode = Modalità di esempio: il messaggio non è stato inviato.
sending-not-connected = Quell’account non è connesso. Riprova tra un momento.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Non inviato: { $error }

# Offline
sending-offline-queued = Sei offline. Il messaggio verrà inviato quando torna la connessione.
sending-offline-not-kept = Sei offline e il messaggio non può essere salvato su questo { -device }. Non uscire finché non è stato inviato.
sending-busy-queued = Il server di posta è occupato. Il messaggio verrà inviato tra un momento.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Di nuovo online.
sending-back-online-kept =
    Di nuovo online. «{ $subject }» { $unsure ->
        [yes] potrebbe essere già partito: controlla Inviati
       *[no] non è stato inviato
    }. { $saved ->
        [yes] È in Bozze.
       *[no] È salvato su questo { -device }.
    }
sending-back-online-sent =
    { $n ->
        [one] Di nuovo online. { $n } messaggio in attesa è stato inviato.
       *[other] Di nuovo online. { $n } messaggi in attesa sono stati inviati.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] Di nuovo online. Una modifica non è stata applicata sul server.
       *[other] Di nuovo online. { $n } modifiche non sono state applicate sul server.
    }

# A message that could not be sent.
sending-maybe-sent = «{ $subject }» potrebbe essere già partito: controlla Inviati prima di inviarlo di nuovo.
sending-not-sent = «{ $subject }» non è stato inviato.
sending-forwarded-gone = «{ $subject }» non è stato inviato: il messaggio inoltrato non è più sul server, quindi i suoi allegati sono stati rimossi.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } È in Bozze.
sending-why-kept = { $why } È salvato su questo { -device }.
sending-why-lost = { $why } Non è stato possibile salvarlo da nessuna parte, quindi uscendo andrà perso.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } Quello che stavi scrivendo sarà in Bozze quando avrai effettuato l’accesso.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] Il messaggio non verrà inviato. Andrà in Bozze quando torna la connessione.
       *[other] I messaggi non verranno inviati. Andranno in Bozze quando torna la connessione.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Un messaggio
sending-quoted-subject = «{ $subject }»
sending-quit-writing = { $what } è rimasto incompleto.
sending-quit-unscheduled = { $what } non era stato programmato quando Nimbra si è chiuso.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } È salvato in locale e andrà in Bozze appena il server risponde.
