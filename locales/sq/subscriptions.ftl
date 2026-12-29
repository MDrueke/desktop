# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Abonimet
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Menaxho abonimet
subscriptions-reading = Po shikohet posta juaj…
subscriptions-none = Asnjë buletin në postën e ruajtur në këtë kompjuter.
subscriptions-counted-since = Numëron çfarë hapni në Nimbra në këtë kompjuter, që nga { $date }. Një email i shënuar si i lexuar pa u hapur nuk numërohet.

## The page's parts

subscriptions-by-hand = Për t’u përfunduar me dorë
subscriptions-waiting = Në vazhdim
subscriptions-left = U çabonuat
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } nga { $n }
subscriptions-still = Ende i abonuar
subscriptions-left-before = Çabonuar më parë
subscriptions-senders = { $n } dërgues

## The senders, to tick

subscriptions-pick = Shënoni ata që doni të lini.
subscriptions-picked =
    { $n ->
        [one] { $n } i zgjedhur
       *[other] { $n } të zgjedhur
    }
subscriptions-pick-none = Hiq të gjitha shenjat
# A button: ticks every sender with no email opened in Nimbra on this computer.
subscriptions-pick-unopened =
    { $n ->
        [one] Shëno { $n } të pahapur këtu
       *[other] Shëno { $n } të pahapurit këtu
    }
# Under a sender's name: how many emails, and the account they come to.
subscriptions-row =
    { $n ->
        [one] { $n } email · { $account }
       *[other] { $n } email-e · { $account }
    }
# How many of a sender's emails were opened, under a bar.
subscriptions-never = Asnjëherë i hapur
subscriptions-some = { $opened } nga { $n }
subscriptions-not-counted = Ende pa u numëruar
subscriptions-keep = Mbaj
subscriptions-kept = U mbajt

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } dërgues i zgjedhur
       *[other] { $n } dërgues të zgjedhur
    }
subscriptions-ask = Të çabonoheni nga { $n } dërgues?
subscriptions-ask-now =
    { $n ->
        [one] { $n } kërkesë niset menjëherë.
       *[other] { $n } kërkesa nisen menjëherë.
    }
# Those that only take it on their website or by email.
subscriptions-ask-hand =
    { $n ->
        [one] { $n } mbetet ta përfundoni me dorë.
       *[other] { $n } mbeten t’i përfundoni me dorë.
    }
subscriptions-archive =
    { $n ->
        [one] Arkivo edhe { $n } bisedë të tij në kutinë hyrëse
       *[other] Arkivo edhe { $n } bisedat e tyre në kutinë hyrëse
    }
# How many senders have answered, of all those asked.
subscriptions-answers = { $n } përgjigje nga { $all }

## What came of it, beside a sender

subscriptions-sent = Kërkesa u dërgua
subscriptions-accepted = Kërkesa u pranua
subscriptions-done-by-hand = U krye me dorë
subscriptions-watch = Një dërgues që ju shkruan ende pas tri ditësh kthehet në krye.

## To finish by hand: why, and the buttons

subscriptions-why-page = E pranon vetëm në faqen e tij
subscriptions-why-email = E pranon vetëm me email
subscriptions-why-refused = Refuzoi kërkesën automatike
subscriptions-why-unreached = Nimbra nuk e kontaktoi dot
subscriptions-why-unsure = Nimbra u mbyll para përgjigjes
subscriptions-why-still-writes = Ju shkruan ende pas çabonimit
subscriptions-opened-page = E hapët faqen. U krye?
subscriptions-opened-email = E përgatitët email-in. U dërgua?
subscriptions-open-page = Hap faqen
subscriptions-reopen-page = Hape përsëri
subscriptions-prepare-email = Përgatit email-in
subscriptions-again = Provo përsëri
subscriptions-done = U krye
subscriptions-stay = Qëndro i abonuar te { $name }

## Once all have answered, when the page is closed

subscriptions-left-many =
    { $n ->
        [one] { $n } dërgues e pranoi kërkesën tuaj.
       *[other] { $n } dërgues e pranuan kërkesën tuaj.
    }
subscriptions-not-left-many =
    { $n ->
        [one] { $n } dërgues mbetet për t’u përfunduar me dorë, te Abonimet.
       *[other] { $n } dërgues mbeten për t’u përfunduar me dorë, te Abonimet.
    }
