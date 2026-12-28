# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Tilaukset
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Hallitse tilauksia
subscriptions-reading = Käydään läpi viestejäsi…
subscriptions-none = Tälle tietokoneelle tallennetuissa viesteissä ei ole uutiskirjeitä.
subscriptions-counted-since = Laskee viestit, jotka avaat Nimbrassa tällä tietokoneella, alkaen { $date }. Avaamatta luetuksi merkittyä viestiä ei lasketa.

## The page's parts

subscriptions-by-hand = Viimeisteltävä käsin
subscriptions-waiting = Käynnissä
subscriptions-left = Peruttu
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } / { $n }
subscriptions-still = Tilaus voimassa
subscriptions-left-before = Peruttu aiemmin
subscriptions-senders =
    { $n ->
        [one] { $n } lähettäjä
       *[other] { $n } lähettäjää
    }

## The senders, to tick

subscriptions-pick = Valitse ne, joiden tilauksen haluat perua.
subscriptions-picked = { $n } valittu
subscriptions-pick-none = Poista valinnat
# A button: ticks every sender with no email opened in Nimbra on this computer.
subscriptions-pick-unopened =
    { $n ->
        [one] Valitse { $n }, jota ei ole avattu täällä
       *[other] Valitse { $n }, joita ei ole avattu täällä
    }
# Under a sender's name: how many emails, and the account they come to.
subscriptions-row =
    { $n ->
        [one] { $n } viesti · { $account }
       *[other] { $n } viestiä · { $account }
    }
# How many of a sender's emails were opened, under a bar.
subscriptions-never = Ei koskaan avattu
subscriptions-some = { $opened } / { $n }
subscriptions-not-counted = Ei vielä laskettu
subscriptions-keep = Säilytä
subscriptions-kept = Säilytetty

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } lähettäjä valittu
       *[other] { $n } lähettäjää valittu
    }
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
