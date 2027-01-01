# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Afficher ou masquer la barre latérale
sidebar-back = Précédent
sidebar-forward = Suivant
sidebar-check-mail = Relever le courrier

## Offline

sidebar-offline = Hors ligne
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting =
    { $n ->
        [one] Hors ligne · { $n } action en attente
       *[other] Hors ligne · { $n } actions en attente
    }
sidebar-offline-detail = Les modifications sont conservées et envoyées au retour de la connexion
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } met du temps à répondre
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting =
    { $n ->
        [one] { $n } action en attente
       *[other] { $n } actions en attente
    }
sidebar-waiting-detail = Les modifications sont conservées et envoyées dès que le serveur répond

## Search field

sidebar-search = Rechercher
sidebar-clear-search = Effacer la recherche
sidebar-tree-a11y = Boîtes aux lettres

## Section titles, drawn in capitals

sidebar-section-split = CATÉGORIES DE LA BOÎTE DE RÉCEPTION
sidebar-section-accounts = COMPTES
sidebar-section-mailbox = BOÎTE AUX LETTRES
sidebar-section-labels = LIBELLÉS
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = DOSSIERS
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = ÉTIQUETTES
sidebar-section-shared = PARTAGÉS

## Rows

sidebar-all-inboxes = Toutes les boîtes
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden =
    { $n ->
        [one] { $n } masquée
       *[other] { $n } masquées
    }
sidebar-hide-again = Les masquer à nouveau
sidebar-new-label = Nouveau libellé
sidebar-new-folder = Nouveau dossier
sidebar-new-tag = Nouvelle étiquette
sidebar-account-folders-a11y = { $account }, dossiers
sidebar-account-labels-a11y = { $account }, libellés
sidebar-new-folder-in = Nouveau dossier dans { $account }
sidebar-new-label-in = Nouveau libellé dans { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Afficher les libellés imbriqués
sidebar-show-folders-inside = Afficher les sous-dossiers
sidebar-hide-labels-inside = Masquer les libellés imbriqués
sidebar-hide-folders-inside = Masquer les sous-dossiers

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Équipe
sidebar-demo-calendar = Calendrier
sidebar-demo-newsletters = Newsletters
sidebar-demo-other = Autres
sidebar-demo-product = Produit
sidebar-demo-design = Design
sidebar-demo-finance = Finances
sidebar-demo-travel = Voyages
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Travail · 3 comptes

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Redémarrer
sidebar-update-install = Mettre à jour
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } est prêt
sidebar-update-available = Nimbra { $version } est disponible
sidebar-update-restart-detail = Redémarrez Nimbra pour le mettre à jour
sidebar-update-install-detail = Installer la mise à jour
# $version is the version just installed.
sidebar-just-updated = Nimbra { $version } vient d’être installé
sidebar-read-changelog = Lire les nouveautés
sidebar-open-release-notes = Ouvrir les notes de version
sidebar-dismiss = Fermer

## The Settings row at the bottom

sidebar-settings = Réglages
sidebar-add-account = Ajouter un compte
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } compte
       *[other] { $n } comptes
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Téléchargement du courrier
sidebar-counting = Décompte du courrier
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent } %
sidebar-downloading-tip = Votre courrier est enregistré sur cet ordinateur pour s’ouvrir et se rechercher sans le serveur
sidebar-downloaded = Courrier téléchargé
