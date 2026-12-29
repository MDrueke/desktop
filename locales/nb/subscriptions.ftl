# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Abonnementer
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Administrer abonnementer
subscriptions-reading = Ser gjennom e-posten din…
subscriptions-none = Ingen nyhetsbrev i e-posten som er lagret på denne datamaskinen.

## The page's parts

subscriptions-by-hand = Må fullføres for hånd
subscriptions-waiting = Pågår
subscriptions-left = Avsluttet
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } av { $n }
subscriptions-left-before = Avsluttet tidligere
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = Aldri åpnet
subscriptions-part-others = Andre
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = Postboks som vises

## The senders, to tick

subscriptions-picked = { $n } valgt
subscriptions-pick-none = Fjern alle kryss
# Beside a sender: how many emails it sent, how many of them were opened, or how many were
# already read when Nimbra began to count.
subscriptions-emails =
    { $n ->
        [one] { $n } e-post
       *[other] { $n } e-poster
    }
subscriptions-opened = { $opened } av { $n } åpnet
subscriptions-marked-read = { $read } av { $n } merket som lest
subscriptions-keep = Behold
subscriptions-kept = Beholdt

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } avsender valgt
       *[other] { $n } avsendere valgt
    }
# Under the one above: how many of them write to a mailbox ("2 in Work"), or to how many
# mailboxes.
subscriptions-in = { $n } i { $account }
subscriptions-in-mailboxes =
    { $n ->
        [one] i { $n } postboks
       *[other] i { $n } postbokser
    }
subscriptions-ask =
    { $n ->
        [one] Avslutte abonnementet hos { $n } avsender?
       *[other] Avslutte abonnementet hos { $n } avsendere?
    }
subscriptions-ask-now =
    { $n ->
        [one] { $n } forespørsel sendes med en gang.
       *[other] { $n } forespørsler sendes med en gang.
    }
# Those that only take it on their website or by email.
subscriptions-ask-hand = { $n } må du fullføre for hånd.
subscriptions-archive =
    { $n ->
        [one] Arkiver også { $n } samtale med dem i innboksen
       *[other] Arkiver også { $n } samtaler med dem i innboksen
    }
# How many senders have answered, of all those asked.
subscriptions-answers = { $n } svar av { $all }

## What came of it, beside a sender

subscriptions-sent = Forespørsel sendt
subscriptions-accepted = Forespørsel godtatt
subscriptions-done-by-hand = Gjort for hånd
subscriptions-watch = En avsender som fortsatt skriver til deg etter tre dager, kommer øverst igjen.

## To finish by hand: why, and the buttons

subscriptions-why-page = Kan bare gjøres på nettstedet
subscriptions-why-email = Kan bare gjøres via e-post
subscriptions-why-refused = Avslo den automatiske forespørselen
subscriptions-why-unreached = Nimbra fikk ikke kontakt
subscriptions-why-unsure = Nimbra ble lukket før svaret
subscriptions-why-still-writes = Skriver fortsatt til deg etter at du avsluttet
subscriptions-opened-page = Du åpnet siden. Er det gjort?
subscriptions-opened-email = Du klargjorde e-posten. Er den sendt?
subscriptions-open-page = Åpne siden
subscriptions-reopen-page = Åpne igjen
subscriptions-prepare-email = Klargjør e-posten
subscriptions-again = Prøv igjen
subscriptions-done = Det er gjort
subscriptions-stay = Fortsett å abonnere på { $name }

## Once all have answered, when the page is closed

subscriptions-left-many =
    { $n ->
        [one] { $n } avsender godtok forespørselen din.
       *[other] { $n } avsendere godtok forespørselen din.
    }
subscriptions-not-left-many =
    { $n ->
        [one] { $n } avsender må fortsatt fullføres for hånd, i Abonnementer.
       *[other] { $n } avsendere må fortsatt fullføres for hånd, i Abonnementer.
    }
