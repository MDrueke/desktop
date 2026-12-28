# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Abonnements
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Gérer les abonnements
subscriptions-reading = Lecture de vos e-mails…
subscriptions-none = Aucune newsletter dans les e-mails conservés sur cet ordinateur.
subscriptions-counted-since = Compte ce que vous ouvrez dans Nimbra sur cet ordinateur, depuis le { $date }. Un e-mail marqué comme lu sans être ouvert ne compte pas.

## The page's parts

subscriptions-by-hand = À finir à la main
subscriptions-waiting = En cours
subscriptions-left = Désabonnés
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } sur { $n }
subscriptions-still = Toujours abonné
subscriptions-left-before = Désabonnés avant
subscriptions-senders =
    { $n ->
        [one] { $n } expéditeur
       *[other] { $n } expéditeurs
    }

## The senders, to tick

subscriptions-pick = Cochez ceux que vous voulez quitter.
subscriptions-picked =
    { $n ->
        [one] { $n } sélectionné
       *[other] { $n } sélectionnés
    }
subscriptions-pick-none = Tout décocher
# A button: ticks every sender with no email opened in Nimbra on this computer.
subscriptions-pick-unopened =
    { $n ->
        [one] Cocher le { $n } non ouvert ici
       *[other] Cocher les { $n } non ouverts ici
    }
# Under a sender's name: how many emails, and the account they come to.
subscriptions-row =
    { $n ->
        [one] { $n } e-mail · { $account }
       *[other] { $n } e-mails · { $account }
    }
# How many of a sender's emails were opened, under a bar.
subscriptions-never = Jamais ouvert
subscriptions-some = { $opened } sur { $n }
subscriptions-not-counted = Pas compté
subscriptions-keep = Garder
subscriptions-kept = Gardé

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } expéditeur sélectionné
       *[other] { $n } expéditeurs sélectionnés
    }
subscriptions-ask =
    { $n ->
        [one] Se désabonner de { $n } expéditeur ?
       *[other] Se désabonner de { $n } expéditeurs ?
    }
subscriptions-ask-now =
    { $n ->
        [one] { $n } demande part tout de suite.
       *[other] { $n } demandes partent tout de suite.
    }
# Those that only take it on their website or by email.
subscriptions-ask-hand =
    { $n ->
        [one] { $n } sera à finir à la main.
       *[other] { $n } seront à finir à la main.
    }
subscriptions-archive =
    { $n ->
        [one] Archiver aussi leur { $n } conversation dans la boîte de réception
       *[other] Archiver aussi leurs { $n } conversations dans la boîte de réception
    }
# How many senders have answered, of all those asked.
subscriptions-answers =
    { $n ->
        [one] { $n } réponse sur { $all }
       *[other] { $n } réponses sur { $all }
    }

## What came of it, beside a sender

subscriptions-sent = Demande envoyée
subscriptions-accepted = Demande acceptée
subscriptions-done-by-hand = Fait à la main
subscriptions-watch = Un expéditeur qui vous écrit encore après trois jours remonte en haut.

## To finish by hand: why, and the buttons

subscriptions-why-page = Ne se quitte que sur son site
subscriptions-why-email = Ne se quitte que par e-mail
subscriptions-why-refused = A refusé la demande automatique
subscriptions-why-unreached = Nimbra n’a pas pu le joindre
subscriptions-why-unsure = Nimbra s’est fermé avant sa réponse
subscriptions-why-still-writes = Vous écrit encore après votre désabonnement
subscriptions-opened-page = Vous avez ouvert sa page. C’est fait ?
subscriptions-opened-email = Vous avez préparé l’e-mail. Il est envoyé ?
subscriptions-open-page = Ouvrir sa page
subscriptions-reopen-page = Rouvrir
subscriptions-prepare-email = Préparer l’e-mail
subscriptions-again = Réessayer
subscriptions-done = C’est fait
subscriptions-stay = Rester abonné à { $name }

## Once all have answered, when the page is closed

subscriptions-left-many =
    { $n ->
        [one] { $n } expéditeur a accepté votre désabonnement.
       *[other] { $n } expéditeurs ont accepté votre désabonnement.
    }
subscriptions-not-left-many =
    { $n ->
        [one] { $n } expéditeur reste à finir à la main, dans Abonnements.
       *[other] { $n } expéditeurs restent à finir à la main, dans Abonnements.
    }
