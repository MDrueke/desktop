# A row's right-click menu in the message list.

actions-menu-mark-read = Marquer comme lu
actions-menu-mark-unread = Marquer comme non lu
actions-menu-star = Suivre
actions-menu-unstar = Ne plus suivre
actions-menu-mark-done = Marquer comme terminé
actions-menu-move-to-inbox = Déplacer vers la boîte de réception
actions-menu-move-to-trash = Placer dans la corbeille
actions-menu-delete-forever = Supprimer définitivement
actions-menu-report-spam = Signaler comme spam
actions-menu-open-in-gmail = Ouvrir dans Gmail
actions-menu-find-from = E-mails de { $address }
actions-menu-find-with = Tous les e-mails avec { $address }
actions-menu-find-subject = E-mails avec cet objet

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Premier chargement de { $service }…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Premier chargement de vos e-mails…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } conversation
       *[other] { $n } conversations
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Redémarrer
actions-menu-update = Mettre à jour
actions-menu-updating = Mise à jour vers Nimbra { $version }…
actions-menu-checking = Vérification de Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Ignorer
actions-notice-in-palette-a11y = { $action } est aussi dans la palette de commandes, { $key }.
actions-menu-undo = Annuler
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Envoyé

# The composer's From menu.
actions-menu-edit-addresses = Modifier les adresses…

# The label picker.
actions-menu-search = Rechercher
actions-menu-no-matches = Aucun résultat
actions-menu-labels-need-account = Les libellés nécessitent un compte connecté.
actions-menu-one-account = Choisissez des conversations d’un seul compte.
actions-menu-no-labels = Vous n’avez encore aucun libellé.
actions-menu-no-tags = Vous n’avez encore aucune étiquette.
actions-menu-create-new = Créer…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Boîte de réception
actions-menu-spam = Spam
actions-menu-nowhere = Aucun endroit où déplacer ceci pour l’instant.

actions-menu-copy = Copier
actions-menu-open-link = Ouvrir le lien
actions-menu-copy-link = Copier le lien
actions-menu-save-image = Enregistrer l’image sous…
actions-menu-copy-image = Copier l’image
actions-menu-open-image = Ouvrir l’image
actions-menu-copy-nimbra-link = Copier le lien Nimbra
actions-link-copied = Lien copié
actions-address-copied = Adresse copiée

# The composer's signature menu.
actions-menu-no-signature = Aucune signature
actions-menu-edit-signatures = Modifier les signatures…
actions-menu-reset-signature = Rétablir la signature enregistrée
# A signature saved without a name.
actions-menu-untitled-signature = Sans titre

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Modifier…
actions-menu-new-folder-inside = Nouveau dossier à l’intérieur…
actions-menu-delete-folder = Supprimer le dossier…
actions-menu-new-label-inside = Nouveau libellé à l’intérieur…
actions-menu-delete-label = Supprimer le libellé…
actions-menu-delete-tag = Supprimer l’étiquette…
actions-menu-move-up = Monter
actions-menu-move-down = Descendre
actions-menu-mute-notifications = Désactiver les notifications
actions-menu-unmute-notifications = Réactiver les notifications

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Afficher dans la barre latérale
actions-menu-show-mailbox = Afficher { $name }
actions-menu-show-all-hidden = Tout afficher
actions-menu-sidebar-settings = Réglages de la barre latérale…
actions-menu-hide-from-sidebar = Masquer de la barre latérale
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Rétablir l’ordre des catégories de la boîte de réception
        [labels] Rétablir l’ordre des libellés
        [folders] Rétablir l’ordre des dossiers
       *[other] Rétablir l’ordre des boîtes
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Vider le spam…
       *[trash] Vider la corbeille…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Mode lecture
actions-menu-original = Vue originale
actions-menu-forward-attachment = Transférer en pièce jointe
actions-menu-print-conversation = Imprimer la conversation
actions-menu-print = Imprimer
actions-menu-save-all-attachments = Enregistrer toutes les pièces jointes
actions-menu-avatar-color = Couleur de l’avatar
actions-menu-always-show-in = Toujours afficher dans…
actions-menu-category-automatic = Automatique
actions-menu-category-put = { $name } s’affichera toujours dans { $category }
actions-menu-category-put-automatic = { $name } est de nouveau trié automatiquement
actions-menu-filter-like-this = Filtrer les messages similaires
actions-menu-block-name = Bloquer { $name }
actions-menu-unblock-name = Débloquer { $name }
actions-menu-delete-message = Supprimer ce message
actions-menu-restore-message = Restaurer ce message
actions-menu-mark-unread-from-here = Marquer comme non lu à partir d’ici
actions-menu-translate = Traduire
actions-menu-remind-if-no-reply = Me rappeler sans réponse

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = { $name } : vidage en cours…
actions-empty-already = { $name } était déjà vide.
actions-emptied =
    { $n ->
        [one] { $name } : { $n } message supprimé définitivement.
       *[other] { $name } : { $n } messages supprimés définitivement.
    }
# Shown with the error that stopped it.
actions-empty-failed = { $name } : échec du vidage
# { $email } is another account's address.
actions-empty-other-account = Pour vider { $name } dans { $email }, ouvrez ce compte et faites-le une première fois depuis celui-ci.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Spam
actions-bin-trash = Corbeille

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] { $n } conversation supprimée définitivement.
       *[other] { $n } conversations supprimées définitivement.
    }
# { $email } is another account's address.
actions-delete-other-account = Pour supprimer définitivement dans { $email }, ouvrez ce compte et faites-le une première fois depuis celui-ci.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = { $n } supprimés
actions-removed-many-trash = { $n } placés dans la corbeille
actions-removed-many-inbox = { $n } déplacés vers la boîte de réception
actions-removed-many-spam = { $n } signalés comme spam
actions-removed-many-restored = { $n } restaurés
actions-removed-many-done = { $n } marqués comme terminés

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Brouillon supprimé
actions-removed-trash = Placé dans la corbeille
actions-removed-inbox = Déplacé vers la boîte de réception
actions-removed-spam = Signalé comme spam
actions-removed-restored = Restauré
actions-removed-done = Marqué comme terminé

# The times offered when snoozing.
actions-snooze-later-today = Plus tard aujourd’hui
actions-snooze-in-three-hours = Dans trois heures
actions-snooze-tomorrow-morning = Demain matin
actions-snooze-this-weekend = Ce week-end
actions-snooze-next-week = La semaine prochaine
actions-snooze-no-reply-three-days = Me rappeler sans réponse sous 3 jours
actions-snooze-no-reply-week = Me rappeler sans réponse sous une semaine

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Je le ferai revenir { $when } si personne ne répond
actions-snoozed-until = Reporté : { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] « { $subject } » n’a pas pu être modifié et est revenu dans la liste : { $error }
       *[no] « { $subject } » n’a pas pu être modifié : { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Pas encore de réponse
actions-woke-back = De retour après report
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title } : { $subject }

actions-account-offline = Ce compte n’est pas connecté pour le moment.
actions-not-in-mailbox = Cette conversation n’est plus dans la boîte ouverte.

# Marking done what may be done already.
actions-marked-done = Marqué comme terminé.
actions-done-already =
    { $n ->
        [one] Cette conversation est déjà terminée.
       *[other] Ces conversations sont déjà terminées.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Aucune
actions-swipe-done = Terminé
actions-swipe-snooze = Reporter
actions-swipe-trash = Corbeille
actions-swipe-read = Lu
actions-swipe-star = Suivre

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Réception
actions-swipe-button-inbox-tip = Déplacer vers la boîte de réception
actions-swipe-button-done = Terminé
actions-swipe-button-done-tip = Marquer comme terminé
actions-swipe-button-snooze = Reporter
actions-swipe-button-snooze-tip = Reporter
actions-swipe-button-delete = Supprimer
actions-swipe-button-delete-tip = Supprimer définitivement
actions-swipe-button-trash = Corbeille
actions-swipe-button-trash-tip = Placer dans la corbeille
actions-swipe-button-read = Lu
actions-swipe-button-read-tip = Marquer comme lu
actions-swipe-button-unread = Non lu
actions-swipe-button-unread-tip = Marquer comme non lu
actions-swipe-button-star = Suivre
actions-swipe-button-star-tip = Suivre
actions-swipe-button-unstar = Ne plus suivre
actions-swipe-button-unstar-tip = Ne plus suivre
actions-message-deleted = Message placé dans la corbeille
actions-menu-send-now = Envoyer maintenant

actions-menu-view-source = Afficher la source
actions-menu-appearance = Apparence

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Actions sur la conversation
actions-menu-mailbox-a11y = Actions sur la boîte
actions-menu-account-a11y = Actions sur le compte
actions-menu-label-a11y = Actions sur le libellé
actions-menu-image-a11y = Actions sur l’image
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Mois précédent
actions-snooze-next-month-a11y = Mois suivant
