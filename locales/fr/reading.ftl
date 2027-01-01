# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Terminé
reading-delete = Supprimer
reading-mark-done = Marquer comme terminé
reading-snooze = Reporter
reading-star = Suivre
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = Lu
reading-word-unread = Non lu
reading-word-move = Déplacer
reading-remove-star = Ne plus suivre
reading-labels = Libellés
reading-tags = Étiquettes
reading-move-to = Déplacer vers
reading-move-to-trash = Placer dans la corbeille
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Supprimer le brouillon
reading-more-actions = Plus d’actions
reading-back-to-list = Retour à la liste
reading-toggle-list = Afficher ou masquer la liste des messages
reading-edit-draft = Modifier le brouillon
reading-edit-draft-tip = Ouvrir ce brouillon dans l’éditeur
reading-previous-thread = Conversation précédente
reading-next-thread = Conversation suivante

# The bar that finds words in the open conversation.
reading-find-placeholder = Rechercher dans cette conversation
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } sur { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } sur { $total }+
reading-find-none = Aucun résultat
reading-find-previous = Résultat précédent
reading-find-next = Résultat suivant
reading-find-close = Fermer
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = Afficher les résultats dans le texte replié

## A message's header

reading-reply-to-message = Répondre à ce message
reading-reply-all-to-message = Répondre à tous pour ce message
reading-forward-message = Transférer ce message
reading-text-size = Taille du texte
reading-message-actions = Plus d’actions pour ce message
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Jusqu’au { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = à { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = à { $first }, { $second } et { $n } autres
reading-to-you = à vous
reading-to-undisclosed = à des destinataires non divulgués
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = moi
# The sender, when it is one of the user's own addresses without a name.
reading-me = Moi

## The details card under a message's header

reading-field-from = De
reading-field-to = À
reading-field-cc = Cc
reading-field-reply-to = Répondre à
reading-field-date = Date
# The header as text, copied by "Copy all": one line each.
reading-copied-from = De : { $value }
reading-copied-to = À : { $value }
reading-copied-cc = Cc : { $value }
reading-copied-reply-to = Répondre à : { $value }
reading-copied-date = Date : { $value }
# A pill beside the user's own address.
reading-you = Vous
reading-copied = Copié
reading-copy-all = Tout copier
reading-copy-address = Copier l’adresse
reading-copy-date = Copier la date
reading-code = Code de vérification
reading-copy-code = Copier le code

## Attachments

reading-quick-look = Coup d’œil
reading-show-in-folder = Afficher dans le dossier
reading-add-to-calendar = Ajouter au calendrier
reading-event-all-day = Toute la journée
reading-event-range = { $start } – { $end }
reading-event-cancelled = Annulé
reading-event-join = Rejoindre
reading-event-copy-phone = Copier le numéro
reading-saved = Enregistré
reading-save-ask = Enregistrer…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Enregistré dans { $folder }
reading-save-to = Enregistrer dans { $folder }
reading-save-all = Tout enregistrer
reading-save-picked = Enregistrer { $n }
reading-files-dragged = { $n ->
    [one] 1 fichier
   *[other] { $n } fichiers
}
reading-save-all-to = Tout enregistrer dans { $folder }
reading-drag-not-ready = { $name } est encore en cours de téléchargement. Faites-le glisser à nouveau dans un instant.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = FICHIER
reading-attachments-need-account = Les pièces jointes nécessitent un compte connecté.
reading-preview-failed = Impossible d’afficher l’aperçu du fichier : { $error }
reading-save-failed = Impossible d’enregistrer la pièce jointe : { $error }
reading-ask-save-failed = Impossible de demander où enregistrer : { $error }
reading-download-failed = Impossible de récupérer la pièce jointe : { $error }
reading-image-failed = Impossible de récupérer l’image : { $error }
reading-open-not-what-it-says = Cette pièce jointe n’est pas ce que son nom indique, elle n’a donc pas été ouverte.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } est introuvable, le fichier a donc été enregistré dans Téléchargements.

## The thread

reading-remove-label = Retirer le libellé
reading-remove-tag = Retirer l’étiquette
reading-in-trash-own-server = Dans la corbeille. Votre serveur de messagerie peut le supprimer au bout d’un moment.
reading-in-trash-gmail = Dans la corbeille. Gmail le supprime définitivement après 30 jours.
reading-restore = Restaurer
reading-in-spam = Ce message est dans Spam. Méfiez-vous de ses liens et pièces jointes.
reading-not-spam = Pas un spam
reading-unsubscribe = Se désabonner
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Ouvre { $host } dans votre navigateur pour vous désabonner
reading-unsubscribe-opens-page = Ouvre la page de la liste dans votre navigateur pour vous désabonner
reading-unsubscribe-prepares = Prépare un e-mail de désabonnement à envoyer
reading-unsubscribe-invalid = L’adresse de désabonnement de cette liste n’est pas valide.
reading-unsubscribe-busy = Terminez ou fermez ce que vous rédigez, puis cliquez à nouveau sur Se désabonner.
reading-unsubscribe-asks = Demande à { $host } de vous désabonner, sans ouvrir sa page
reading-unsubscribed = Désabonné
reading-unsubscribe-sent = La demande de désabonnement a été envoyée à { $host }.
reading-unsubscribe-refused = { $host } n’a pas accepté la demande. Cliquez à nouveau sur Se désabonner pour ouvrir sa page.
reading-expand-all = Tout développer
reading-collapse-all = Tout réduire
# The button on a reply's quoted history.
reading-quoted-show = Afficher le contenu masqué
reading-quoted-hide = Masquer le contenu développé
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } message hors de la corbeille
       *[other] { $n } messages hors de la corbeille
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } message hors de Spam
       *[other] { $n } messages hors de Spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } message supprimé
       *[other] { $n } messages supprimés
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } message dans Spam
       *[other] { $n } messages dans Spam
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } message dans la corbeille ou Spam
       *[other] { $n } messages dans la corbeille ou Spam
    }
reading-aside-show = Afficher
reading-message-deleted = Supprimé
reading-message-in-spam = Dans le spam
reading-message-draft = Brouillon
reading-aside-hide = Masquer
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } message masqué
       *[other] { $n } messages masqués
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = de { $names }
reading-senders-two = { $a } et { $b }
reading-senders-three = { $a }, { $b } et { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } et { $n } autre
       *[other] { $a }, { $b } et { $n } autres
    }

## A message's body

reading-long-message = Ce message est long, la suite n’est donc pas affichée.
reading-show-whole-message = Afficher le message entier
reading-images-hidden = Les images distantes sont masquées pour protéger votre vie privée.
reading-load-images = Charger les images
reading-images-off = Les images sont masquées en mode lecture.
reading-show-images = Afficher les images
reading-images-shown = Les images sont affichées en mode lecture.
reading-hide-images = Masquer les images
reading-images-always-from = Toujours de { $sender }
reading-images-unverified = Nimbra n’a pas pu vérifier cet expéditeur.
reading-images-failed = Cet e-mail n’a pas passé la vérification de son expéditeur, ses images ne se chargeront donc pas automatiquement.
# An image that is not shown, with its description.
reading-image-alt = Image : { $alt }
reading-no-content = Aucun contenu
reading-load-failed = Impossible de charger ce message.
reading-message-gone = Ce message n’est plus sur le serveur.
reading-show-failed = Impossible d’afficher ce message.
reading-try-again = Réessayer
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Résumé
reading-brief-from =
    { $n ->
        [one] de { $n } message
       *[other] de { $n } messages
    }

## Notices

reading-no-html = Ce message n’a pas de version HTML à afficher.
reading-original-unavailable = L’affichage de l’original n’est pas disponible sur ce système.
reading-still-loading = Le message est encore en cours de chargement. Réessayez dans un instant.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Imprimé depuis Nimbra le { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Conversation · { $n } message
       *[other] Conversation · { $n } messages
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Message { $place } sur { $n }
reading-print-message = Message
reading-print-no-subject = (sans objet)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = à { $names }
reading-print-cc = cc { $names }
reading-print-opened-pdf = Ce bureau n’a pas de fenêtre d’impression : le document s’est ouvert en PDF. Imprimez-le depuis là.
reading-print-failed = Impossible de préparer les pages pour l’impression. Réessayez dans un instant.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Ce message est trop volumineux pour être affiché ici.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } o
reading-size-kb = { $size } Ko
reading-size-mb = { $size } Mo
reading-size-gb = { $size } Go
reading-size-tb = { $size } To
reading-smime-signed = Signé
reading-smime-signed-encrypted = Signé et chiffré
reading-smime-unverified = Signature non vérifiée
reading-smime-mismatch = Signataire différent
reading-smime-invalid = Signature non valide
reading-smime-encrypted = Chiffré
reading-smime-locked = Impossible à déchiffrer
reading-smime-trusted-detail = La signature est valide et son certificat est approuvé. Le message n’a pas changé depuis sa signature.
reading-smime-unverified-detail = La signature est valide, mais son certificat provient d’une autorité à laquelle votre { -device } ne fait pas confiance.
reading-smime-mismatch-detail = La signature est valide, mais son certificat concerne une autre adresse que celle de l’expéditeur.
reading-smime-invalid-detail = Le message a changé après sa signature, ou la signature est endommagée.
reading-smime-encrypted-detail = Ce message a été chiffré pour vous, et déchiffré sur votre { -device }.
reading-smime-locked-detail = Ce message est chiffré pour un certificat qui n’est pas sur votre { -device }. Importez-le dans Réglages pour le lire.
reading-openpgp-unverified = Signé, clé non vérifiée
reading-openpgp-trusted-detail = La signature est valide et vous avez vérifié cette clé OpenPGP. Le message n’a pas changé depuis sa signature.
reading-openpgp-unverified-detail = La signature est valide. Pour être sûr que la clé appartient à l’expéditeur, comparez son empreinte avec lui, puis marquez-la comme vérifiée dans Réglages.
reading-openpgp-mismatch-detail = La signature est valide, mais sa clé OpenPGP concerne une autre adresse que celle de l’expéditeur.
reading-openpgp-locked-detail = Ce message est chiffré avec OpenPGP. Ajoutez votre clé OpenPGP dans Réglages pour le lire.
reading-openpgp-changed = La clé OpenPGP de { $address } a changé. Avant de lui faire confiance, vérifiez auprès de cette personne que la nouvelle empreinte est bien la sienne.
reading-openpgp-changed-before = Avant : { $fingerprint }
reading-openpgp-changed-now = Maintenant : { $fingerprint }
reading-openpgp-attached-key = Une clé OpenPGP est jointe à ce message. Ajoutez-la pour écrire à son propriétaire de façon chiffrée.
reading-openpgp-add-key = Ajouter la clé
reading-openpgp-key-added = Clé OpenPGP de { $address } ajoutée.
reading-openpgp-key-not-added = Cette clé n’a pas pu être ajoutée.

reading-view-eml = Afficher la source
reading-source-title = Source du message
reading-source-tab-full = Message complet
reading-source-tab-headers = En-têtes
reading-source-copy-eml = Copier la source
reading-source-copy-headers = Copier les en-têtes
reading-source-save-eml = Enregistrer la source
reading-source-loading = Chargement de la source…
reading-source-unavailable = La source n’est pas disponible pour ce message.
reading-source-failed = Impossible de charger la source : { $error }
reading-source-truncated = Affichage des 256 premiers Ko pour garder l’interface fluide. Utilisez Copier la source ou Enregistrer la source pour le message complet.
reading-source-too-large = Ce message dépasse 10 Mo et n’a pas été copié dans le presse-papiers. Utilisez Enregistrer la source.
reading-source-copied = Source copiée
reading-source-saved = Enregistré : { $name }
notes-add = Ajouter une note
notes-edit = Modifier la note
notes-placeholder = Écrivez-vous une note…
notes-save = Enregistrer la note
notes-delete = Supprimer la note
notes-deleted = Note supprimée


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = Répondre plus tard
reply-later-remove = Retirer de Répondre plus tard
reply-later-added = { $n ->
    [one] Ajoutée à Répondre plus tard
   *[other] { $n } ajoutées à Répondre plus tard
}
reply-later-removed = { $n ->
    [one] Retirée de Répondre plus tard
   *[other] { $n } retirées de Répondre plus tard
}
# Over the pile's list.
reply-later-count = { $n ->
    [one] 1 à répondre
   *[other] { $n } à répondre
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = Répondre à la suite
reply-later-skip = Passer
reply-later-stop = Arrêter
reply-later-all-answered = Tout est répondu
reply-later-empty-title = Rien à répondre
reply-later-empty-line = Les conversations que vous mettez dans Répondre plus tard attendent ici.

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = Message de { $sender }, { $when }
reading-message-draft-a11y = Brouillon de { $sender }, { $when }
reading-attachments-a11y = Pièces jointes
reading-more-files = +{ $n } autres
reading-more-files-a11y =
    { $n ->
        [one] Afficher { $n } autre pièce jointe
       *[other] Afficher { $n } autres pièces jointes
    }
reading-labels-a11y = Libellés

reading-also-in = Aussi dans { $accounts }

# The Screener: mail from someone the user does not know waits for a yes or a no.
# { $name } is the sender's name or address.
screener-ask = { $name } vous écrit pour la première fois. Accepter ses messages ?
screener-yes = Accepter
screener-no = Bloquer
screener-yes-tip = Accepter : ses messages arriveront dans votre boîte de réception
screener-no-tip = Bloquer : ses messages iront dans Bloqués
screener-let-in = { $name } peut vous écrire
screener-offline = Vous êtes hors ligne. Bloquer un expéditeur demande une connexion.
screener-not-saved = Ce réglage n’a pas pu être modifié.
scam-careful = Méfiez-vous de cet e-mail.
scam-title = Ce message est peut-être une arnaque
scam-title-company = Ce message ne vient peut-être pas de { $company }
scam-look-alike = Le message vient de { $domain }, qui ressemble à { $like } mais est un autre site.
scam-name-in-domain = Le message vient de { $domain }, qui utilise le nom de { $like } mais est un autre site.
scam-other-ending = Le message vient de { $domain }, pas de { $like }.
scam-claims-company = Le nom de l’expéditeur est « { $name } », mais le message vient de { $domain }.
scam-personal-mailbox = Le nom de l’expéditeur est « { $name } », mais le message vient d’une boîte personnelle, { $address }.
scam-unreadable-sender = Le nom de l’expéditeur est « { $name } », mais son adresse est illisible.
scam-hosted-page = Un lien mène à { $opens }, un service où n’importe qui peut créer une page.
scam-link-mismatch = Un lien affiche { $shown } mais ouvre { $opens }.
scam-link-look-alike = Un lien affiche { $shown } mais ouvre { $opens }, qui ressemble seulement au même site.
scam-opens-look-alike = Un lien ouvre { $opens }, conçu pour ressembler à { $like }.
scam-number-link = Un lien ouvre une simple adresse en chiffres, { $opens }.
scam-known-name = { $name } écrit d’habitude depuis { $usual }, pas { $address }.
scam-failed-checks = Le message prétend venir de { $domain }, mais a échoué aux vérifications qui le prouveraient.
scam-address-in-name = Le nom de l’expéditeur affiche une adresse e-mail qui n’est pas la sienne : { $name }.
scam-risky-file = Le fichier { $name } pourrait endommager votre ordinateur.
scam-replies-elsewhere = Les réponses vont à une autre adresse, { $address }.
scam-first-from-domain = Vous ne recevez pas d’e-mails de { $domain } d’habitude.
scam-nameless = Le message vient de { $domain }, mais ses liens mènent à { $opens }, et le texte ne mentionne ni l’un ni l’autre.
scam-hidden-text = Le message cache beaucoup de texte, une astuce pour passer les filtres antispam.
scam-impossible-address = L’adresse de l’expéditeur, { $address }, ne peut pas être réelle.
scam-odd-letters = Des lettres invisibles ou trompeuses sont cachées dans « { $text } ».
scam-your-name = Le nom de l’expéditeur affiche { $name }, qui est le vôtre, mais le message vient d’ailleurs.
scam-mailbox-notice = Le message parle de votre boîte mail, mais rien n’indique que votre fournisseur l’a envoyé.
scam-greets-by-address = Le message vous salue par votre adresse e-mail, pas par votre nom.
scam-only-picture = Le message n’est qu’une image, et rien ne prouve qui l’a envoyé.
scam-to-spam = Déplacer vers Spam
scam-trust = Faire confiance à cet expéditeur
scam-link-title = Ce lien mène ailleurs
scam-link-detail = Le texte indique { $shown }, mais le lien ouvre { $opens }.
scam-link-stay = Ne pas ouvrir
scam-link-open = Ouvrir quand même

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = Historique avec { $name }
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = Tout afficher
reading-person-none = Aucune autre conversation
reading-person-about = À propos de l’expéditeur
reading-person-count =
    { $n ->
        [one] { $n } autre conversation
       *[other] { $n } autres conversations
    }
reading-person-count-over = Plus de { $n } autres conversations
reading-person-show-in = Toujours afficher dans
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name } : { $text }
