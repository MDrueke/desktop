## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name } : { $n ->
        [one] { $n } conversation
       *[other] { $n } conversations
    }
# Everything was as the action would set it.
quick-nothing = { $name } : rien à changer.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } laissée telle quelle : { $why }.
       *[other] { $n } laissées telles quelles : { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
        [one] { $accounts } n’a pas de dossier « { $folder } »
       *[other] { $accounts } n’ont pas de dossier « { $folder } »
    }
quick-no-tag =
    { $count ->
        [one] { $accounts } n’a pas de libellé « { $tag } »
       *[other] { $accounts } n’ont pas de libellé « { $tag } »
    }
quick-not-connected =
    { $count ->
        [one] { $accounts } n’est pas connecté
       *[other] { $accounts } ne sont pas connectés
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] les dossiers de { $accounts } ne sont pas encore connus, ouvrez ce compte une fois
       *[other] les dossiers de { $accounts } ne sont pas encore connus, ouvrez chaque compte une fois
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = dans Brouillons, Spam ou Corbeille
# Reminders are kept with the mail on this computer.
quick-no-reminders = les e-mails conservés sur ce { -device } ne peuvent pas être ouverts, rien ne les ferait donc revenir
# Several account names.
quick-two = { $one } et { $two }
quick-more = { $one }, { $two } et { $n } de plus

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Nouvelle
quick-edit = Modifier
quick-delete = Supprimer
quick-delete-question = Supprimer « { $name } » ?
# The page's title.
quick-title-new = Nouvelle action rapide
quick-title-edit = Modifier l’action rapide
quick-name = Nom
# An example of a name.
quick-name-placeholder = Newsletters
quick-key = Touche
quick-key-detail = Agit sur la conversation ouverte ou sur celles sélectionnées.
quick-key-clear = Retirer la touche
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } est déjà utilisée par : { $names }. L’enregistrement la reprend.
# The heading over the steps below.
quick-steps = Étapes
quick-step-read = Lu ou non lu
quick-step-star = Suivi
quick-step-add-tags = Ajouter des libellés
quick-step-remove-tags = Retirer des libellés
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Me rappeler
quick-no-reminder = Aucun rappel
quick-remind-detail = Elle quitte la boîte de réception et revient à ce moment-là.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Reporter : { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Ensuite
# A step's options; the first leaves the conversation as it is.
quick-as-is = Laisser tel quel
quick-mark-read = Marquer comme lu
quick-mark-unread = Marquer comme non lu
quick-star-on = Suivre
quick-star-off = Ne plus suivre
quick-choose-tag = Choisir un libellé…
quick-no-tags = Aucun libellé pour l’instant
quick-all-tags = Aucun autre libellé
# The ✕ on a tag in the list.
quick-tag-off = Retirer « { $tag } » de la liste
quick-then-stay = Laisser sur place
quick-then-archive = Archiver
quick-then-move = Déplacer
quick-folder = Dossier
quick-folder-detail = Recherché par son nom dans le compte de chaque conversation.
quick-choose-folder = Choisir un dossier…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Dans aucun compte actuellement : { $names }
quick-save = Enregistrer
quick-needs = Il faut un nom et au moins une étape.
# Its steps in a line, under its name.
quick-sum-add = Ajouter { $tags }
quick-sum-remove = Retirer { $tags }
quick-sum-move = Déplacer vers { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Plus dans Réglages › Raccourcis
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Modifier les actions rapides…

quick-step-copy = Copier aussi dans
quick-copy-detail = Une seconde copie, où que la conversation aille elle-même.
quick-no-copy = Aucune copie
quick-sum-copy = Copier dans { $folder }
quick-one-folder = sur { $accounts }, un e-mail ne peut être que dans un seul dossier, une copie le déplacerait
quick-step-save = Enregistrer les pièces jointes dans
quick-save-detail = En tout premier ; Annuler y laisse les fichiers.
quick-save-off = Ne pas enregistrer
quick-save-gone = Absent de cet ordinateur actuellement : { $folder }
quick-sum-save = Enregistrer les pièces jointes dans { $folder }
quick-saving = { $name } : enregistrement des pièces jointes…
quick-saved = Fichiers enregistrés dans { $folder } : { $n }. Annuler les y laisse.
quick-saved-before = Les pièces jointes sont déjà dans { $folder }.
quick-no-files = Aucune pièce jointe à enregistrer.
quick-saved-only = La liste a changé entre-temps, les autres étapes n’ont donc pas été faites.
quick-no-save-folder = le dossier « { $folder } » est inaccessible
quick-not-saved = « { $file } » n’a pas pu être enregistré ({ $error })
quick-not-read = les pièces jointes n’ont pas pu être lues ({ $error })
quick-locked = chiffré, impossible à ouvrir ici
