# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Abonnements
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Abonnements verwalten
subscriptions-reading = Deine E-Mails werden durchgesehen…
subscriptions-none = Keine Newsletter in den E-Mails, die auf diesem Computer gespeichert sind.

## The page's parts

subscriptions-by-hand = Von Hand abzuschließen
subscriptions-waiting = Läuft
subscriptions-left = Abbestellt
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } von { $n }
subscriptions-left-before = Früher abbestellt
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = Nie geöffnet
subscriptions-part-others = Andere
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = Angezeigtes Postfach

## The senders, to tick

subscriptions-picked = { $n } ausgewählt
subscriptions-pick-none = Alle abwählen
# Beside a sender: how many emails it sent, how many of them were opened, or how many were
# already read when Nimbra began to count.
subscriptions-emails =
    { $n ->
        [one] { $n } E-Mail
       *[other] { $n } E-Mails
    }
subscriptions-opened = { $opened } von { $n } geöffnet
subscriptions-marked-read = { $read } von { $n } als gelesen markiert
subscriptions-keep = Behalten
subscriptions-kept = Behalten

## The bar at the bottom

subscriptions-picked-senders = { $n } Absender ausgewählt
# Under the one above: how many of them write to a mailbox ("2 in Work"), or to how many
# mailboxes.
subscriptions-in = { $n } in { $account }
subscriptions-in-mailboxes =
    { $n ->
        [one] in { $n } Postfach
       *[other] in { $n } Postfächern
    }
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
