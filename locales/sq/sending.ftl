# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Po dërgohet…
sending-recovery-incomplete = Nimbra nuk mundi t’i kontrollonte të gjitha mesazhet në pritje. Shikoni Të dërguarat dhe Skicat para se të dërgoni sërish.
sending-sent = Mesazhi u dërgua.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = U dërgua “{ $subject }”, që ishte në pritje.
sending-copy-later = Nimbra ruan një kopje dhe e vendos te Të dërguarat kur serveri e lejon.
sending-copy-unconfirmed = Nimbra nuk mundi të kontrollonte nëse Të dërguarat kanë një kopje.
sending-copy-no-sent = Kjo llogari nuk ka dosje Të dërguarat, ndaj Nimbra ruan një kopje. Zgjidhni një te Preferencat › Llogaritë dhe Nimbra e vendos atje.
sending-choose-sent = Zgjidh dosjen Të dërguarat

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Bashkëngjitjet ende po zhvendosen te llogaria që zgjodhët. Provoni përsëri pas pak.
sending-empty = Shkruani fillimisht një subjekt ose një mesazh.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = “{ $address }” nuk është adresë emaili e vlefshme.
sending-no-recipient = Shtoni të paktën një marrës.
sending-too-large = Bashkëngjitjet mund të jenë gjithsej deri në 25 MB.
sending-sample-mode = Modalitet shembull: mesazhi nuk u dërgua askund.
sending-not-connected = Ajo llogari nuk është e lidhur. Provoni përsëri pas pak.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Nuk u dërgua: { $error }

# Offline
sending-offline-queued = Jeni jashtë linje. Mesazhi do të dërgohet kur të kthehet lidhja.
sending-offline-not-kept = Jeni jashtë linje dhe mesazhi nuk mund të ruhet në këtë { -device }. Mos e mbyllni Nimbra-n derisa të dërgohet.
sending-busy-queued = Serveri i postës është i zënë. Mesazhi do të dërgohet pas pak.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Jeni sërish në linjë.
sending-back-online-kept =
    Jeni sërish në linjë. “{ $subject }” { $unsure ->
        [yes] mund të jetë dërguar tashmë: kontrolloni Të dërguarat
       *[no] nuk u dërgua dot
    }. { $saved ->
        [yes] Është te Skicat.
       *[no] Ruhet në këtë { -device }.
    }
sending-back-online-sent =
    { $n ->
        [one] Jeni sërish në linjë. U dërgua { $n } mesazh në pritje.
       *[other] Jeni sërish në linjë. U dërguan { $n } mesazhe në pritje.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] Jeni sërish në linjë. Një ndryshim nuk u bë dot në server.
       *[other] Jeni sërish në linjë. { $n } ndryshime nuk u bënë dot në server.
    }

# A message that could not be sent.
sending-maybe-sent = “{ $subject }” mund të jetë dërguar tashmë: kontrolloni Të dërguarat para se ta dërgoni sërish.
sending-not-sent = “{ $subject }” nuk u dërgua.
sending-forwarded-gone = “{ $subject }” nuk u dërgua: mesazhi që përcillet nuk është më në server, ndaj bashkëngjitjet e tij u hoqën.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Është te Skicat.
sending-why-kept = { $why } Ruhet në këtë { -device }.
sending-why-lost = { $why } Nuk u ruajt dot askund, ndaj mbyllja e Nimbra-s e humb.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } Ajo që po shkruanit do të jetë te Skicat pasi të hyni.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] Mesazhi nuk do të dërgohet. Do të kalojë te Skicat kur të kthehet lidhja.
       *[other] Mesazhet nuk do të dërgohen. Do të kalojnë te Skicat kur të kthehet lidhja.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Një mesazh
sending-quoted-subject = “{ $subject }”
sending-quit-writing = { $what } mbeti i papërfunduar.
sending-quit-unscheduled = { $what } nuk u planifikua para se Nimbra të mbyllej.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Është ruajtur lokalisht dhe shkon te Skicat sapo serveri të përgjigjet.
