# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Nouveau message
compose-reply = Répondre
compose-pill-draft = Brouillon

# Fields
compose-from = De
compose-from-tip = Envoyer depuis une autre adresse
compose-add-account = Ajouter un compte
compose-to = À
compose-cc = Cc
compose-bcc = Cci
compose-subject = Objet
compose-body-placeholder = Écrivez votre message…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Cc Cci
compose-add-cc-bcc = Ajouter Cc et Cci
compose-hide-cc-bcc = Masquer Cc et Cci
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = Afficher les champs d’adresse
compose-hide-addresses = Masquer les champs d’adresse
compose-moving-attachments = Déplacement des pièces jointes…

# The formatting toolbar (tooltips).
compose-format-bold = Gras
compose-format-italic = Italique
compose-format-underline = Souligné
compose-format-link = Lien
compose-format-bullets = Liste à puces
compose-format-numbers = Liste numérotée
compose-format-quote = Citation
compose-format-clear = Effacer la mise en forme

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Détacher
compose-dock = Sous la conversation
compose-open-window = Ouvrir dans sa propre fenêtre
compose-close = Fermer
compose-back-into-window = Remettre dans la fenêtre

# Attachments
compose-attach = Joindre
compose-attach-files = Joindre des fichiers
compose-preview-file = Aperçu
compose-remove-file = Retirer
compose-files-fold = Afficher une ligne
compose-files-unfold = Afficher toutes les pièces jointes
compose-no-folders = Impossible de joindre des dossiers. Compressez-les d’abord.
compose-too-large = Les pièces jointes sont limitées à 25 Mo au total.
compose-paste-picture-failed = Impossible de coller cette image.
compose-paste-file-failed = Impossible de lire un fichier copié.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Envoi…
compose-status-saving = Enregistrement…
compose-status-saved = Enregistré dans Brouillons
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = Enregistré localement
compose-status-sample = Mode exemple : rien n’est envoyé.
# The account it would be sent from is signed out.
compose-status-signed-out = Reconnectez-vous pour envoyer.
compose-status-drop = Déposez des fichiers ici pour les joindre.
compose-discard-draft = Supprimer le brouillon
compose-send-later = Envoyer plus tard
compose-send-later-tip = Envoyé depuis votre { -device } tant que Nimbra est ouvert
compose-send = Envoyer

# Asked when a composer with something written is closed.
compose-save-title = Enregistrer ce brouillon ?
compose-save-detail = Gardez-le dans Brouillons pour le terminer plus tard, ou supprimez ce que vous avez écrit.
compose-discard = Supprimer
compose-cancel = Annuler
compose-save-draft = Enregistrer

# Notices and errors
compose-draft-discarded = Brouillon supprimé
compose-draft-saved = Brouillon enregistré
compose-desk-busy = Terminez d’abord le message dans cette fenêtre, puis remettez celui-ci en place.
compose-not-connected = Ce compte n’est pas encore connecté. Réessayez dans un instant.
compose-sample-mode-drafts = Mode exemple : les brouillons ne sont pas enregistrés.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Le brouillon n’a pas été enregistré : { $error }
compose-not-deleted = Le brouillon n’a pas été supprimé : { $error }
compose-from-not-changed = L’expéditeur n’a pas été modifié : impossible de lire les pièces jointes ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = « { $subject } » demande votre attention : { $error }
compose-still-saving = Ce brouillon est encore en cours d’enregistrement. Réessayez dans un instant.
compose-draft-deleted-elsewhere = Ce brouillon a été supprimé depuis un autre appareil. Continuez à écrire pour l’enregistrer comme nouveau brouillon.
compose-draft-gone-on-send = Non envoyé : ce brouillon a été envoyé ou supprimé depuis un autre appareil. Envoyez à nouveau pour l’envoyer comme nouveau message.
compose-sent-elsewhere = Ce message a déjà été envoyé depuis un autre appareil. Continuez à écrire pour enregistrer vos modifications comme nouveau brouillon.
compose-forwarded-gone = Le message transféré n’est plus sur le serveur, ses pièces jointes ont donc été retirées. Envoyez votre message sans elles, ou transférez à nouveau le message depuis l’endroit où il se trouve maintenant.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Collez ou écrivez le HTML de la signature
compose-editor-signature-tip = Choisir une signature
compose-editor-quote-remove = Supprimer la citation
compose-editor-signature-add = Ajouter une signature
compose-editor-signature-edited = Modifiée
compose-editor-quote-tip = Afficher le message cité
compose-editor-label = Message
compose-editor-link-placeholder = Collez ou saisissez un lien, puis appuyez sur Entrée
compose-smime-sign = Signer avec votre certificat
compose-smime-signed = Signé avec votre certificat
compose-smime-encrypt = Chiffrer
compose-smime-encrypted = Chiffré pour ses destinataires
compose-smime-no-certificate = Ce message doit être signé ou chiffré, mais ce compte n’a pas de certificat sur votre { -device }. Désactivez les deux, ou importez le certificat dans Réglages.
compose-smime-missing =
    { $count ->
        [one] Impossible de chiffrer pour { $addresses } : il n’existe pas encore de certificat pour cette adresse. Un message signé de sa part en apporte un.
       *[other] Impossible de chiffrer pour { $addresses } : il n’existe pas encore de certificats pour ces adresses. Un message signé de chacune en apporte un.
    }
compose-openpgp-sign = Signer avec votre clé OpenPGP
compose-openpgp-signed = Signé avec votre clé OpenPGP
compose-openpgp-attach-key = Joindre ma clé publique
compose-openpgp-key-attached = Votre clé publique est jointe
compose-openpgp-key-not-attached = Votre clé publique n’a pas pu être jointe.
compose-openpgp-no-key = Ce message doit être signé ou chiffré, mais ce compte n’a pas de clé OpenPGP sur votre { -device }. Désactivez les deux, ou ajoutez une clé dans Réglages.
compose-openpgp-missing =
    { $count ->
        [one] Impossible de chiffrer pour { $addresses } : il n’existe pas encore de clé OpenPGP pour cette adresse.
       *[other] Impossible de chiffrer pour { $addresses } : il n’existe pas encore de clés OpenPGP pour ces adresses.
    }
compose-openpgp-find =
    { $count ->
        [one] Trouver la clé
       *[other] Trouver les clés
    }
compose-openpgp-finding =
    { $count ->
        [one] Recherche de la clé…
       *[other] Recherche des clés…
    }
compose-openpgp-none-on-domain =
    { $count ->
        [one] Son propre domaine ne publie pas de clé. Vous pouvez chercher sur keys.openpgp.org, qui saura alors de qui vous cherchiez la clé.
       *[other] Leurs propres domaines ne publient pas de clés. Vous pouvez chercher sur keys.openpgp.org, qui saura alors de qui vous cherchiez les clés.
    }
compose-openpgp-none-on-server =
    { $count ->
        [one] keys.openpgp.org n’a pas non plus de clé pour cette adresse. Demandez-lui de vous envoyer sa clé, ou désactivez Chiffrer.
       *[other] keys.openpgp.org n’a pas non plus de clés pour ces adresses. Demandez-leur de vous envoyer leurs clés, ou désactivez Chiffrer.
    }
compose-openpgp-search-server = Chercher sur keys.openpgp.org
compose-openpgp-search-failed = La recherche n’a pas fonctionné : { $error }
compose-openpgp-found = Clés trouvées. Vous pouvez maintenant envoyer le message chiffré.
compose-format-undo = Annuler
compose-format-redo = Rétablir
compose-format-font = Police
compose-format-size = Taille
compose-format-strikethrough = Barré
compose-format-color = Couleur du texte
compose-format-align = Aligner
compose-format-outdent = Diminuer le retrait
compose-format-indent = Augmenter le retrait
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Largeur fixe
compose-font-wide = Large
compose-font-narrow = Étroite
compose-size-small = Petite
compose-size-normal = Normale
compose-size-large = Grande
compose-size-huge = Énorme
compose-color-background = Couleur de fond
compose-color-text = Couleur du texte
compose-color-default = Couleur par défaut
compose-align-left = Aligner à gauche
compose-align-center = Centrer
compose-align-right = Aligner à droite
compose-editor-link-go = Accéder au lien :
compose-editor-link-change = Modifier
compose-editor-link-remove = Supprimer
compose-image-small = Petite
compose-image-fit = Taille optimale
compose-image-original = Taille d’origine
compose-image-full = Pleine largeur
compose-image-beside = À côté du texte
compose-image-inline = Dans le texte
compose-image-alt = Texte alternatif
compose-image-alt-edit = Modifier le texte alternatif
compose-image-alt-placeholder = Décrivez l’image pour les personnes qui ne la voient pas
compose-image-remove = Supprimer
compose-forgot-attachment = Vous avez écrit « { $word } », mais rien n’est joint. Vouliez-vous joindre des fichiers ?
compose-forgot-subject = Ce message n’a pas d’objet.
compose-add-subject = Ajouter un objet
compose-send-anyway = Envoyer quand même
compose-attachment-words = pièce jointe, pièces jointes, ci-joint, ci-jointe, en pièce jointe, je joins
compose-answer-reply = Réponse
compose-answer-reply-all = Réponse à tous
compose-answer-forward = Transfert
compose-answer-tip = Répondre, répondre à tous ou transférer

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = Message
compose-toolbar-a11y = Mise en forme
compose-remove-recipient-a11y = Retirer { $address }
compose-attachments-a11y = Pièces jointes
compose-suggestions-a11y = Suggestions
compose-signature-a11y = Signature
compose-quoted-a11y = Message cité
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position } sur { $count }
compose-suggestion-address-a11y = { $address }, { $position } sur { $count }

compose-editor-quote-failed = Aperçu indisponible. La citation sera envoyée.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Modèles
compose-templates-search = Rechercher des modèles
compose-templates-none = Aucun modèle enregistré
compose-templates-none-yet = Aucun modèle pour l’instant. Créez-en un avec « Nouveau modèle » dans Réglages › Rédaction, ou avec « Enregistrer comme modèle » en écrivant un message.
compose-templates-save = Enregistrer comme modèle…
compose-templates-manage = Gérer les modèles…
compose-templates-save-title = Enregistrer comme modèle
compose-templates-save-detail = Enregistre l’objet et le message. Les destinataires, les pièces jointes, votre signature et le texte cité ne sont pas inclus.
compose-templates-name = Nom du modèle
# The name a template gets when none is typed.
compose-templates-untitled = Sans titre
compose-templates-replace = Remplacer
compose-templates-do-save = Enregistrer
compose-templates-replaces = Un modèle porte déjà ce nom. Le remplacer ?
# Under the name field until a name already used is typed.
compose-templates-replace-how = Pour remplacer un modèle existant, saisissez son nom.
compose-templates-saved = Enregistré comme modèle « { $name } »
compose-templates-empty = Écrivez quelque chose dans le message pour l’enregistrer comme modèle.
compose-templates-too-large = Trop volumineux pour un modèle. Retirez une image et réessayez.
compose-templates-full = Vous pouvez avoir jusqu’à { $n } modèles. Supprimez-en un dans Réglages › Rédaction.
compose-templates-no-room = Il n’y a plus de place pour vos modèles. Supprimez-en un dans Réglages › Rédaction.
compose-templates-taken = Un autre modèle porte déjà ce nom.
scam-reply-note = Ce message a été envoyé par { $name } <{ $address }>, mais les réponses vont à { $reply }, une adresse à laquelle vous n’avez jamais écrit.
scam-reply-warned = L’e-mail auquel vous répondez est peut-être une arnaque. Votre réponse irait à { $reply }, une adresse à laquelle vous n’avez jamais écrit, et non à { $address }.
scam-reply-instead = Répondre plutôt à { $address }
