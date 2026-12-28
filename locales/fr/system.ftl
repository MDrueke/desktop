# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Cette version ne se met pas à jour elle-même.
system-update-not-here-notice = Cette version ne se met pas à jour elle-même. Téléchargez Nimbra sur nimbra.me pour recevoir les mises à jour.
system-update-checking = Recherche de mises à jour…
# Linux: while the system installs the newer version.
system-update-installing = Mise à jour…
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version } est prêt.
system-update-available = Nimbra { $version } est disponible.
system-update-current = Nimbra est à jour.
system-update-check-failed = Impossible de rechercher les mises à jour.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Impossible de rechercher les mises à jour : { $error }.
system-update-install-failed = Impossible de mettre à jour.
system-update-install-failed-notice = Impossible de mettre à jour Nimbra : { $error }.
# The update's card.
system-update-card-checking = Recherche de mises à jour…
system-update-card-current = Déjà à jour
system-update-card-ready = Nimbra { $version } est prêt. Redémarrez pour mettre à jour.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = la version de la mise à jour n’est pas valide
system-update-error-not-ours = la mise à jour ne provient pas des versions de Nimbra
system-update-error-no-checksum = la mise à jour n’a pas de somme de contrôle valide
system-update-error-not-here = cette version ne se met pas à jour elle-même
system-update-error-not-bundle = Nimbra ne s’exécute pas depuis Nimbra.app
system-update-error-asking = demande de la dernière version
system-update-error-reading = lecture de la dernière version
system-update-error-no-folder = aucun dossier
system-update-error-folder = Nimbra ne peut pas se mettre à jour dans { $folder }
system-update-error-no-home = aucun dossier personnel
system-update-error-making-folder = création du dossier de mise à jour
system-update-error-too-large = la mise à jour est trop volumineuse
system-update-error-damaged = la mise à jour est endommagée (somme de contrôle différente)
system-update-error-not-signed = la mise à jour n’est pas signée par Nimbra
system-update-error-not-notarized = la mise à jour n’est pas notariée
system-update-error-wrong-version = la mise à jour n’est pas la version { $version }
system-update-error-quarantine = levée de la quarantaine de la mise à jour
system-update-error-system-installs = ce système installe lui-même les mises à jour
system-update-error-downloading = téléchargement de la mise à jour
system-update-error-saving = enregistrement de la mise à jour
system-update-error-not-deb = seul le Nimbra du paquet .deb peut installer les mises à jour
system-update-error-reaching-system = contact avec le système
system-update-error-not-in-source = Nimbra { $version } n’est pas encore dans la source de paquets. Réessayez dans quelques minutes
system-update-error-not-installed = le système n’a pas installé Nimbra { $version }
system-update-error-no-packagekit = PackageKit n’est pas disponible ({ $error }). Mettez Nimbra à jour depuis le Gestionnaire de mises à jour
system-update-error-asking-packagekit = requête à PackageKit
system-update-error-listening-packagekit = écoute de PackageKit
system-update-error-asking-packagekit-to = requête à PackageKit ({ $method })
system-update-error-reading-packagekit = lecture de PackageKit
system-update-error-unfinished = le système n’a pas terminé la mise à jour
system-update-error-packagekit-stopped = PackageKit s’est arrêté avant la fin de la mise à jour
system-update-error-reaching-packagekit = contact avec PackageKit

# A mailto: link opened from another app.
system-mailto-invalid = Ce lien e-mail n’est pas valide.
system-mailto-busy = Terminez ou fermez le message en cours de rédaction, puis rouvrez le lien.
system-link-not-found = Nimbra n’a pas trouvé cet e-mail dans vos comptes.
system-link-not-understood = Nimbra ne peut pas ouvrir ce lien.
system-eml-unreadable = Nimbra ne peut pas ouvrir { $name } : ce n’est pas un e-mail que Nimbra sait lire.
system-eml-too-big = { $name } est trop volumineux pour être ouvert comme e-mail.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Ouvrir
system-notification-archive = Archiver
system-notification-mark-read = Marquer comme lu
system-notification-trash = Supprimer
system-notification-mark-read-failed = Impossible de marquer le message comme lu.
system-notification-archive-failed = Impossible d’archiver le message.
system-notification-trash-failed = Impossible de supprimer le message.
system-notification-code-copied = Code de vérification copié
system-notification-code-failed = Impossible de copier le code.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Nimbra ne peut pas conserver vos messages non envoyés : impossible de lire sa clé dans le trousseau. Quittez à nouveau pour quitter et les perdre.
        [windows] Nimbra ne peut pas conserver vos messages non envoyés : impossible de lire sa clé dans le Gestionnaire d’identification. Quittez à nouveau pour quitter et les perdre.
       *[linux] Nimbra ne peut pas conserver vos messages non envoyés : impossible de lire sa clé dans le trousseau. Quittez à nouveau pour quitter et les perdre.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = L’ouverture à la connexion fonctionne depuis Nimbra.app.
system-login-item-needs-macos-13 = L’ouverture à la connexion nécessite macOS 13 ou ultérieur.
system-login-item-unavailable = L’ouverture à la connexion n’est pas disponible.
system-login-item-refused-macos = macOS n’a pas autorisé Nimbra à s’ouvrir à la connexion. Vérifiez Réglages Système › Général › Ouverture.
system-login-item-off-failed = Impossible de désactiver l’ouverture à la connexion.
system-login-item-macos-only = L’ouverture à la connexion n’est disponible que sur macOS pour l’instant.
# Linux.
system-login-item-no-settings-folder = Impossible de trouver votre dossier de réglages.
system-login-item-no-program = Impossible de trouver le fichier programme de Nimbra.
system-login-item-save-failed = Impossible d’enregistrer l’élément d’ouverture.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Nimbra n’est pas installé pour ce bureau.
system-mail-app-failed = Impossible de définir Nimbra comme app de messagerie par défaut.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = { $n ->
        [one] { $n } non lu
       *[other] { $n } non lus
    }

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Nimbra est un logiciel libre sous licence GNU General Public License v3.0 ou ultérieure, fourni ABSOLUMENT SANS GARANTIE. Son code source se trouve au lien ci-dessous. Il repose sur GPUI et d’autres bibliothèques open source, chacune sous sa propre licence.
system-about-source-code = Code source
system-about-license = Licence
system-about-changelog = Notes de version

# A mailbox that took more than a minute to load.
system-checking-too-slow = Le serveur de messagerie a mis trop de temps à répondre. Rechargez pour réessayer.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Ouvrir Nimbra
tray-check = Relever le courrier
tray-quit = Quitter Nimbra
tray-still-running = Nimbra est toujours ouvert
tray-still-running-detail = Il relève le courrier et vous prévient. Ouvrez à nouveau Nimbra pour retrouver la fenêtre, ou appuyez sur { -mod }Q dans celle-ci pour quitter.
