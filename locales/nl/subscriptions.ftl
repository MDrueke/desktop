# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Abonnementen
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Beheer abonnementen
subscriptions-reading = Je mail wordt doorzocht…
subscriptions-none = Geen nieuwsbrieven in de mail die op deze computer wordt bewaard.
subscriptions-counted-since = Telt wat je sinds { $date } in Nimbra op deze computer opent. Een e-mail die ongeopend als gelezen is gemarkeerd, telt niet mee.

## The page's parts

subscriptions-by-hand = Zelf af te ronden
subscriptions-waiting = Bezig
subscriptions-left = Afgemeld
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } van { $n }
subscriptions-still = Nog geabonneerd
subscriptions-left-before = Eerder afgemeld
subscriptions-senders =
    { $n ->
        [one] { $n } afzender
       *[other] { $n } afzenders
    }

## The senders, to tick

subscriptions-pick = Vink aan voor wie je je wilt afmelden.
subscriptions-picked = { $n } geselecteerd
subscriptions-pick-none = Vink alles uit
# A button: ticks every sender with no email opened in Nimbra on this computer.
subscriptions-pick-unopened = Vink de { $n } aan die hier niet zijn geopend
# Under a sender's name: how many emails, and the account they come to.
subscriptions-row =
    { $n ->
        [one] { $n } e-mail · { $account }
       *[other] { $n } e-mails · { $account }
    }
# How many of a sender's emails were opened, under a bar.
subscriptions-never = Nooit geopend
subscriptions-some = { $opened } van { $n }
subscriptions-not-counted = Nog niet geteld
subscriptions-keep = Behouden
subscriptions-kept = Behouden

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } afzender geselecteerd
       *[other] { $n } afzenders geselecteerd
    }
subscriptions-ask =
    { $n ->
        [one] Afmelden bij { $n } afzender?
       *[other] Afmelden bij { $n } afzenders?
    }
subscriptions-ask-now =
    { $n ->
        [one] { $n } verzoek gaat meteen weg.
       *[other] { $n } verzoeken gaan meteen weg.
    }
# Those that only take it on their website or by email.
subscriptions-ask-hand = { $n } moet je zelf afronden.
subscriptions-archive =
    { $n ->
        [one] Archiveer ook { $n } gesprek in je inbox
       *[other] Archiveer ook hun { $n } gesprekken in je inbox
    }
# How many senders have answered, of all those asked.
subscriptions-answers =
    { $n ->
        [one] { $n } antwoord van { $all }
       *[other] { $n } antwoorden van { $all }
    }

## What came of it, beside a sender

subscriptions-sent = Verzoek verstuurd
subscriptions-accepted = Verzoek geaccepteerd
subscriptions-done-by-hand = Zelf gedaan
subscriptions-watch = Een afzender die je na drie dagen nog schrijft, komt weer bovenaan.

## To finish by hand: why, and the buttons

subscriptions-why-page = Kan alleen op de website
subscriptions-why-email = Kan alleen per e-mail
subscriptions-why-refused = Weigerde het automatische verzoek
subscriptions-why-unreached = Nimbra kon deze niet bereiken
subscriptions-why-unsure = Nimbra werd gesloten vóór het antwoord
subscriptions-why-still-writes = Schrijft je nog steeds na je afmelding
subscriptions-opened-page = Je hebt de pagina geopend. Is het gelukt?
subscriptions-opened-email = Je hebt de e-mail voorbereid. Is die verstuurd?
subscriptions-open-page = Open de pagina
subscriptions-reopen-page = Open opnieuw
subscriptions-prepare-email = Bereid de e-mail voor
subscriptions-again = Probeer opnieuw
subscriptions-done = Het is klaar
subscriptions-stay = Blijf geabonneerd op { $name }

## Once all have answered, when the page is closed

subscriptions-left-many =
    { $n ->
        [one] { $n } afzender heeft je afmelding geaccepteerd.
       *[other] { $n } afzenders hebben je afmelding geaccepteerd.
    }
subscriptions-not-left-many =
    { $n ->
        [one] { $n } afzender moet je nog zelf afronden, in Abonnementen.
       *[other] { $n } afzenders moet je nog zelf afronden, in Abonnementen.
    }
