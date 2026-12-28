# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Envoi…
sending-recovery-incomplete = Nimbra n’a pas pu vérifier tous les messages en attente. Regardez dans Envoyés et Brouillons avant de renvoyer.
sending-sent = Message envoyé.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = « { $subject } », en attente, a été envoyé.
sending-copy-later = Nimbra garde une copie et la range dans Envoyés dès que le serveur le permet.
sending-copy-unconfirmed = Nimbra n’a pas pu vérifier qu’Envoyés en a une copie.
sending-copy-no-sent = Ce compte n’a pas de dossier Envoyés, Nimbra garde donc une copie. Choisissez-en un dans Réglages › Comptes et Nimbra l’y rangera.
sending-choose-sent = Choisir le dossier Envoyés

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Les pièces jointes sont encore en cours de transfert vers le compte choisi. Réessayez dans un instant.
sending-empty = Écrivez d’abord un objet ou un message.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = « { $address } » n’est pas une adresse e-mail valide.
sending-no-recipient = Ajoutez au moins un destinataire.
sending-too-large = Les pièces jointes sont limitées à 25 Mo au total.
sending-sample-mode = Mode exemple : le message n’a été envoyé nulle part.
sending-not-connected = Ce compte n’est pas connecté. Réessayez dans un instant.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Non envoyé : { $error }

# Offline
sending-offline-queued = Vous êtes hors ligne. Le message sera envoyé au retour de la connexion.
sending-offline-not-kept = Vous êtes hors ligne et le message ne peut pas être conservé sur votre { -device }. Ne quittez pas Nimbra avant son envoi.
sending-busy-queued = Le serveur de messagerie est occupé. Le message sera envoyé dans un instant.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = De nouveau en ligne.
sending-back-online-kept =
    De nouveau en ligne. « { $subject } » { $unsure ->
        [yes] a peut-être déjà été envoyé : vérifiez Envoyés
       *[no] n’a pas pu être envoyé
    }. { $saved ->
        [yes] Il est dans Brouillons.
       *[no] Il est conservé sur votre { -device }.
    }
sending-back-online-sent =
    { $n ->
        [one] De nouveau en ligne. { $n } message en attente a été envoyé.
       *[other] De nouveau en ligne. { $n } messages en attente ont été envoyés.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] De nouveau en ligne. { $n } modification n’a pas pu être appliquée sur le serveur.
       *[other] De nouveau en ligne. { $n } modifications n’ont pas pu être appliquées sur le serveur.
    }

# A message that could not be sent.
sending-maybe-sent = « { $subject } » a peut-être déjà été envoyé : vérifiez Envoyés avant de le renvoyer.
sending-not-sent = « { $subject } » n’a pas été envoyé.
sending-forwarded-gone = « { $subject } » n’a pas été envoyé : le message transféré n’est plus sur le serveur, ses pièces jointes ont donc été retirées.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Il est dans Brouillons.
sending-why-kept = { $why } Il est conservé sur votre { -device }.
sending-why-lost = { $why } Il n’a pu être enregistré nulle part : quitter Nimbra le fera perdre.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } Ce que vous écriviez sera dans Brouillons une fois reconnecté.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] Le message ne sera pas envoyé. Il ira dans Brouillons au retour de la connexion.
       *[other] Les messages ne seront pas envoyés. Ils iront dans Brouillons au retour de la connexion.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Un message
sending-quoted-subject = « { $subject } »
sending-quit-writing = { $what } est resté inachevé.
sending-quit-unscheduled = { $what } n’avait pas été programmé quand Nimbra s’est fermé.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Il est enregistré localement et ira dans Brouillons dès que le serveur répondra.
