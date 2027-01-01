# Settings › General

settings-language = Langue
settings-language-detail = Menus, réglages et avis. Système utilise la langue choisie sur votre { -device }.
settings-language-system = Système

# The sections, in the sidebar and as each page's title.
settings-tab-general = Général
settings-tab-accounts = Comptes
settings-tab-appearance = Apparence
settings-tab-reading = Lecture
settings-tab-composing = Rédaction
settings-tab-notifications = Notifications
settings-tab-privacy = Confidentialité et sécurité
settings-tab-assistants = Assistants MCP
settings-tab-filters = Filtres
settings-tab-shortcuts = Raccourcis
settings-tab-about = À propos
settings-tab-diagnostics = Diagnostic
settings-sections-a11y = Sections des réglages

settings-cancel = Annuler

# Placeholders of Settings' fields: a new signature's name, the name mail goes out with
# (a sample person's name), an added address's name, and the search fields.
settings-signature-name-placeholder = Sans titre
settings-address-name-placeholder = Jean Dupont
settings-template-recipients-placeholder = nom@example.com
settings-always-bcc-placeholder = archives@example.com
settings-alias-name-placeholder = Nom
settings-search = Rechercher un réglage
settings-shortcuts-search = Rechercher un raccourci

# Settings search results.
settings-search-empty = Aucun réglage correspondant

# Settings › Diagnostics

settings-diagnostics-detail = Un rapport sur l’état de Nimbra, pour aider à résoudre un problème, comme un compte qui ne finit pas de se charger. Il est créé sur votre { -device } et ne part nulle part tant que vous ne l’envoyez ou ne le copiez pas. Les adresses, mots de passe et connexions sont masqués, et aucun de vos messages n’y figure.
settings-diagnostics-making = Création du rapport…
settings-diagnostics-email = Envoyer au support
# { $address } is support's email address.
settings-diagnostics-emailed = Un message à { $address } est ouvert dans la fenêtre principale, avec le rapport en pièce jointe. Décrivez ce qui s’est passé, puis envoyez-le.
settings-diagnostics-copy = Copier
settings-diagnostics-copied = Copié. Collez-le dans un message à { $address } ou dans un rapport sur GitHub.
settings-diagnostics-log = Afficher le fichier journal
settings-diagnostics-refresh = Actualiser
# The page's explanation, and under it, beside a lock, what is never in the report
# (settings-diagnostics-detail, in two).
settings-diagnostics-intro = Un rapport sur l’état de Nimbra, pour aider à résoudre un problème, comme un compte qui ne finit pas de se charger. Il est créé sur votre { -device } et ne part nulle part tant que vous ne l’envoyez ou ne le copiez pas.
settings-diagnostics-private = Les adresses, mots de passe et connexions sont masqués, et aucun de vos messages n’y figure.
# The summary card: when the report was made, and the mailbox shown with its state.
settings-diagnostics-made = Rapport créé
settings-diagnostics-mailbox = Boîte affichée
settings-diagnostics-state-sample = Exemples de messages
settings-diagnostics-state-signed-out = Déconnecté
settings-diagnostics-state-signing-in = Connexion en cours
settings-diagnostics-state-loading = Chargement
settings-diagnostics-state-loaded = Chargée
settings-diagnostics-state-failed = Échec
# Under the mailbox's state while the first load waits on a server. { $n } is the count,
# for the plural; { $count } is the same count as shown.
settings-diagnostics-busy =
    { $n ->
        [one] En attente du serveur, 1 essai
       *[other] En attente du serveur, { $count } essais
    }
# The Accounts card: each account by its kind, "Shown" on the one shown, and how far its
# mail has come down to this computer.
settings-diagnostics-no-accounts = Aucun compte pour l’instant
settings-diagnostics-shown = Affiché
settings-diagnostics-all-kept = Tout conservé
settings-diagnostics-downloading = Téléchargement
settings-diagnostics-paused = En pause
settings-diagnostics-stopped = Arrêté
settings-diagnostics-not-started = Pas commencé
# { $count } is the number of conversations kept, as shown ("2,841").
settings-diagnostics-conversations =
    { $n ->
        [one] { $count } conversation
       *[other] { $count } conversations
    }
# After the conversations: { $month } is the oldest month kept ("December 2025").
settings-diagnostics-back-to = jusqu’en { $month }
# In amber under an account. { $why } is why its download last stopped.
settings-diagnostics-error = Dernière erreur : { $why }
# Then what waits to go out, its parts after it ("Waiting to go out · 3 changes").
settings-diagnostics-waiting = En attente d’envoi
settings-diagnostics-changes =
    { $n ->
        [one] { $count } modification
       *[other] { $count } modifications
    }
settings-diagnostics-stuck =
    { $n ->
        [one] Arrêté une fois
       *[other] Arrêté { $count } fois de suite
    }
# { $said } is what the app's log said of the last try, as it was written.
settings-diagnostics-last-try = Dernier essai : { $said }
# The log's last lines, folded under its title with how many there are.
settings-diagnostics-log-title = Journal
settings-diagnostics-lines =
    { $n ->
        [one] { $count } ligne
       *[other] { $count } lignes
    }
settings-diagnostics-no-log = Il n’y a pas de journal sur ce système.
settings-diagnostics-log-empty = Le journal est vide.
# In the log's title: each line wrapped, rather than on one line scrolling sideways.
settings-diagnostics-wrap = Retour à la ligne
# Clear log, in the log's title, and the question it asks first.
settings-diagnostics-clear = Effacer le journal
settings-diagnostics-clear-title = Effacer le journal ?
settings-diagnostics-clear-detail = Le journal de Nimbra sur cet ordinateur est vidé, et les nouvelles lignes commencent dès maintenant. Cette action est irréversible.
settings-diagnostics-clear-confirm = Effacer
settings-diagnostics-clear-failed = Le journal n’a pas pu être effacé.

# Settings › Privacy & Security › Screener

settings-screener = Gatekeeper
settings-screener-what = Le premier message d’une personne que vous ne connaissez pas attend dans Gatekeeper que vous l’acceptiez ou le bloquiez. Il n’apparaît pas dans la boîte de réception et n’envoie pas de notification. Les autres apps de messagerie l’affichent toujours.

# Settings › Privacy & Security › Blocked senders

settings-blocked = Expéditeurs bloqués
settings-blocked-what = Leurs messages vont directement dans le libellé Bloqués, marqués comme lus, sans notification.
settings-blocked-how = Pour bloquer quelqu’un, ouvrez son message et choisissez Bloquer dans le menu ⋯ de ce message.
settings-blocked-none = Personne n’est bloqué
settings-blocked-unblock = Débloquer
# Beside "Blocked senders" when no one is blocked (else the number).
settings-blocked-count-none = Aucun

# A notice when the system refused to make Nimbra the default mail app.
settings-mail-app-not-made =
    { $os ->
        [macos] macOS n’a pas fait de Nimbra l’app de messagerie par défaut. Réessayez dans un instant.
        [windows] Windows n’a pas fait de Nimbra l’app de messagerie par défaut. Réessayez dans un instant.
       *[linux] Votre système n’a pas fait de Nimbra l’app de messagerie par défaut. Réessayez dans un instant.
    }

# The dialog before removing an account.
settings-sign-out = Se déconnecter
# { $email } is the account's address.
settings-sign-out-title = Se déconnecter de { $email } ?
settings-sign-out-detail = Nimbra se déconnecte de ce compte et supprime ses messages et vos notes à leur sujet de votre { -device }. Ses messages sur le serveur, et vos autres comptes, restent tels quels.
# Under it, when the account still has something waiting; { $n } is how many.
settings-sign-out-unsent =
    { $n ->
        [one] { $n } message n’a pas encore été envoyé. La déconnexion le supprime.
       *[other] { $n } messages n’ont pas encore été envoyés. La déconnexion les supprime.
    }
settings-sign-out-changes =
    { $n ->
        [one] { $n } modification n’est pas encore arrivée sur le serveur. Elle sera perdue à la déconnexion.
       *[other] { $n } modifications ne sont pas encore arrivées sur le serveur. Elles seront perdues à la déconnexion.
    }
settings-sign-out-scheduled =
    { $n ->
        [one] { $n } message programmé ne sera pas envoyé. Il reste dans Brouillons.
       *[other] { $n } messages programmés ne seront pas envoyés. Ils restent dans Brouillons.
    }
# The switch beside each account in Settings › Accounts: off, Nimbra stops checking the
# account and leaves it out of the main window, keeping its sign-in and mail.
settings-account-turn-off = Désactiver le compte
settings-account-turn-on = Activer le compte
# The switch's tip when the account is the only one on.
settings-account-last-on = Au moins un compte reste activé

# Settings › General

settings-login = Ouvrir Nimbra à l’ouverture de session
settings-check-every = Relever le courrier
# The choices of how often to check: "10 s", "1 min".
settings-seconds = { $n } s
settings-minutes = { $n } min
settings-save-to = Enregistrer les pièces jointes dans
settings-save-downloads = Téléchargements
# The choice that picks a folder (before one is picked).
settings-save-other = Autre…
settings-save-ask = Demander à chaque fois
# The button of the system's folder picker.
settings-save-choose = Choisir
# { $folder } is the folder's name.
settings-save-ask-detail = Demande pour chaque fichier, en partant de { $folder }.
# Nimbra's icon in the tray (the menu bar on a Mac), and closing the window leaving it running.
settings-tray =
    { $os ->
        [macos] Afficher Nimbra dans la barre des menus
       *[other] Garder Nimbra dans la zone de notification
    }
settings-tray-detail =
    { $os ->
        [macos] Ouvrez Nimbra, relevez le courrier ou quittez depuis son icône dans la barre des menus.
       *[other] Fermer la fenêtre laisse Nimbra ouvert dans la zone de notification, où il relève le courrier et vous prévient. Quittez depuis le menu de son icône.
    }
# Linux, on a desktop with no tray (GNOME without an extension): in place of the two above.
settings-tray-none = Garder Nimbra ouvert en arrière-plan
settings-tray-none-detail = Fermer la fenêtre laisse Nimbra ouvert : il relève le courrier et vous prévient. Ouvrez à nouveau Nimbra pour retrouver la fenêtre, ou appuyez sur { -mod }Q dans celle-ci pour quitter.
settings-auto-update = Mettre à jour automatiquement
# What the update check does: where it looks differs (the Mac's feed is on nimbra.me,
# Windows' on Nimbra's GitHub releases, Linux's package source).
settings-auto-update-detail =
    { $os ->
        [macos] Cherche une nouvelle version sur nimbra.me toutes les quelques heures, la télécharge en arrière-plan et vous propose de redémarrer. La vérification n’envoie rien d’autre que la requête.
        [windows] Cherche une nouvelle version parmi les publications de Nimbra sur GitHub toutes les quelques heures, la télécharge en arrière-plan et vous propose de redémarrer. La vérification n’envoie rien d’autre que la requête.
       *[linux] Cherche une nouvelle version sur nimbra.me toutes les quelques heures et vous la propose. Votre système l’installe depuis le dépôt de paquets de Nimbra, puis vous redémarrez. La vérification n’envoie rien d’autre que la requête.
    }
settings-auto-update-detail-github = Cherche une nouvelle version parmi les publications de Nimbra sur GitHub toutes les quelques heures, la télécharge en arrière-plan et vous propose de redémarrer. La vérification n’envoie rien d’autre que la requête.
settings-mail-app = App de messagerie par défaut
settings-mail-app-make-default = Définir par défaut
settings-mail-app-windows = Ouvre les Paramètres de Windows, où vous choisissez Nimbra pour les e-mails.

# Settings › Accounts

settings-account-add = Ajouter un compte
settings-no-account = Aucun compte pour l’instant
settings-drag-to-reorder = Faites glisser pour réorganiser
# Tooltips of an account's photo.
settings-account-choose-picture = Choisir une image
settings-account-remove-picture = Retirer l’image
settings-account-sign-in-again = Se reconnecter
settings-account-sign-in-again-tip = Se connecter avec un nouveau mot de passe ou une nouvelle clé d’API
# A Fastmail account's button, for a new API token.
settings-account-new-token = Nouveau jeton
settings-account-new-token-tip = Se connecter avec un nouveau jeton d’API
settings-account-photo-sign-in-tip = Pour afficher votre photo Microsoft
settings-account-photo-microsoft = Afficher votre photo Microsoft
settings-account-photo-microsoft-detail = Cliquez sur Se reconnecter ci-dessus pour que Microsoft la partage. En attendant, vous pouvez choisir une image à vous.
settings-account-photo-google = Afficher votre photo Google
settings-account-photo-google-detail = Autorisez une fois votre profil de base dans votre navigateur, avec ce même compte.
settings-account-photo-allow = Autoriser
settings-account-photo-letter = Une lettre au lieu de votre photo ?
settings-account-photo-letter-detail = Google donne cette image à toutes les apps. La vôtre nécessite l’API People activée dans le projet Google Cloud de Nimbra.
settings-account-photo-check-again = Vérifier à nouveau
settings-account-photo-none = Google n’a pas de photo pour ce compte
settings-account-photo-none-detail = Si vous en avez défini une, l’administrateur de votre Workspace la cache peut-être aux apps.

# Settings › Appearance

settings-theme = Thème
settings-theme-system = Système
settings-theme-light = Clair
settings-theme-dark = Sombre
settings-colors = Couleurs
# The sets of colours' names.
settings-colors-nimbra = Nimbra
settings-colors-mono = Mono
settings-colors-one = One
settings-colors-nord = Nord
settings-colors-jetbrains = JetBrains
settings-colors-meridian = Meridian
settings-colors-catppuccin = Catppuccin
settings-colors-tokyonight = Tokyo Night
settings-colors-gruvbox = Gruvbox
settings-colors-rosepine = Rosé Pine
settings-colors-custom = Personnalisé
settings-theme-json = Thème en JSON
settings-theme-json-detail = Copiez ces couleurs pour les partager, ou collez un thème qu’on vous a partagé.
settings-theme-json-copied = Copié. Collez-le où vous voulez pour le partager.
settings-theme-json-pasted = Le thème collé remplace vos couleurs personnalisées
settings-theme-json-pasted-name = « { $name } » remplace vos couleurs personnalisées
settings-theme-json-none = Il n’y a pas de thème dans le presse-papiers. Copiez son JSON, puis collez-le ici.
settings-theme-json-bad-color = { $field } vaut « { $value } », pas une couleur comme #6e5cf6
settings-community-themes = Thèmes de la communauté
settings-community-themes-detail = Une galerie dans votre navigateur : copiez-y un thème, puis collez-le ici.
settings-community-themes-open = Parcourir
settings-custom-start = Partir de
settings-custom-start-detail = Copie les couleurs claires et sombres d’un ensemble, à modifier ensuite
settings-custom-start-pick = Choisir…
settings-custom-editing = Modification
settings-custom-editing-detail = Les thèmes clair et sombre ont chacun leurs couleurs
settings-custom-background = Arrière-plan
settings-custom-text = Texte
settings-custom-sidebar = Barre latérale
settings-custom-sidebar-text = Texte de la barre latérale
settings-custom-icons = Icônes de la barre latérale
settings-custom-icons-detail = Dossiers et libellés chacun dans sa couleur, ou tous dans celle du texte de la barre latérale
settings-custom-icons-color = Multicolore
settings-custom-icons-plain = Une couleur
settings-custom-accent = Accent
settings-custom-gradient-end = Fin du dégradé
settings-custom-alert = Suppression et alertes
settings-custom-star = Étoiles et rappels
settings-custom-done = Terminé
settings-custom-hex-detail = Une couleur hex, ou l’une de celles-ci
settings-custom-low-contrast = Du texte peut être difficile à lire sur son arrière-plan
settings-custom-send = Envoyer
settings-interface-size = Taille de l’interface
settings-interface-size-detail = Tout le contenu des fenêtres de Nimbra ({ -alt }{ -mod }+ et { -alt }{ -mod }−)
settings-follow-text-size = Suivre la taille du texte du système
settings-follow-text-size-detail = La taille de l’interface grandit avec la taille du texte choisie dans les réglages d’accessibilité du système
settings-text-size = Taille du texte des messages
# { $size } is the size's name, in lowercase ("default").
settings-text-size-detail = Le texte de vos e-mails : { $size } ({ -mod }+ et { -mod }−)
settings-contrast = Contraste
settings-contrast-detail = Augmenté dessine le texte et les bords plus nettement. Système suit les réglages d’accessibilité du système.
settings-contrast-system = Système
settings-contrast-increased = Augmenté
settings-scrollbars = Afficher les barres de défilement
settings-scrollbars-detail = Une barre à côté de chaque liste et e-mail qui défile, pour voir où vous en êtes et la faire glisser.
settings-app-icon = Icône de l’app
settings-inbox-type = Type de boîte de réception
settings-inbox-categories-off = Désactivé
settings-inbox-categories-categories = Catégories
settings-inbox-categories-important-other = Important et autres
settings-inbox-default = Par défaut
settings-inbox-starred-first = Suivis en premier
settings-reading-pane = Volet de lecture
settings-pane-right = À droite de la liste
settings-pane-below = Sous la liste
settings-pane-no-split = Sans partage
settings-density = Densité
settings-density-default = Par défaut
settings-density-comfortable = Confortable
settings-density-compact = Compacte
settings-separation = Entre les messages
settings-separation-none = Rien
settings-separation-lines = Lignes
settings-separation-stripes = Bandes
settings-subject-own-line = Objet sur sa propre ligne
settings-subject-own-line-detail = Dans la liste des messages, le début de l’e-mail s’affiche sous l’objet.
settings-two-line-preview = Aperçu sur deux lignes
settings-two-line-preview-detail = Sous l’objet, le début de l’e-mail tient sur deux lignes, dans la hauteur d’une seule.
settings-unread-stand-out = Faire ressortir les e-mails non lus
settings-unread-stand-out-detail = E-mails non lus en gras, e-mails lus plus discrets.
settings-account-colors = Couleurs des comptes
settings-account-colors-detail = Dans une liste de plusieurs comptes, comme Toutes les boîtes de réception, une fine barre à gauche de chaque e-mail montre la couleur de son compte. Un anneau de la même couleur entoure la photo du compte dans la barre latérale : faites un clic droit sur le compte pour changer sa couleur.
settings-inbox-zero = Inbox Zero
# What Inbox Zero shows: the sun or the moon as the clock puts them, or the old big headline.
settings-inbox-zero-daylight = Soleil et lune
settings-inbox-zero-classic = Classique
settings-row-buttons = Boutons sur une conversation, jusqu’à quatre
settings-worded-buttons = Texte sur les boutons de la barre d’outils
settings-worded-buttons-detail = Quand il y a la place, avec Réponse, Réponse à tous et Transfert parmi eux.
settings-column-titles = Titres des colonnes
settings-column-titles-detail = De, Objet et Reçu au-dessus de la liste.
settings-checkboxes = Toujours afficher les cases à cocher
settings-checkboxes-detail = À la place des photos des expéditeurs, et pas seulement sous le pointeur.
settings-mailbox-names = Noms des boîtes
settings-mailbox-names-detail = Comment s’appellent Envoyés, Terminés, Spam et Corbeille. Rien ne change sur le serveur.
# The mark on an email to come back to: a star, or a flag as in Apple Mail and Outlook.
settings-mark = Étoile ou drapeau
settings-mark-detail = Comment s’affiche un e-mail que vous marquez pour y revenir. Dans les autres applications, les deux sont la même marque.
settings-mark-star = Étoile
settings-mark-flag = Drapeau
settings-row-button-done = Marquer comme terminé
settings-row-button-snooze = Reporter
settings-row-button-remind = Me rappeler sans réponse
settings-row-button-read = Marquer comme lu ou non lu
settings-row-button-star = Suivre
settings-row-button-trash = Placer dans la corbeille
settings-row-button-spam = Signaler comme spam
settings-newest-first = Message le plus récent en premier
settings-newest-first-detail = Les conversations s’ouvrent avec le dernier message en haut.
settings-conversations = Regrouper les messages en conversations
settings-conversations-detail = Les réponses sont réunies sur une seule ligne. Désactivé, la liste affiche chaque e-mail séparément.
settings-group-by-sender = Regrouper les e-mails par expéditeur
settings-group-by-sender-detail = Les conversations avec une seule personne ou un seul service partagent une ligne.
# Settings › Appearance: layouts to start from. { $preset } is one's name: Nimbra, Gmail,
# Apple Mail or Outlook.
settings-presets = Préréglages
settings-presets-detail = Une disposition de départ. Elle règle le volet de lecture, la liste, la barre d’outils et les noms des boîtes, ainsi que les conversations, l’ordre des messages et l’endroit où s’ouvre un nouveau message. Vous pouvez ensuite changer chaque réglage.
settings-presets-changed =
    { $n ->
        [one] Un réglage modifié par rapport à { $preset }
       *[other] { $n } réglages modifiés par rapport à { $preset }
    }
# The dialog before a preset replaces settings changed by hand.
settings-presets-title = Utiliser le préréglage { $preset } ?
settings-presets-confirm = Utiliser { $preset }
settings-presets-asks =
    { $n ->
        [one] Il remplace le réglage de disposition que vous avez modifié.
       *[other] Il remplace les { $n } réglages de disposition que vous avez modifiés.
    }
settings-deduplicate-mail = Regrouper les e-mails en double
settings-deduplicate-mail-detail = Quand le même e-mail arrive dans plusieurs de vos comptes, Toutes les boîtes de réception l’affiche sur une seule ligne et vous n’êtes averti qu’une fois. Ce que vous en faites s’applique à toutes les copies.
settings-pictures = Photos de profil

# The mail text size's names, in Settings and over each message.
settings-text-size-small = Petite
settings-text-size-default = Par défaut
settings-text-size-medium = Moyenne
settings-text-size-large = Grande
settings-text-size-extra-large = Très grande
settings-text-size-huge = Énorme
settings-text-size-largest = Maximale
# The popover's line and a notice: { $size } is the size's name ("Large text size").
settings-text-size-named = Taille de texte : { $size }
settings-text-size-back-to-default = Revenir à la taille par défaut

# The app icons' names (Settings › Appearance › App Icon).
settings-app-icon-nimbra = Automatique
settings-app-icon-nimbra-light = Nimbra clair
settings-app-icon-nimbra-dark = Nimbra sombre
settings-app-icon-daybreak = Aube
settings-app-icon-borealis = Boréale
settings-app-icon-ember = Braise
settings-app-icon-tide = Marée
settings-app-icon-graphite = Graphite
settings-app-icon-paper = Papier
settings-app-icon-full-moon = Pleine lune
settings-app-icon-synthwave = Synthwave
settings-app-icon-sakura = Sakura
settings-app-icon-spectrum = Spectre
settings-app-icon-luxe = Luxe
settings-app-icon-blue-moon = Lune bleue
settings-app-icon-lunar-tide = Marée lunaire
settings-app-icon-starlight = Lumière des étoiles
settings-app-icon-detail = Affichée dans { -dock }, même quand Nimbra est fermé.

# Settings › Privacy & Security › Contacts and Profile Pictures

settings-contacts = Contacts
settings-apple-contacts = Contacts Apple
# The buttons under what went wrong with Apple Contacts.
settings-contacts-try-again = Réessayer
settings-contacts-allow = Autoriser l’accès
settings-contacts-open-settings = Ouvrir Réglages Système
settings-encrypted-dns = DNS chiffré
settings-encrypted-dns-detail = Les recherches d’images passent par 1.1.1.1 en HTTPS.

# Settings › Reading

settings-mark-read = Marquer comme lu
settings-mark-read-opened = À l’ouverture
settings-mark-read-after =
    { $n ->
        [one] Après { $n } seconde
       *[other] Après { $n } secondes
    }
settings-mark-read-manually = Manuellement
settings-keep-read = Garder dans Non lus les e-mails lus
settings-keep-read-detail = Une conversation ouverte dans Non lus y reste jusqu’à ce que vous quittiez la liste et y reveniez.
settings-space-next-unread = Espace ouvre le prochain non lu
settings-space-next-unread-detail = À la fin d’un message, Espace passe à la prochaine conversation non lue.
# Where in the message list a message lands: top, middle or bottom.
settings-landing = Position du message suivant
settings-landing-detail = Quand ↓ ou J passe à un message qui n’est pas entièrement visible.
settings-landing-top = En haut
settings-landing-middle = Au milieu
settings-landing-bottom = En bas
settings-attachments = Afficher les pièces jointes
settings-attachments-below = Sous le message
settings-attachments-above = Au-dessus du message
settings-file-pictures = Afficher les vignettes des pièces jointes
settings-file-pictures-detail = Images, téléchargées à l’ouverture d’un message ayant jusqu’à 5 Mo de pièces jointes. Jamais dans Spam.
settings-file-pictures-detail-pdf = Images et PDF, téléchargés à l’ouverture d’un message ayant jusqu’à 5 Mo de pièces jointes. Jamais dans Spam.
settings-original = Afficher la mise en forme d’origine
settings-original-detail = Appuyez sur ⇧V pour changer un seul message.
settings-renderer = Moteur d’affichage des e-mails
settings-renderer-detail = Blitz dessine les e-mails dans Nimbra même, en Rust. Il est récent : certains e-mails peuvent mal s’afficher.
settings-renderer-no-webkit = WebKit ne peut pas fonctionner sur cet ordinateur, Blitz dessine donc les e-mails.
settings-editor = Éditeur de messages
settings-editor-detail = L’éditeur de Nimbra est récent. Il s’applique aux messages ouverts à partir de maintenant ; un message qu’il ne peut pas conserver en entier s’ouvre dans celui de WebKit.
settings-editor-no-webkit = WebKit ne peut pas fonctionner sur cet ordinateur, les messages s’écrivent donc dans l’éditeur de Nimbra.
settings-editor-forced = NIMBRA_EDITOR impose l’éditeur { $editor } pour cette session ; le choix fait ici s’applique au prochain démarrage sans cette variable.
settings-renderer-forced = NIMBRA_HTML confie l’affichage des e-mails à { $engine } pour cette session ; le choix fait ici s’applique au prochain démarrage sans cette variable.
settings-images = Charger les images distantes
settings-images-detail = Les images peuvent indiquer aux expéditeurs que vous avez ouvert leur message.
settings-images-from = Toujours charger les images de
settings-images-from-what = Leurs images distantes se chargent même quand les images sont désactivées, si l’e-mail prouve qu’il vient bien d’eux.
settings-images-from-how = Pour ajouter un expéditeur ou un domaine, choisissez « Toujours de » sous « Charger les images » dans l’un de leurs e-mails.
settings-images-from-none = Personne pour l’instant
settings-images-from-remove = Retirer
settings-reader-images = Afficher les images en mode lecture
settings-reader-images-detail = Désactivez pour une lecture épurée. Vous pouvez toujours afficher les images d’un e-mail.
settings-dark-emails = Assombrir les e-mails en thème sombre
settings-dark-emails-detail = Les images gardent leurs couleurs.

# Settings › Composing

settings-undo-send = Annuler l’envoi
settings-undo-send-off = Désactivé
settings-quote = Inclure l’original dans les réponses
settings-done-after-answer = Marquer comme terminé après une réponse ou un transfert
settings-done-after-answer-detail = Une fois le message envoyé, la conversation quitte la boîte de réception, comme avec Terminé.
settings-send-from = Envoyer les nouveaux messages depuis
settings-send-from-detail = Utilisé dans Toutes les boîtes de réception et pour les liens venant d’autres apps. Dans un seul compte, sa propre adresse est utilisée.

# Settings › Composing › Addresses

settings-addresses = Adresses
settings-addresses-no-account = Ajoutez un compte pour envoyer depuis ses autres adresses.
settings-addresses-account = Compte
settings-addresses-account-gmail = Les adresses depuis lesquelles ce compte peut envoyer, telles que Gmail les liste.
settings-addresses-account-jmap = Les adresses depuis lesquelles ce compte peut envoyer, telles que son serveur les liste, et celles que vous ajoutez.
settings-addresses-account-other = Les autres adresses depuis lesquelles ce compte envoie. Une réponse part de celle à laquelle le message a été envoyé.
settings-addresses-name = Votre nom
settings-addresses-name-detail = Les messages de cette adresse partent avec ce nom, comme dans « Jean Dupont <jean@dupont.fr> ». Laissez vide pour n’envoyer que l’adresse.
settings-always-bcc = Toujours en Cci
settings-always-bcc-detail = Chaque message envoyé par ce compte, réponses et transferts compris, part aussi vers ces adresses en Cci. Séparez-les par des virgules. Retirez-en une d’un message dans son champ Cci.
# { $address } is where replies go.
settings-addresses-reply-to = Réponses à { $address }
# A pill beside an address that Gmail lists.
settings-addresses-from-gmail = De Gmail
# A pill: { $server } is the SMTP server Gmail sends the address's mail through.
settings-addresses-via = Via { $server }
# A pill: { $server } is the provider's name ("Fastmail").
settings-addresses-from-server = De { $server }
settings-addresses-gmail-default = Les nouveaux messages partent de celle-ci, comme dans Gmail.
settings-addresses-default = Par défaut
settings-addresses-make-default = Définir par défaut
settings-addresses-default-detail = Les nouveaux messages partent de celle-ci, dans ce compte et dans Toutes les boîtes de réception.
settings-addresses-remove = Retirer l’adresse
settings-addresses-unaligned = Gmail l’envoie depuis ses propres serveurs, donc certains destinataires peuvent la traiter comme du spam. Dans Gmail, envoyez-la par son propre serveur SMTP, ou ajoutez Gmail aux enregistrements SPF et DKIM de son domaine.
settings-addresses-add-gmail = Ajouter une adresse
settings-addresses-add-gmail-detail = Gmail vérifie d’abord qu’elle vous appartient. Nimbra la récupère quand elle est prête.
settings-addresses-open-gmail = Ouvrir les paramètres Gmail
settings-addresses-add = Ajouter
# Under the card of addresses.
settings-addresses-caption-gmail = Elles viennent de « Envoyer des e-mails en tant que » dans Gmail et restent synchronisées. Gmail n’envoie depuis une adresse qu’une fois celle-ci confirmée.
settings-addresses-caption-jmap = Ajoutez d’abord l’adresse comme identité dans les réglages de votre fournisseur. Nimbra la récupère quand elle est prête, et n’envoie depuis une adresse saisie que si une identité la couvre.
settings-addresses-caption-other = Configurez d’abord l’adresse chez votre fournisseur de messagerie. Nimbra l’utilise via le serveur de ce compte, et un serveur qui ne la connaît pas peut refuser le message ou l’envoyer depuis votre propre adresse.
# Why an address typed in could not be added.
settings-addresses-not-an-address = Ce n’est pas une adresse e-mail.
settings-addresses-own-address = C’est l’adresse du compte lui-même.
settings-addresses-already-there = Cette adresse est déjà là.

# Settings › Composing › Signatures

settings-signatures = Signatures
settings-signatures-by-address = Signatures par adresse
settings-signature-gmail-own = Gmail a une signature pour cette adresse. Utilisez-la par défaut pour ce compte.
settings-signature-use-gmail = Utiliser celle de Gmail
settings-signature-use-gmail-tip = Ajoute la signature que Gmail a pour cette adresse
settings-signature-account-default = Par défaut du compte
settings-signature-none = Aucune signature
settings-signatures-no-account = Ajoutez un compte pour lui donner des signatures.
settings-signatures-account = Chaque compte a ses signatures, et celles partagées par tous.
# A notice: { $n } is how many signatures an account can have.
settings-signature-limit = Un compte peut avoir { $n } signatures.
settings-signature-new = Nouvelle signature
settings-signature-sent-with = Envoyé avec Nimbra
# Beside the default signature, and its badge.
settings-signature-default = Par défaut
settings-signature-make-default = Définir par défaut
settings-signature-none-detail-empty = Les messages de ce compte n’ont pas de signature. Créez-en une avec Nouvelle signature.
settings-signature-none-detail = Les messages de ce compte commencent sans signature. Choisissez-en une dans l’éditeur quand vous le souhaitez.
settings-signature-shared = Utiliser dans tous les comptes
settings-signature-shared-detail = La même signature dans tous vos comptes. Une modification ici s’applique à chacun.
# Over the signature's name field (shown in capitals).
settings-signature-name = Nom
settings-signature-delete = Supprimer la signature
# The editor's three forms.
settings-signature-text = Texte
settings-signature-html = HTML
settings-signature-preview = Aperçu
settings-signature-mode-a11y = Format de la signature
settings-signature-text-hint = Mise en forme comme un message : { -mod }B, { -mod }I, { -mod }U et { -mod }K pour les liens.
settings-signature-html-hint = Les scripts, formulaires et liens dangereux sont retirés à l’enregistrement.
settings-signature-preview-hint = Les images sont conservées sur votre { -device }.
settings-signature-image-private = Une image n’a pas pu être chargée : son adresse se trouve sur un réseau privé. Utilisez « Ajouter une image… » pour l’ajouter depuis un fichier.
settings-signature-image-failed = Une image n’a pas pu être chargée. Vérifiez son adresse ou réessayez avec « Actualiser les images ».
settings-signature-refresh-images = Actualiser les images
settings-signature-ai-tip = La créer avec l’aide à la rédaction
settings-signature-ai-placeholder = Décrivez votre signature : nom, fonction, téléphone, liens…
settings-signature-ai-change = Demandez un changement : plus petite, un lien, deux colonnes…
settings-signature-ai-hint = Dites ce qu’elle doit contenir : votre nom, fonction, entreprise, téléphone, site web et couleurs. Pour un logo, donnez son adresse https://. Chaque réponse remplace la signature, et Annuler rétablit la précédente.
settings-signature-ai-go = Créer
settings-signature-ai-stop = Arrêter
settings-signature-ai-writing = Rédaction de votre signature…
settings-signature-ai-notice = Cela envoie votre demande, et votre signature actuelle, à { $provider }, selon ses conditions. La question ne vous sera posée qu’une fois.
settings-signature-ai-undo = Annuler
settings-signature-ai-undo-tip = Revenir à la signature d’avant les changements de l’aide à la rédaction
settings-signature-html-only = Cette signature contient du HTML que l’éditeur de texte ne peut pas conserver. Modifiez-la en HTML.
settings-signature-edit-html = Modifier en HTML
settings-signature-empty = Cette signature est vide.
settings-signature-placeholder = Écrivez votre signature…
# The signature's picture (a logo), in rows under its editor. It is sent inside each
# message, not as an attachment.
settings-signature-picture = Image
settings-signature-picture-detail = Un logo ou une photo : PNG, JPEG, GIF ou WebP. L’image est intégrée à chaque message, pas en pièce jointe. Elle s’insère au curseur : faites-la glisser pour la déplacer, cliquez dessus pour la redimensionner.
settings-signature-picture-add = Ajouter une image…
# On the button while the chosen file is being prepared.
settings-signature-picture-adding = Ajout…
# The Open dialog's button.
settings-signature-picture-prompt = Choisir
# Why the file chosen could not be the picture.
settings-signature-picture-unreadable = Le fichier n’a pas pu être lu.
settings-signature-picture-too-large = Ce fichier dépasse 10 Mo. Choisissez-en un plus petit.
settings-signature-picture-not-picture = Nimbra ne peut pas utiliser ce fichier. Choisissez une image PNG, JPEG, GIF ou WebP.
settings-signature-picture-too-detailed = Cette image est trop détaillée pour une signature. Un logo plus simple convient mieux.
settings-signature-picture-not-saved = L’image n’a pas pu être enregistrée sur votre { -device }.

# The dialog before deleting a signature. { $name } is its name.
settings-signature-delete-title = Supprimer « { $name } » ?
settings-signature-delete-shared = Elle est partagée, donc tous les comptes la perdent. Les messages déjà envoyés et les brouillons la gardent telle quelle.
settings-signature-delete-detail = Les nouveaux messages ne peuvent plus l’utiliser. Les messages déjà envoyés et les brouillons la gardent telle quelle.
settings-signature-delete-confirm = Supprimer

# Settings › Shortcuts
# { $preset } is a set of keys to start from, named after an app: Nimbra, Gmail, Apple
# Mail or Outlook.

settings-shortcuts-keys-like = Reprendre les touches de
# Under "Keys like": how many shortcuts were changed from the preset's.
settings-shortcuts-changed-from =
    { $n ->
        [one] { $n } modifié par rapport à { $preset }
       *[other] { $n } modifiés par rapport à { $preset }
    }
# The dialog before putting every shortcut back.
settings-shortcuts-reset-title = Réinitialiser tous les raccourcis ?
settings-shortcuts-reset-confirm = Réinitialiser
settings-shortcuts-reset-own =
    { $n ->
        [one] Le raccourci que vous avez modifié reprend ses propres touches.
       *[other] Les { $n } raccourcis que vous avez modifiés reprennent leurs propres touches.
    }
settings-shortcuts-reset-to =
    { $n ->
        [one] Le raccourci que vous avez modifié reprend les touches de { $preset }.
       *[other] Les { $n } raccourcis que vous avez modifiés reprennent les touches de { $preset }.
    }
# The dialog before taking another preset's keys over keys changed by hand.
settings-shortcuts-preset-title = Utiliser les raccourcis de { $preset } ?
settings-shortcuts-preset-confirm = Utiliser { $preset }
settings-shortcuts-preset-detail =
    { $n ->
        [one] Le raccourci que vous avez modifié prend aussi les touches de { $preset }.
       *[other] Les { $n } raccourcis que vous avez modifiés prennent aussi les touches de { $preset }.
    }

# Settings › Notifications

settings-notify = M’avertir des nouveaux messages
settings-mute-new-mail = Désactiver les notifications de nouveaux messages
settings-mute-spaces = Espaces en sourdine
# Under a switch the system's settings keep from working.
settings-notifications-blocked = Désactivées pour Nimbra dans { -notification-settings }.
# Setup in the macOS Notifications pane. Allow Notifications is the system switch.
settings-notification-send-test = Envoyer un test
settings-notification-testing = En attente du système…
settings-notification-failed = Impossible d’envoyer une notification. Vérifiez vos réglages système.
settings-guide-ask = Autoriser les alertes de nouveaux messages
settings-guide-ask-detail = Votre { -device } va demander si Nimbra peut vous envoyer des notifications.
settings-guide-allow = Demander l’autorisation
settings-guide-prompt = En attente de l’autorisation
settings-guide-prompt-detail = Choisissez « Autoriser » dans la demande de { -os }.
settings-guide-checking = Vérification des réglages de notification…
settings-guide-bundle = Ouvrez Nimbra.app pour configurer les notifications.
settings-guide-unavailable = Impossible d’accéder aux réglages de notification
settings-guide-manual = Ouvrez Réglages Système › Notifications › Nimbra, puis revenez ici.
settings-guide-blocked = Les notifications sont désactivées pour Nimbra sur ce { -device }
settings-guide-still-blocked = Les notifications sont toujours désactivées dans Réglages Système
settings-guide-still-quiet = Les bannières sont toujours désactivées dans Réglages Système
settings-guide-allow-detail = Dans Réglages Système › Notifications › Nimbra, activez « Autoriser les notifications ». Revenez ici pour tester.
settings-guide-quiet = Les bannières sont désactivées
settings-guide-banner-detail = Dans Réglages Système › Notifications › Nimbra, choisissez « Bannières » ou « Alertes ». Revenez ici pour tester.
settings-guide-open = Ouvrir Réglages Système
settings-guide-check = Vérifier à nouveau
settings-guide-ready = Les notifications sont autorisées
settings-guide-sample = Ceci est une notification de test de Nimbra.
settings-guide-test-detail = Envoyez une bannière de test sans utiliser vos messages.
settings-guide-confirm = Avez-vous vu la bannière de test ?
settings-guide-seen = Oui, je l’ai vue
settings-guide-not-seen = Non
settings-guide-done = Les notifications fonctionnent
settings-guide-missing = Vérifiez Concentration et bannières
settings-guide-focus = Dans le centre de contrôle, vérifiez si un mode Concentration fait taire Nimbra. Dans Réglages Système › Notifications › Nimbra, choisissez « Bannières » ou « Alertes ». Puis réessayez.
settings-notify-about = M’avertir pour
settings-notify-inbox = Boîte de réception
settings-notify-all-folders = Tous les dossiers
settings-notify-all-folders-detail = Vos propres dossiers et libellés aussi. Jamais Spam, Corbeille ni Envoyés.
settings-notify-except = Sauf
settings-notify-except-detail = Les messages ici ne vous avertissent jamais.
settings-notify-except-detail-inbox = Les messages ici ne vous avertissent jamais, même dans votre boîte de réception.
settings-notify-except-add = Ajouter
settings-notify-unmute = Réactiver les notifications de { $name }
settings-notify-muted = En sourdine
settings-notify-except-idle = { $name } ne compte qu’avec Tous les dossiers : les messages classés ici n’avertissent pas de toute façon.
settings-sound = Émettre un son
settings-sound-hear = Écouter
settings-notification-pictures = Afficher la photo des expéditeurs
settings-notification-buttons = Boutons des notifications
settings-badge = Pastille sur l’icône
# macOS: the unread count beside Nimbra's icon in the menu bar, and why it is greyed out
# while that icon is off (Settings › General).
settings-menu-bar-count = Afficher les non lus dans la barre des menus
settings-menu-bar-count-off = Activez Afficher Nimbra dans la barre des menus, dans Général, pour l’utiliser.
settings-badge-counts = Nombre dans la pastille
settings-badge-spaces = Espaces dans la pastille

# Settings › Privacy & Security

settings-mail-here = Courrier sur votre { -device }
settings-keep-mail = Conserver le courrier sur votre { -device } pendant
settings-keep-mail-every = Pour tous les comptes. Un compte peut avoir son propre réglage sur sa page, dans Comptes.
# How far back mail is kept.
settings-keep-weeks =
    { $n ->
        [one] { $n } semaine
       *[other] { $n } semaines
    }
settings-keep-months =
    { $n ->
        [one] { $n } mois
       *[other] { $n } mois
    }
settings-keep-years =
    { $n ->
        [one] { $n } an
       *[other] { $n } ans
    }
settings-keep-everything = Tout
settings-clear = Effacer le courrier conservé sur votre { -device }
settings-clear-detail = Vos messages restent sur le serveur et sont téléchargés à nouveau au besoin.
settings-clear-detail-contacts = Vos messages restent sur le serveur et sont téléchargés à nouveau au besoin. Ce que Nimbra conserve de Contacts Apple est aussi supprimé, et Contacts Apple est désactivé.
settings-clear-button = Effacer
# Privacy's Clear: every account's mail.
settings-clear-all-button = Tout effacer
# The Clear button once clicked, asking for a second click.
settings-clear-armed = Cliquez à nouveau pour effacer
# Every account's mail on this device. { $size } is a size such as "4.8 GB".
settings-used = Utilisé sur votre { -device }
# { $messages } is settings-messages; { $accounts } is how many accounts.
settings-used-detail =
    { $accounts ->
        [one] { $messages } dans 1 compte
       *[other] { $messages } dans { $accounts } comptes
    }
# How many messages are kept. { $count } is the number, written for the language.
settings-messages =
    { $n ->
        [one] { $count } message
       *[other] { $count } messages
    }
# The storage bar's key. { $size }, { $free } and { $total } are sizes such as "4.8 GB".
settings-storage-nimbra = Nimbra · { $size }
settings-storage-this-account = Ce compte · { $size }
settings-storage-other-accounts = Autres comptes · { $size }
settings-storage-other-apps = Autres apps · { $size }
settings-storage-free = Libre · { $free } sur { $total }
settings-usage-counts = Comptage d’utilisation anonyme
settings-usage-counts-detail = Chaque lancement envoie un comptage avec les versions de l’app et de { -os } : aucun identifiant, aucune adresse, rien sur vos messages. Cela nous indique combien de personnes utilisent Nimbra.
# What Nimbra does to keep mail private, under the settings.
settings-fact-encrypted = Chiffré sur le disque
settings-fact-encrypted-detail =
    { $os ->
        [macos] Le courrier sur votre { -device } est verrouillé par une clé conservée uniquement dans votre trousseau.
        [windows] Le courrier sur votre { -device } est verrouillé par une clé conservée uniquement dans le Gestionnaire d’identification Windows.
       *[linux] Le courrier sur votre { -device } est verrouillé par une clé conservée uniquement dans votre trousseau de connexion.
    }
settings-fact-sign-ins =
    { $os ->
        [macos] Connexions dans le trousseau
        [windows] Connexions dans le Gestionnaire d’identification
       *[linux] Connexions dans le trousseau
    }
settings-fact-sign-ins-detail = Les mots de passe et connexions ne sont jamais écrits dans un fichier.
settings-fact-scopes = Uniquement le nécessaire
settings-fact-scopes-detail = Nimbra demande à lire, organiser et envoyer. La suppression définitive est demandée une fois.
settings-fact-safe = Courrier affiché en toute sécurité
settings-fact-safe-detail = Les scripts ne s’exécutent jamais et les liens s’ouvrent dans votre navigateur. Les images distantes, qui peuvent indiquer aux expéditeurs que vous avez ouvert leur message, sont à votre choix dans Réglages › Lecture.
settings-shortcuts-how = Cliquez sur un raccourci pour le modifier. Échap annule.
settings-shortcuts-search-clear = Effacer
settings-shortcuts-no-match = Aucun raccourci correspondant
# { $query } is what was typed in the search.
settings-shortcuts-no-match-detail = Rien ne s’appelle « { $query } ». Essayez un autre mot.
settings-shortcuts-reset-all = Réinitialiser tous les raccourcis
# In a shortcut's field while its new key is typed.
settings-shortcuts-type = Tapez un raccourci
settings-shortcuts-no-key = Aucune touche
# The tooltip of a shortcut's reset button (its own keys follow).
settings-shortcuts-reset-one = Réinitialiser
settings-shortcuts-replace = Remplacer
# The actions that have a key typed: { $one } and { $two } are their names.
settings-shortcuts-two = { $one } et { $two }
settings-shortcuts-more = { $one }, { $two } et { $n } autres
# { $key } is the keys, { $names } the actions that have them.
settings-shortcuts-take-back = Ses touches ({ $key }) sont maintenant utilisées par { $names }. Les reprendre ?
settings-shortcuts-replace-question = { $key } est utilisé par { $names }. Le remplacer ?
# A key typed for an action that needs a modifier.
settings-shortcuts-needs-chord =
    { $os ->
        [macos] Utilisez ici une touche avec ⌘ ou ⌃, pour qu’elle ne tape jamais dans votre message.
       *[other] Utilisez ici une touche avec Ctrl, pour qu’elle ne tape jamais dans votre message.
    }
# { $key } is the key typed, { $name } what it does already.
settings-shortcuts-fixed = { $key } correspond à { $name }, qui ne peut pas être modifié.

# Settings › About

# { $version } is Nimbra's version ("1.2.0").
settings-about-version = Version { $version }
# { $status } is what the last check for a new version found.
settings-about-version-status = Version { $version } · { $status }
settings-about-restart = Redémarrer pour mettre à jour
settings-about-update-now = Mettre à jour
settings-about-updating = Mise à jour…
settings-about-check = Rechercher des mises à jour
settings-about-checking = Vérification…
settings-about-website = Visiter le site web
# Opens the newsletter question again.
settings-about-news = Recevoir les actualités de Nimbra
settings-about-privacy = Confidentialité
settings-about-terms = Conditions

# Settings › Appearance › Profile Pictures: where sender pictures come from.
settings-source-apple-detail = La photo de la fiche d’une personne dans vos contacts. Lue sur votre { -device } et jamais envoyée ailleurs.
settings-source-business = Logos d’entreprise
settings-source-business-detail = Le logo d’une entreprise, uniquement sur les messages dont la provenance est prouvée.
settings-source-gravatar = Gravatar
settings-source-gravatar-detail = L’image que chacun définit sur Gravatar. Gravatar reçoit un hachage de leur adresse, qui peut y être associé, ainsi que votre adresse IP.
settings-source-website = Icônes de site web
settings-source-website-detail = L’icône du site web de l’entreprise de l’expéditeur. Ce site voit votre adresse IP.
settings-source-google = Icônes Google
settings-source-google-detail = La même icône, telle que Google la conserve, pour les sites qui refusent les apps. Google voit le domaine de l’expéditeur et votre adresse IP.
# A picture in a signature's preview not downloaded yet; { $alt } is its description.
settings-signature-image = Image
settings-signature-image-alt = Image : { $alt }

# Settings › Accounts › an account's page (its pencil button).
settings-account-edit = Modifier le compte
# What the user calls the account, shown in the sidebar instead of its address.
settings-account-nickname = Nom
settings-account-nickname-detail = Affiché dans la barre latérale à la place de l’adresse. Jamais envoyé.
settings-account-picture = Image
settings-account-site-icon = Utiliser l’icône du site
settings-account-site-icon-detail = Prend l’icône de { $site } comme image de ce compte. Le site voit votre adresse IP, jamais votre adresse e-mail.
settings-account-color = Couleur
settings-account-color-detail = Teinte la sélection dans la barre latérale quand ce compte est affiché. Marque aussi ses e-mails quand Couleurs des comptes est activé, dans Apparence.
settings-account-avatar-color = Couleur de l’avatar
settings-account-avatar-color-detail = Derrière vos initiales partout où il n’y a pas de photo, y compris sur vos e-mails.
settings-inbox-categories = Catégories de la boîte de réception
settings-inbox-categories-detail = Catégories (Personnes, Notifications, Newsletters) ou Important et Autres.
settings-gmail-sorting = Trier aussi dans Gmail
settings-gmail-sorting-detail = Déplace les e-mails automatiques hors de Principale dans Gmail même, et vous laisse choisir où vont les e-mails d’un expéditeur.
settings-important-only = Notifier seulement le courrier important
settings-important-only-categories = Seulement Personnes et Notifications.
settings-important-only-important = Seulement Important.
settings-mailbox-behaviors = Comportements des boîtes
settings-mailbox-behavior = Comportement de la boîte
settings-mailbox-archive = Archives
settings-mailbox-archive-detail = C’est là que vont les e-mails marqués comme terminés. Dans la barre latérale, ce dossier s’affiche sous Terminés, pas dans Dossiers.
settings-mailbox-trash = Corbeille
settings-mailbox-spam = Spam
settings-mailbox-sent = Envoyés
settings-mailbox-drafts = Brouillons
settings-mailbox-server = Par défaut du serveur
settings-mailbox-default = { $name } (par défaut)
settings-mailbox-all-mail = Tous les messages
settings-mailbox-gmail-detail = L’archivage peut aussi ajouter un libellé. Gmail garde ses propres Corbeille, Spam, Envoyés et Brouillons.
settings-mailbox-missing = Le dossier choisi n’est plus sur le serveur, celui par défaut est donc utilisé.
settings-mailbox-emptied = Le vider supprime définitivement tout ce qu’il contient.
settings-mailbox-trash-title = Utiliser « { $folder } » comme Corbeille ?
settings-mailbox-spam-title = Utiliser « { $folder } » comme Spam ?
settings-mailbox-use-trash = Utiliser comme Corbeille
settings-mailbox-use-spam = Utiliser comme Spam
# The group title above signing in again.
settings-account-sign-in = Connexion
settings-account-change-servers = Modifier les serveurs
# { $incoming } and { $outgoing } are the account's IMAP and SMTP server names.
settings-account-servers-detail = Entrant { $incoming }, sortant { $outgoing }. Modifiez-les ou le mot de passe : Nimbra les vérifie avant de les garder.
settings-account-token-detail = Se connecte avec un jeton d’API de Fastmail. Créez-en un nouveau si l’ancien ne fonctionne plus.
settings-account-password-detail = Se connecte avec son mot de passe ou une clé d’API.
settings-account-sign-in-microsoft = Se connecte avec Microsoft, dans votre navigateur.
settings-account-sign-in-google = Se connecte avec Google, dans votre navigateur.
# The group title above a Microsoft account's shared mailboxes: Microsoft 365 mailboxes
# its user has Full Access to (such as support@), shown under Shared in the sidebar.
settings-account-shared = Boîtes aux lettres partagées
settings-account-shared-detail = Les boîtes aux lettres auxquelles vous avez un accès total dans Microsoft 365, comme support@. Elles apparaissent sous Partagés dans la barre latérale.
settings-account-shared-add = Ajouter
# On the Add button while Nimbra checks with Microsoft that the mailbox can be opened.
settings-account-shared-checking = Vérification…
settings-account-shared-remove = Retirer la boîte aux lettres partagée
# The group title above the account's mail on this device.
settings-account-storage = Stockage
settings-account-storage-here = Sur votre { -device }
# { $messages } is settings-messages; { $date } a month and year, such as "January 2025".
settings-account-storage-detail = { $messages }, depuis { $date }
settings-account-storage-nothing = Rien de conservé pour l’instant
settings-account-clear = Effacer le courrier de ce compte
# { $size } is how much it frees, such as "1.2 GB".
settings-account-clear-detail = Libère environ { $size }. Son courrier reste sur le serveur et est téléchargé à nouveau au besoin. Le compte reste connecté.

## Assistants: apps like Claude or Cursor that use Nimbra through MCP.

settings-assistants-loading = Chargement…
settings-assistants-on = Laisser les assistants utiliser Nimbra
settings-assistants-on-detail = Claude, Cursor et les autres apps compatibles MCP peuvent accéder aux comptes que vous autorisez. Rien n’est partagé tant que vous n’avez pas choisi le niveau d’un compte.
settings-assistants-accounts = Comptes
settings-assistants-live = Utilisent Nimbra en ce moment
settings-assistants-off = Désactivé
settings-assistants-read = Lecture
settings-assistants-triage = Tri
settings-assistants-drafts = Brouillons
settings-assistants-send = Envoi
settings-assistants-off-detail = Les assistants ne voient pas ce compte.
settings-assistants-read-detail = Les assistants peuvent rechercher et lire son courrier et ses pièces jointes.
settings-assistants-triage-detail = Aussi archiver, mettre à la corbeille, suivre, appliquer des libellés et marquer le courrier comme lu ou non lu.
settings-assistants-drafts-detail = Aussi rédiger des brouillons. Ils sont seulement enregistrés dans Brouillons.
settings-assistants-send-detail = Aussi demander l’envoi d’un brouillon. Nimbra vous montre chaque message, et seul votre oui l’envoie.
# Settings › Assistants MCP: which files on this computer assistants may attach to their drafts.
settings-assistants-files = Fichiers sur votre { -device }
settings-assistants-files-label = Joindre aux brouillons
settings-assistants-files-none = Rien
# The option that opens the folder picker; once a folder is chosen, the folder's name shows instead.
settings-assistants-files-folder = Choisir un dossier…
settings-assistants-files-any = Tout fichier
settings-assistants-files-none-detail = Les assistants ne peuvent joindre que des fichiers de votre courrier et des fichiers texte qu’ils écrivent.
# { $folder } is the chosen folder's whole path.
settings-assistants-files-folder-detail = Les fichiers de { $folder } et des dossiers qu’il contient.
settings-assistants-files-any-detail = Tout fichier que vous pouvez ouvrir, sauf les fichiers masqués et ce que le système et les apps gardent pour eux.
settings-assistants-files-any-warning = Un assistant peut joindre n’importe lequel de vos fichiers à un brouillon, même quand un e-mail le lui demande. Vérifiez chaque fichier avant d’envoyer.
# The button of the system's folder picker.
settings-assistants-files-choose = Autoriser
settings-assistants-connect-title = Connecter un assistant
settings-assistants-claude-code = Exécutez ceci une fois dans un terminal pour ajouter Nimbra à Claude Code.
settings-assistants-copy = Copier
settings-assistants-copied = Copié. Collez-le là où l’assistant le demande.
settings-assistants-connect = Connecter
settings-assistants-disconnect = Déconnecter
settings-assistants-connected = { $name } est connecté à Nimbra.
settings-assistants-not-connected = Ajoute Nimbra aux réglages de { $name }.
settings-assistants-not-installed = { $name } n’est pas encore configuré sur cet ordinateur.
settings-assistants-restart-app = Connecté. Redémarrez l’app pour y voir Nimbra.
settings-assistants-removed = Déconnecté.
settings-assistants-status-connected = Connecté
settings-assistants-status-ready = Non connecté
settings-assistants-status-missing = Non installé
settings-assistants-other = Une autre app
settings-assistants-other-detail = Pour toute app qui exécute un serveur MCP local, donnez-lui cette commande.
settings-assistants-clients = Assistants auxquels vous avez répondu
settings-assistants-allowed = Autorisé
settings-assistants-refused = Non autorisé
settings-assistants-forget = Oublier
settings-assistants-activity = Activité récente
settings-assistants-activity-all = Toute l’activité
settings-assistants-clear = Effacer l’activité
settings-assistants-clear-detail = Supprime l’historique de ce qu’ont fait les assistants. Cela n’annule rien de ce qu’ils ont fait.
settings-assistants-clear-button = Effacer
settings-assistants-clear-armed = Cliquez à nouveau pour effacer
# { $name } is the assistant, such as "Claude".
settings-assistants-did-accounts = { $name } a consulté vos comptes
settings-assistants-did-mailboxes = { $name } a listé les boîtes aux lettres
settings-assistants-did-list = { $name } a listé des conversations
settings-assistants-did-search = { $name } a cherché dans votre courrier
settings-assistants-did-read = { $name } a lu une conversation
settings-assistants-did-open = { $name } a regardé ce que vous avez ouvert
settings-assistants-did-attachments = { $name } a consulté des pièces jointes
settings-assistants-did-change = { $name } a organisé des conversations
settings-assistants-did-draft = { $name } a rédigé un brouillon
settings-assistants-did-edit-draft = { $name } a modifié un brouillon
settings-assistants-did-delete-draft = { $name } a supprimé un brouillon
settings-assistants-did-send = { $name } a demandé l’envoi d’un brouillon
settings-assistants-did-filters = { $name } a listé les filtres
settings-assistants-did-add-filter = { $name } a demandé l’ajout d’un filtre
settings-assistants-did-delete-filter = { $name } a demandé la suppression d’un filtre
settings-assistants-did-smart = { $name } a listé les boîtes aux lettres intelligentes
settings-assistants-did-add-smart = { $name } a demandé l’ajout d’une boîte aux lettres intelligente
settings-assistants-did-change-smart = { $name } a demandé la modification d’une boîte aux lettres intelligente
settings-assistants-did-delete-smart = { $name } a demandé la suppression d’une boîte aux lettres intelligente
settings-assistants-did-settings = { $name } a consulté vos réglages
settings-assistants-did-change-setting = { $name } a demandé la modification d’un réglage
settings-assistants-did-change-settings = { $name } a demandé la modification de vos réglages
settings-assistants-no-activity = Rien pour l’instant.
settings-assistants-was-refused = Refusé
settings-assistants-failed = Échec
settings-assistants-facts = Confidentialité et sécurité
settings-assistants-fact-provider-title = Votre courrier va au fournisseur de l’assistant
settings-assistants-fact-provider = Le courrier lu par un assistant est traité selon les conditions de ce fournisseur. Nimbra n’entraîne jamais de modèle sur votre courrier.
settings-assistants-fact-send-title = Vous approuvez chaque message
settings-assistants-fact-send = Rien n’est envoyé sans votre oui dans Nimbra, et vous pouvez encore annuler pendant quelques secondes après.
settings-assistants-fact-never-title = Certaines choses restent interdites
settings-assistants-fact-asks = Les assistants ne peuvent jamais supprimer définitivement du courrier, voir vos identifiants, ni modifier ce qu’ils ont le droit de faire. Les filtres, les boîtes aux lettres intelligentes et quelques réglages ne changent qu’avec votre oui.
settings-assistants-fact-injection-title = Un message peut contenir des instructions
settings-assistants-fact-injection = Un e-mail peut tenter de donner des instructions à un assistant. N’accordez à chaque compte que le niveau dont il a besoin.
settings-sidebar = Barre latérale
settings-sidebar-inbox-stays = Avec un seul compte, c’est le chemin vers votre boîte de réception : elle reste.
settings-sidebar-titles = Garder les titres des sections visibles
settings-sidebar-titles-detail = Ceux qui sortent de la vue au défilement attendent en haut ou en bas de la barre latérale. Cliquez sur l’un d’eux pour aller à sa section.
settings-sidebar-hidden-row = Afficher une ligne pour les boîtes masquées
settings-sidebar-hidden-row-detail = Termine une section par « 4 masquées », pour les afficher un moment. Désactivé, réactivez-les ici.
settings-smime = S/MIME
settings-smime-certificate = Certificat
settings-smime-certificate-detail = Signez vos messages et lisez ceux qui sont chiffrés pour vous. Importez votre certificat sous forme de fichier .p12 ou .pfx.
settings-smime-import = Importer…
settings-smime-import-prompt = Importer
settings-smime-import-button = Importer
settings-smime-cancel = Annuler
settings-smime-password = Mot de passe de { $file }
settings-smime-password-detail = Le mot de passe utilisé pour exporter le fichier. Nimbra conserve le certificat dans { -secrets }, jamais le fichier ni son mot de passe.
settings-smime-password-placeholder = Mot de passe
settings-smime-issued = Émis par { $issuer }, valide jusqu’au { $date }
settings-smime-remove = Retirer
settings-smime-remove-ask = Retirer le certificat de { $address } ?
settings-smime-remove-detail = Les messages chiffrés pour ce certificat ne s’ouvriront plus sur votre { -device } tant que vous ne l’aurez pas importé à nouveau.
settings-smime-sign = Signer les nouveaux messages
settings-smime-sign-detail = Les destinataires voient que le message vient de vous et n’a pas été modifié.
settings-smime-encrypt = Chiffrer les nouveaux messages
settings-smime-encrypt-detail = Seuls les destinataires ayant un certificat peuvent les lire. Nimbra obtient le certificat d’un destinataire dès qu’il vous envoie un message signé.
settings-smime-unreadable = Ce fichier n’a pas pu être lu.
settings-smime-wrong-password = Ce mot de passe n’ouvre pas le fichier.
settings-smime-no-key = Le fichier contient un certificat mais pas de clé privée. Exportez-le à nouveau avec sa clé.
settings-smime-not-for-mail = Ce certificat ne sert pas à signer ni à chiffrer des messages.
settings-smime-not-for-address = Ce certificat concerne une autre adresse que celle de ce compte.
settings-smime-expired = Ce certificat a expiré.
settings-smime-keychain = Le certificat n’a pas pu être enregistré dans { -secrets }.
settings-openpgp = OpenPGP
settings-openpgp-key = Clé
settings-openpgp-key-detail = Signez vos messages et lisez ceux qui sont chiffrés pour vous. Créez une clé, ou importez la vôtre sous forme de fichier .asc, .gpg ou .key.
settings-openpgp-create = Créer une clé
settings-openpgp-creating = Création…
settings-openpgp-import = Importer…
settings-openpgp-import-prompt = Importer
settings-openpgp-import-button = Importer
settings-openpgp-cancel = Annuler
settings-openpgp-passphrase = Phrase secrète de { $file }
settings-openpgp-passphrase-detail = Cette clé est protégée par une phrase secrète. Nimbra la demande une seule fois et conserve la clé dans { -secrets }, jamais le fichier ni sa phrase secrète.
settings-openpgp-passphrase-placeholder = Phrase secrète
settings-openpgp-fingerprint = Empreinte { $fingerprint }
settings-openpgp-details = { $algorithm }, créée le { $created }
settings-openpgp-details-expires = { $algorithm }, créée le { $created }, expire le { $expires }
settings-openpgp-public = Clé publique
settings-openpgp-public-detail = Partagez-la pour que l’on puisse vous envoyer des messages chiffrés et vérifier votre signature.
settings-openpgp-export = Exporter…
settings-openpgp-backup = Sauvegarder la clé secrète
settings-openpgp-backup-detail = Toute personne qui a ce fichier peut lire les messages chiffrés pour vous et signer en votre nom. Conservez-le en lieu sûr.
settings-openpgp-backup-button = Sauvegarder…
settings-openpgp-backup-passphrase = Phrase secrète de la sauvegarde
settings-openpgp-backup-passphrase-detail = Protège le fichier. Vous en aurez besoin pour importer la clé à nouveau. Laissez-la vide pour enregistrer la clé sans phrase secrète.
settings-openpgp-backup-file = secret
settings-openpgp-save = Enregistrer…
settings-openpgp-saved = { $name } enregistré.
settings-openpgp-not-saved = Le fichier n’a pas pu être enregistré : { $error }
settings-openpgp-remove = Retirer
settings-openpgp-remove-ask = Retirer la clé OpenPGP de { $address } ?
settings-openpgp-remove-detail = Les messages chiffrés pour cette clé ne s’ouvriront plus sur votre { -device } tant que vous ne l’aurez pas importée à nouveau. Sauvegardez-la d’abord si c’est sa seule copie.
settings-openpgp-scheme = Les nouveaux messages utilisent
settings-openpgp-scheme-detail = Ce compte a un certificat S/MIME et une clé OpenPGP. Choisissez celui qui signe et chiffre les nouveaux messages.
settings-openpgp-sign = Signer les nouveaux messages avec OpenPGP
settings-openpgp-sign-detail = Les destinataires voient que le message vient de vous et n’a pas été modifié.
settings-openpgp-encrypt = Chiffrer les nouveaux messages avec OpenPGP
settings-openpgp-encrypt-detail = Seuls les destinataires dont Nimbra a la clé OpenPGP peuvent les lire.
settings-openpgp-unreadable = Ce fichier n’est pas une clé OpenPGP.
settings-openpgp-wrong-passphrase = Cette phrase secrète ne déverrouille pas la clé.
settings-openpgp-no-secret = C’est une clé publique. Importez la clé secrète pour signer et lire les messages chiffrés.
settings-openpgp-not-for-address = Cette clé concerne une autre adresse que celle de ce compte.
settings-openpgp-unusable = Cette clé a expiré, a été révoquée ou ne peut pas être utilisée.
settings-openpgp-keychain = La clé n’a pas pu être enregistrée dans { -secrets }.
settings-openpgp-not-created = La clé n’a pas pu être créée : { $error }
settings-openpgp-people = Clés OpenPGP de vos contacts
settings-openpgp-people-detail = Les clés avec lesquelles Nimbra chiffre les messages pour vos contacts et vérifie leurs signatures.
settings-openpgp-people-import-title = Importer une clé publique
settings-openpgp-people-empty = Aucune clé pour l’instant
settings-openpgp-people-empty-detail = Nimbra en ajoute une quand vous l’importez, la trouvez en écrivant, ou l’ajoutez depuis un message.
settings-openpgp-people-added =
    { $count ->
        [one] { $count } clé ajoutée.
       *[other] { $count } clés ajoutées.
    }
settings-openpgp-origin-imported = Importée
settings-openpgp-origin-autocrypt = Depuis ses messages
settings-openpgp-origin-wkd = Depuis son domaine
settings-openpgp-origin-keyserver = Depuis keys.openpgp.org
settings-openpgp-origin-attached = Jointe à un message
settings-openpgp-origin-manual = Ajoutée par vous
settings-openpgp-trust-unverified = Non vérifiée
settings-openpgp-trust-verified = Vérifiée
settings-openpgp-trust-changed = Modifiée
settings-openpgp-verify = Vérifier…
settings-openpgp-verify-ask = Comparez cette empreinte avec { $address }
settings-openpgp-verify-detail = Demandez-lui de vous lire la sienne, en personne ou lors d’un appel. Marquez-la comme vérifiée seulement si chaque groupe correspond.
settings-openpgp-mark-verified = Marquer comme vérifiée
settings-openpgp-remove-key-ask = Retirer la clé de { $address } ?
settings-openpgp-remove-key-detail = Les messages pour { $address } ne pourront pas être chiffrés tant que Nimbra n’aura pas de nouveau une clé pour cette adresse.
settings-notes = Notes
settings-row-notes = Afficher les notes dans la liste
settings-row-notes-detail = Affiche chaque note sous son e-mail dans la liste.
settings-note-color = Couleur des notes
settings-note-color-detail = Pour les notes de la liste et des e-mails ouverts.

## Settings › Filters
settings-filters-what = Trier les nouveaux e-mails à leur arrivée.
settings-filters-none = Aucun filtre
settings-filters-how = Pour en créer un, choisissez Filtrer les messages similaires dans le menu ⋯ d’un message, ou Nouveau filtre.
settings-filters-when = Les filtres trient les nouveaux e-mails automatiquement. Les e-mails reçus pendant que Nimbra est fermé sont triés au prochain lancement de Nimbra. Les filtres sont conservés sur cet ordinateur.
settings-filter-new = Nouveau filtre
settings-filter-edit = Modifier le filtre
settings-filter-edit-button = Modifier
settings-filter-delete = Supprimer
settings-filter-matches = Quand un nouvel e-mail correspond à
settings-filter-do = Faire ceci
settings-filter-from = De
settings-filter-to = À
settings-filter-subject = Objet
settings-filter-words = Contient les mots
settings-filter-without = Ne contient pas
settings-filter-attachment = Contient une pièce jointe
settings-filter-from-placeholder = Nom, adresse ou domaine
settings-filter-any = Indifférent
settings-filter-words-placeholder = Mots ou termes de recherche, comme livraison OR expédié
settings-filter-none = Aucun
settings-filter-count =
    { $count ->
        [0] Aucune conversation existante ne correspond
        [one] { $count } conversation existante correspond
       *[other] { $count } conversations existantes correspondent
    }
settings-filter-count-many = Plus de { $count } conversations existantes correspondent
settings-filter-archive = Ignorer la boîte de réception
settings-filter-read = Marquer comme lu
settings-filter-star = Suivre
settings-filter-label = Appliquer des libellés
settings-filter-move = Déplacer vers le dossier
settings-filter-place-none = Aucun
settings-filter-place-more = Libellé supplémentaire
settings-filter-trash = Placer dans la corbeille
settings-filter-also = Appliquer aux messages existants
settings-filter-also-count =
    { $count ->
        [one] Appliquer à { $count } conversation existante
       *[other] Appliquer à { $count } conversations existantes
    }
settings-filter-create = Créer le filtre
settings-filter-save = Enregistrer
settings-filter-gone = Ce libellé ou dossier n’existe plus. Modifiez le filtre pour en choisir un autre.
settings-filter-needs-match = Ajoutez ce que les e-mails doivent contenir pour correspondre.
settings-filter-needs-action = Choisissez ce que le filtre doit faire.
settings-filter-too-many = Un compte peut avoir 200 filtres au maximum.
settings-filter-cannot-use = Un filtre ne peut pas utiliser cette recherche. Retirez ce que seule la recherche de Gmail connaît ou raccourcissez-la.
settings-filter-not-saved = Le filtre n’a pas pu être enregistré. Réessayez.
settings-filter-applied =
    { $count ->
        [one] Appliqué à { $count } conversation.
       *[other] Appliqué à { $count } conversations.
    }
settings-filter-not-applied = Il n’a pas pu être appliqué aux messages existants. Vérifiez votre connexion, puis modifiez le filtre pour réessayer.
settings-filter-does-archive = ignorer la boîte de réception
settings-filter-does-read = marquer comme lu
settings-filter-does-star = suivre
settings-filter-does-label = libellé { $name }
settings-filter-does-move = déplacer vers { $name }
settings-filter-does-trash = placer dans la corbeille
settings-attachment-reminder = Rappel de pièce jointe
settings-attachment-reminder-detail = Avant l’envoi, demande confirmation si le message mentionne une pièce jointe sans en avoir.
settings-compose-in-window = Ouvrir les nouveaux messages et les réponses dans une nouvelle fenêtre

# Settings › Shortcuts: the list of quick actions, and what they are.
settings-quick-actions = Actions rapides
settings-quick-actions-detail = Plusieurs étapes avec une seule touche, comme marquer comme lu, ajouter un libellé et déplacer.
# Settings › Shortcuts: the mailboxes, labels and the like given a key in the command palette.
settings-palette-keys = Depuis la palette de commandes
settings-palette-keys-detail =
    { $os ->
        [macos] Les boîtes aux lettres, les libellés, les comptes et les espaces peuvent aussi avoir un raccourci. Choisissez-en un dans la palette et appuyez sur ⌘↵.
       *[other] Les boîtes aux lettres, les libellés, les comptes et les espaces peuvent aussi avoir un raccourci. Choisissez-en un dans la palette et appuyez sur Ctrl+↵.
    }
settings-palette-keys-open = Ouvrir la palette

## Composing › Templates (the composer's saved messages)

settings-templates-new = Nouveau modèle
settings-templates-edit = Modifier le modèle
settings-templates-delete = Supprimer le modèle
settings-templates-deleted = « { $name } » supprimé
settings-templates-undo = Annuler
