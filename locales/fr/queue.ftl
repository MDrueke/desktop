## Action queue (the list header's pill and Actions)

# Actions: the list header's pill opens it, listing what bulk actions are doing.
queue-title = Actions
queue-cancel = Annuler
queue-cancel-all = Tout annuler
queue-retry = Réessayer
# How far an action is: threads with an answer, of all of them.
queue-count = { $done } sur { $total }
# An action in line behind another; { $name } is that action's name ("Move to trash").
queue-starts-after = Commence après « { $name } »
queue-waiting-online = En attente de connexion
queue-empty = Rien n’attend d’être envoyé.
# The pill while one action runs; { $title } is its name ("Mark as read").
queue-pill-one = { $title } · { $done } sur { $total }
# The pill while several run; { $n } is how many.
queue-pill-several = { $n } actions · { $done } sur { $total }
# Threads the server refused to move (they are back where they were, until Retry).
queue-failed-move =
    { $n ->
        [one] { $n } n’a pas pu être déplacé
       *[other] { $n } n’ont pas pu être déplacés
    }
queue-failed-change =
    { $n ->
        [one] { $n } n’a pas pu être modifié
       *[other] { $n } n’ont pas pu être modifiés
    }
# Action names; { $name } is a label or folder.
queue-move-to = Déplacer vers « { $name } »
queue-label = Appliquer le libellé « { $name } »
queue-unlabel = Retirer « { $name } »
# A finished action, under its name; { $n } is how many threads.
queue-done-read = { $n } marqués comme lus
queue-done-unread = { $n } marqués comme non lus
queue-done-starred = { $n } suivis
queue-done-unstarred = { $n } plus suivis
queue-done-moved = { $n } déplacés vers « { $name } »
queue-back = Retour aux actions
queue-thread-cancel = Annuler cette conversation
queue-put-back = Remis en place
queue-sum-moved = { $n } déplacés
queue-sum-done = { $n } terminés
queue-sum-waiting = { $n } en attente
queue-sum-cancelled = { $n } annulés
queue-footer-cancel = Annuler arrête ce qui reste.
queue-footer-undo = Annuler l’action rétablit les { $n }.
queue-ago-now = à l’instant
queue-ago-minutes = il y a { $n } min

queue-item-waiting-a11y = En attente
queue-item-sending-a11y = En cours
queue-item-done-a11y = Terminé
queue-item-failed-a11y = Échec
