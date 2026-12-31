# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected =
    { $n ->
        [one] { $n } sélectionnée
       *[other] Les { $n } sélectionnées
    }
# Some threads are picked; { $n } is how many.
list-selected =
    { $n ->
        [one] { $n } sélectionnée
       *[other] { $n } sélectionnées
    }
list-select-all = Tout sélectionner
list-clear-selection = Effacer la sélection
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Les { $count } premières conversations sont sélectionnées.
       *[other] Les { $count } premières conversations sont sélectionnées.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } conversation sélectionnée
       *[other] { $n } conversations sélectionnées
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Marquer comme terminé
list-move-to-inbox = Remettre dans la boîte de réception
list-read-or-unread = Lu ou non lu
list-star = Suivre
list-label = Libellé
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Reçu
list-move-to = Déplacer vers
list-snooze = Reporter
list-spam = Spam
list-trash = Corbeille
list-select = Sélectionner
list-deselect = Désélectionner
list-saving-to-drafts = Enregistrement dans Brouillons
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Enregistré localement, en attente de synchronisation
list-scheduled-to-send = Envoi programmé
list-remind-if-no-reply = Me rappeler sans réponse sous 3 jours

## Pull to refresh

list-pull-to-refresh = Tirez pour actualiser
list-release-to-refresh = Relâchez pour actualiser
list-checking-for-mail = Relève du courrier…
# Shown when a refresh has finished.
list-pull-done = Terminé

## The list's header

# Filter: every thread.
list-filter-all = Tous
# Filter: unread threads only.
list-filter-unread = Non lus
list-filter-needs-reply = À répondre
list-compose = Rédiger
list-new-message = Nouveau message

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Rien de non lu dans { $mailbox }
list-empty-unread-line = Ce que vous avez lu est toujours là.
list-empty-search-title = Aucun résultat
# { $query } is what was searched for.
list-empty-search-line = Rien ne correspond à « { $query } ».
list-search-for = Résultats pour « { $query } »
list-create-filter = Créer un filtre
list-search-count =
    { $n ->
        [one] { $count } résultat
       *[other] { $count } résultats
    }
list-search-about =
    { $n ->
        [one] Environ { $count } résultat
       *[other] Environ { $count } résultats
    }
list-empty-unlisted-title = Tout n’est pas encore là
list-empty-unlisted-line = Le reste n’a pas pu être vérifié. Rechargez pour réessayer.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Rien dans { $mailbox }
list-empty-snoozed-line = Appuyez sur H sur une conversation pour la mettre de côté jusqu’à plus tard.
# Under the first new senders, over the inbox: opens all of them in Gatekeeper. { $n } is how
# many people wait, 5 or more.
new-senders-show-all = Tout afficher ({ $n })
list-empty-screener-title = Personne n’attend
list-empty-screener-line = Les messages des personnes que vous ne connaissez pas attendent ici votre réponse.
list-empty-scheduled-line = Les messages envoyés plus tard attendent ici leur départ.
list-empty-reminders-line = Appuyez sur H et choisissez « Me rappeler sans réponse » pour être prévenu quand personne ne répond.
list-empty-line = Les conversations apparaîtront ici.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Rien de non lu.
        [one] { $count } conversation non lue.
       *[other] { $count } conversations non lues.
    }
list-idle-drafts-line = Les messages commencés attendent ici que vous les envoyiez.
# Beside the J and K keys: they move through the list.
list-idle-move = Naviguer
# Beside the Return key: it opens the conversation.
list-idle-open = Ouvrir

## Inbox Zero

list-inbox-zero = Inbox Zero.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Appuyez sur
list-undo-after = pour annuler
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Programmés
list-mailbox-trash = Corbeille
list-mailbox-spam = Spam
list-mailbox-inbox = Boîte de réception
list-mailbox-drafts = Brouillons
list-mailbox-sent = Envoyés
list-mailbox-done = Terminé

## The list's sections

list-section-senders = NOUVEAUX EXPÉDITEURS
list-section-starred = SUIVIS
list-section-rest = TOUT LE RESTE

## Dragging threads

list-drag-other-account = Ces conversations appartiennent à un autre compte, et celui-ci ne peut pas les recevoir.
list-drag-already-in-inbox = Déjà dans la boîte de réception.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Moi

## Screen readers

list-filters-a11y = Filtre
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Non lue
list-row-starred-a11y = Suivie
list-row-draft = Brouillon
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } et { $n } autre
       *[other] { $sender } et { $n } autres
    }
list-row-snoozed-a11y = Reportée jusqu’à { $when }
list-row-reminder-a11y = Revient { $when } si personne ne répond
list-row-messages-a11y =
    { $n ->
        [one] { $n } message
       *[other] { $n } messages
    }
list-row-group-a11y = Groupe
list-group-count-more-a11y = { $n } ou plus
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Retour à la boîte de réception
list-group-done-title =
    { $n ->
        [one] Marquer { $n } conversation comme terminée ?
       *[other] Marquer { $n } conversations comme terminées ?
    }
list-group-trash-title =
    { $n ->
        [one] Placer { $n } conversation dans la corbeille ?
       *[other] Placer { $n } conversations dans la corbeille ?
    }
list-group-ask-starred =
    { $n ->
        [one] { $n } d’entre elles est suivie.
       *[other] { $n } d’entre elles sont suivies.
    }
list-group-ask-older = Les conversations plus anciennes avec cet expéditeur restent.
list-row-invite-a11y = Invitation
list-row-attachments-a11y = Pièces jointes
list-row-note-a11y = Note : { $note }
list-loading-a11y = Chargement du courrier
list-loading-more-a11y = Chargement d’autres conversations

list-duplicate-also-in = Aussi dans { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Tous les fichiers
files-kind-image = Images
files-kind-pdf = PDF
files-kind-document = Documents
files-kind-sheet = Feuilles de calcul
files-kind-slides = Présentations
files-kind-video = Vidéos
files-kind-audio = Audio
files-kind-archive = Fichiers ZIP
files-kind-invite = Invitations
files-kind-code = Code
files-kind-other = Autres fichiers
files-anyone = Tout le monde
files-you = Moi
files-find = Trouver un fichier
files-kinds-a11y = Type de fichier
files-senders-a11y = Envoyé par
files-since = Fichiers depuis { $date }
files-everything = Tous les fichiers
files-kept = Fichiers du courrier conservé de chaque compte
files-keep-more = Conserver le courrier plus ancien
files-downloading = Le courrier plus ancien est encore en cours de téléchargement.
files-empty = Aucun fichier pour l’instant
files-empty-line = Les fichiers que vous avez envoyés et reçus.
files-empty-match = Aucun fichier ne correspond
files-show-all = Afficher tous les fichiers
files-save-all = Tout enregistrer
files-clear = Effacer
files-picked = { $n ->
    [one] 1 fichier choisi
   *[other] { $n } fichiers choisis
}
files-saved = { $n ->
    [one] 1 fichier enregistré dans { $folder }.
   *[other] { $n } fichiers enregistrés dans { $folder }.
}
