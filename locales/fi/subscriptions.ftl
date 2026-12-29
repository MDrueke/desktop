# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Tilaukset
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Hallitse tilauksia
subscriptions-reading = Käydään läpi viestejäsi…
subscriptions-none = Tälle tietokoneelle tallennetuissa viesteissä ei ole uutiskirjeitä.

## The page's parts

subscriptions-by-hand = Viimeisteltävä käsin
subscriptions-waiting = Käynnissä
subscriptions-left = Peruttu
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } / { $n }
subscriptions-left-before = Peruttu aiemmin
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = Ei koskaan avattu
subscriptions-part-others = Muut
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = Näytettävä postilaatikko

## The senders, to tick

subscriptions-picked = { $n } valittu
subscriptions-pick-none = Poista valinnat
# Beside a sender: how many emails it sent, how many of them were opened, or how many were
# already read when Nimbra began to count.
subscriptions-emails =
    { $n ->
        [one] { $n } sähköposti
       *[other] { $n } sähköpostia
    }
subscriptions-opened = { $opened }/{ $n } avattu
subscriptions-marked-read = { $read }/{ $n } merkitty luetuksi
subscriptions-keep = Säilytä
subscriptions-kept = Säilytetty

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } lähettäjä valittu
       *[other] { $n } lähettäjää valittu
    }
# Under the one above: how many of them write to a mailbox ("2 in Work"), or to how many
# mailboxes.
subscriptions-in = { $account }: { $n }
subscriptions-in-mailboxes = { $n } postilaatikossa
subscriptions-ask =
    { $n ->
        [one] Perutaanko { $n } lähettäjän tilaus?
       *[other] Perutaanko { $n } lähettäjän tilaukset?
    }
subscriptions-ask-now =
    { $n ->
        [one] { $n } pyyntö lähtee heti.
       *[other] { $n } pyyntöä lähtee heti.
    }
# Those that only take it on their website or by email.
subscriptions-ask-hand = { $n } jää sinun viimeisteltäväksesi.
subscriptions-archive =
    { $n ->
        [one] Arkistoi myös { $n } keskustelu saapuneista
       *[other] Arkistoi myös heidän { $n } keskusteluaan saapuneista
    }
# How many senders have answered, of all those asked.
subscriptions-answers =
    { $n ->
        [one] { $n } vastaus / { $all }
       *[other] { $n } vastausta / { $all }
    }

## What came of it, beside a sender

subscriptions-sent = Pyyntö lähetetty
subscriptions-accepted = Pyyntö hyväksytty
subscriptions-done-by-hand = Tehty käsin
subscriptions-watch = Lähettäjä, joka kirjoittaa sinulle vielä kolmen päivän jälkeen, palaa ylimmäksi.

## To finish by hand: why, and the buttons

subscriptions-why-page = Onnistuu vain verkkosivustolla
subscriptions-why-email = Onnistuu vain sähköpostitse
subscriptions-why-refused = Hylkäsi automaattisen pyynnön
subscriptions-why-unreached = Nimbra ei saanut yhteyttä
subscriptions-why-unsure = Nimbra suljettiin ennen vastausta
subscriptions-why-still-writes = Kirjoittaa sinulle yhä perumisen jälkeen
subscriptions-opened-page = Avasit sivun. Onko se tehty?
subscriptions-opened-email = Valmistelit viestin. Onko se lähetetty?
subscriptions-open-page = Avaa sivu
subscriptions-reopen-page = Avaa uudelleen
subscriptions-prepare-email = Valmistele viesti
subscriptions-again = Yritä uudelleen
subscriptions-done = Se on tehty
subscriptions-stay = Pidä tilaus: { $name }

## Once all have answered, when the page is closed

subscriptions-left-many =
    { $n ->
        [one] { $n } lähettäjä hyväksyi perumispyyntösi.
       *[other] { $n } lähettäjää hyväksyi perumispyyntösi.
    }
subscriptions-not-left-many =
    { $n ->
        [one] { $n } lähettäjä on vielä viimeisteltävä käsin kohdassa Tilaukset.
       *[other] { $n } lähettäjää on vielä viimeisteltävä käsin kohdassa Tilaukset.
    }
