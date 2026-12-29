# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Abonnements
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Gérer les abonnements
subscriptions-reading = Lecture de vos e-mails…
subscriptions-none = Aucune newsletter dans les e-mails conservés sur cet ordinateur.

## The page's parts

subscriptions-by-hand = À finir à la main
subscriptions-waiting = En cours
subscriptions-left = Désabonnés
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } sur { $n }
subscriptions-left-before = Désabonnés avant
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = Jamais ouverts
subscriptions-part-others = Les autres
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = Boîte affichée

## The senders, to tick

subscriptions-picked =
    { $n ->
        [one] { $n } sélectionné
       *[other] { $n } sélectionnés
    }
subscriptions-pick-none = Tout décocher
# Beside a sender: how many emails it sent, how many of them were opened, or how many were
# already read when Nimbra began to count.
subscriptions-emails =
    { $n ->
        [one] { $n } e-mail
       *[other] { $n } e-mails
    }
subscriptions-opened =
    { $opened ->
        [one] { $opened } ouvert sur { $n }
       *[other] { $opened } ouverts sur { $n }
    }
subscriptions-marked-read =
    { $read ->
        [one] { $read } marqué lu sur { $n }
       *[other] { $read } marqués lus sur { $n }
    }
subscriptions-keep = Garder
subscriptions-kept = Gardé

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } expéditeur sélectionné
       *[other] { $n } expéditeurs sélectionnés
    }
# Under the one above: how many of them write to a mailbox ("2 in Work"), or to how many
# mailboxes.
subscriptions-in = { $n } dans { $account }
subscriptions-in-mailboxes =
    { $n ->
        [one] dans { $n } boîte
       *[other] dans { $n } boîtes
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
