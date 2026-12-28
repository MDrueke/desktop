# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Abonnements
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Abonnements verwalten
subscriptions-reading = Deine E-Mails werden durchgesehen…
subscriptions-none = Keine Newsletter in den E-Mails, die auf diesem Computer gespeichert sind.
subscriptions-counted-since = Zählt, was du seit dem { $date } in Nimbra auf diesem Computer öffnest. Eine E-Mail, die ungeöffnet als gelesen markiert wurde, zählt nicht.

## The page's parts

subscriptions-by-hand = Von Hand abzuschließen
subscriptions-waiting = Läuft
subscriptions-left = Abbestellt
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } von { $n }
subscriptions-still = Noch abonniert
subscriptions-left-before = Früher abbestellt
subscriptions-senders = { $n } Absender

## The senders, to tick

subscriptions-pick = Markiere die, die du abbestellen möchtest.
subscriptions-picked = { $n } ausgewählt
subscriptions-pick-none = Alle abwählen
# A button: ticks every sender with no email opened in Nimbra on this computer.
subscriptions-pick-unopened =
    { $n ->
        [one] Den { $n } hier nicht geöffneten markieren
       *[other] Die { $n } hier nicht geöffneten markieren
    }
# Under a sender's name: how many emails, and the account they come to.
subscriptions-row =
    { $n ->
        [one] { $n } E-Mail · { $account }
       *[other] { $n } E-Mails · { $account }
    }
# How many of a sender's emails were opened, under a bar.
subscriptions-never = Nie geöffnet
subscriptions-some = { $opened } von { $n }
subscriptions-not-counted = Noch nicht gezählt
subscriptions-keep = Behalten
subscriptions-kept = Behalten

## The bar at the bottom

subscriptions-picked-senders = { $n } Absender ausgewählt
subscriptions-ask = { $n } Absender abbestellen?
subscriptions-ask-now =
    { $n ->
        [one] { $n } Anfrage geht sofort raus.
       *[other] { $n } Anfragen gehen sofort raus.
    }
# Those that only take it on their website or by email.
subscriptions-ask-hand = { $n } musst du von Hand abschließen.
subscriptions-archive =
    { $n ->
        [one] Auch { $n } Konversation von ihnen in deinem Posteingang archivieren
       *[other] Auch { $n } Konversationen von ihnen in deinem Posteingang archivieren
    }
# How many senders have answered, of all those asked.
subscriptions-answers =
    { $n ->
        [one] { $n } Antwort von { $all }
       *[other] { $n } Antworten von { $all }
    }

## What came of it, beside a sender

subscriptions-sent = Anfrage gesendet
subscriptions-accepted = Anfrage angenommen
subscriptions-done-by-hand = Von Hand erledigt
subscriptions-watch = Ein Absender, der dir nach drei Tagen noch schreibt, kommt wieder nach oben.

## To finish by hand: why, and the buttons

subscriptions-why-page = Nur auf der Website möglich
subscriptions-why-email = Nur per E-Mail möglich
subscriptions-why-refused = Hat die automatische Anfrage abgelehnt
subscriptions-why-unreached = Nimbra konnte ihn nicht erreichen
subscriptions-why-unsure = Nimbra wurde vor der Antwort geschlossen
subscriptions-why-still-writes = Schreibt dir nach dem Abbestellen immer noch
subscriptions-opened-page = Du hast die Seite geöffnet. Ist es erledigt?
subscriptions-opened-email = Du hast die E-Mail vorbereitet. Ist sie gesendet?
subscriptions-open-page = Seite öffnen
subscriptions-reopen-page = Erneut öffnen
subscriptions-prepare-email = E-Mail vorbereiten
subscriptions-again = Erneut versuchen
subscriptions-done = Erledigt
subscriptions-stay = { $name } weiter abonnieren

## Once all have answered, when the page is closed

subscriptions-left-many =
    { $n ->
        [one] { $n } Absender hat deine Abmeldung angenommen.
       *[other] { $n } Absender haben deine Abmeldung angenommen.
    }
subscriptions-not-left-many =
    { $n ->
        [one] { $n } Absender ist noch von Hand abzuschließen, unter „Abonnements“.
       *[other] { $n } Absender sind noch von Hand abzuschließen, unter „Abonnements“.
    }
