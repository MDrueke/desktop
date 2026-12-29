# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Abonări
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Gestionează abonările
subscriptions-reading = Se parcurge corespondența ta…
subscriptions-none = Niciun buletin informativ în corespondența păstrată pe acest computer.

## The page's parts

subscriptions-by-hand = De finalizat manual
subscriptions-waiting = În curs
subscriptions-left = Dezabonat
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } din { $n }
subscriptions-left-before = Dezabonat anterior
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = Niciodată deschise
subscriptions-part-others = Celelalte
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = Cutia poștală afișată

## The senders, to tick

subscriptions-picked = Selectate: { $n }
subscriptions-pick-none = Debifează tot
# Beside a sender: how many emails it sent, how many of them were opened, or how many were
# already read when Nimbra began to count.
subscriptions-emails =
    { $n ->
        [one] { $n } e-mail
        [few] { $n } e-mailuri
       *[other] { $n } de e-mailuri
    }
subscriptions-opened = { $opened } din { $n } deschise
subscriptions-marked-read = { $read } din { $n } marcate ca citite
subscriptions-keep = Păstrează
subscriptions-kept = Păstrat

## The bar at the bottom

subscriptions-picked-senders = Expeditori selectați: { $n }
# Under the one above: how many of them write to a mailbox ("2 in Work"), or to how many
# mailboxes.
subscriptions-in = { $n } în { $account }
subscriptions-in-mailboxes =
    { $n ->
        [one] în { $n } cutie poștală
        [few] în { $n } cutii poștale
       *[other] în { $n } de cutii poștale
    }
subscriptions-ask = Te dezabonezi? Expeditori: { $n }
subscriptions-ask-now = Cereri trimise imediat: { $n }.
# Those that only take it on their website or by email.
subscriptions-ask-hand = De finalizat manual: { $n }.
subscriptions-archive = Arhivează și conversațiile lor din inbox ({ $n })
# How many senders have answered, of all those asked.
subscriptions-answers = Răspunsuri: { $n } din { $all }

## What came of it, beside a sender

subscriptions-sent = Cerere trimisă
subscriptions-accepted = Cerere acceptată
subscriptions-done-by-hand = Făcut manual
subscriptions-watch = Un expeditor care încă îți scrie după trei zile revine sus.

## To finish by hand: why, and the buttons

subscriptions-why-page = Acceptă doar pe site-ul său
subscriptions-why-email = Acceptă doar prin e-mail
subscriptions-why-refused = A refuzat cererea automată
subscriptions-why-unreached = Nimbra nu l-a putut contacta
subscriptions-why-unsure = Nimbra s-a închis înainte de răspuns
subscriptions-why-still-writes = Încă îți scrie după dezabonare
subscriptions-opened-page = Ai deschis pagina. E gata?
subscriptions-opened-email = Ai pregătit e-mailul. E trimis?
subscriptions-open-page = Deschide pagina
subscriptions-reopen-page = Deschide din nou
subscriptions-prepare-email = Pregătește e-mailul
subscriptions-again = Încearcă din nou
subscriptions-done = E gata
subscriptions-stay = Rămâi abonat la { $name }

## Once all have answered, when the page is closed

subscriptions-left-many = Expeditori care ți-au acceptat cererea: { $n }.
subscriptions-not-left-many = Expeditori de finalizat manual, în Abonări: { $n }.
