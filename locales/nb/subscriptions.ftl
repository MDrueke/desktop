# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Abonnementer
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Administrer abonnementer
subscriptions-reading = Ser gjennom e-posten din…
subscriptions-none = Ingen nyhetsbrev i e-posten som er lagret på denne datamaskinen.
subscriptions-counted-since = Teller det du åpner i Nimbra på denne datamaskinen, siden { $date }. En e-post som er merket som lest uten å være åpnet, teller ikke.

## The page's parts

subscriptions-by-hand = Må fullføres for hånd
subscriptions-waiting = Pågår
subscriptions-left = Avsluttet
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } av { $n }
subscriptions-still = Abonnerer fortsatt
subscriptions-left-before = Avsluttet tidligere
subscriptions-senders =
    { $n ->
        [one] { $n } avsender
       *[other] { $n } avsendere
    }

## The senders, to tick

subscriptions-pick = Kryss av for dem du vil slutte å få e-post fra.
subscriptions-picked = { $n } valgt
subscriptions-pick-none = Fjern alle kryss
# A button: ticks every sender with no email opened in Nimbra on this computer.
subscriptions-pick-unopened =
    { $n ->
        [one] Kryss av den { $n } som ikke er åpnet her
       *[other] Kryss av de { $n } som ikke er åpnet her
    }
# Under a sender's name: how many emails, and the account they come to.
subscriptions-row =
    { $n ->
        [one] { $n } e-post · { $account }
       *[other] { $n } e-poster · { $account }
    }
# How many of a sender's emails were opened, under a bar.
subscriptions-never = Aldri åpnet
subscriptions-some = { $opened } av { $n }
subscriptions-not-counted = Ikke talt ennå
subscriptions-keep = Behold
subscriptions-kept = Beholdt

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } avsender valgt
       *[other] { $n } avsendere valgt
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
