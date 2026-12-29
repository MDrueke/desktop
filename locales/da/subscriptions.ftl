# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Abonnementer
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Administrer abonnementer
subscriptions-reading = Ser din mail igennem…
subscriptions-none = Ingen nyhedsbreve i den mail, der er gemt på denne computer.

## The page's parts

subscriptions-by-hand = Skal gøres færdig i hånden
subscriptions-waiting = I gang
subscriptions-left = Afmeldt
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } af { $n }
subscriptions-left-before = Afmeldt tidligere
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = Aldrig åbnet
subscriptions-part-others = Andre
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = Vist postkasse

## The senders, to tick

subscriptions-picked = { $n } valgt
subscriptions-pick-none = Fjern alle flueben
# Beside a sender: how many emails it sent, how many of them were opened, or how many were
# already read when Nimbra began to count.
subscriptions-emails =
    { $n ->
        [one] { $n } mail
       *[other] { $n } mails
    }
subscriptions-opened = { $opened } af { $n } åbnet
subscriptions-marked-read = { $read } af { $n } markeret som læst
subscriptions-keep = Behold
subscriptions-kept = Beholdt

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } afsender valgt
       *[other] { $n } afsendere valgt
    }
# Under the one above: how many of them write to a mailbox ("2 in Work"), or to how many
# mailboxes.
subscriptions-in = { $n } i { $account }
subscriptions-in-mailboxes =
    { $n ->
        [one] i { $n } postkasse
       *[other] i { $n } postkasser
    }
subscriptions-ask =
    { $n ->
        [one] Afmeld { $n } afsender?
       *[other] Afmeld { $n } afsendere?
    }
subscriptions-ask-now =
    { $n ->
        [one] { $n } anmodning sendes med det samme.
       *[other] { $n } anmodninger sendes med det samme.
    }
# Those that only take it on their website or by email.
subscriptions-ask-hand =
    { $n ->
        [one] { $n } skal du selv gøre færdig.
       *[other] { $n } skal du selv gøre færdige.
    }
subscriptions-archive =
    { $n ->
        [one] Arkivér også { $n } samtale med dem i din indbakke
       *[other] Arkivér også { $n } samtaler med dem i din indbakke
    }
# How many senders have answered, of all those asked.
subscriptions-answers = { $n } svar af { $all }

## What came of it, beside a sender

subscriptions-sent = Anmodning sendt
subscriptions-accepted = Anmodning accepteret
subscriptions-done-by-hand = Gjort i hånden
subscriptions-watch = En afsender, der stadig skriver til dig efter tre dage, kommer op øverst igen.

## To finish by hand: why, and the buttons

subscriptions-why-page = Kan kun afmeldes på webstedet
subscriptions-why-email = Kan kun afmeldes via mail
subscriptions-why-refused = Afviste den automatiske anmodning
subscriptions-why-unreached = Nimbra kunne ikke få forbindelse
subscriptions-why-unsure = Nimbra blev lukket før svaret
subscriptions-why-still-writes = Skriver stadig til dig efter afmeldingen
subscriptions-opened-page = Du har åbnet siden. Er det gjort?
subscriptions-opened-email = Du har gjort mailen klar. Er den sendt?
subscriptions-open-page = Åbn siden
subscriptions-reopen-page = Åbn igen
subscriptions-prepare-email = Gør mailen klar
subscriptions-again = Prøv igen
subscriptions-done = Det er gjort
subscriptions-stay = Bliv ved med at være tilmeldt { $name }

## Once all have answered, when the page is closed

subscriptions-left-many =
    { $n ->
        [one] { $n } afsender accepterede din afmelding.
       *[other] { $n } afsendere accepterede din afmelding.
    }
subscriptions-not-left-many =
    { $n ->
        [one] { $n } afsender mangler at blive gjort færdig i hånden, under Abonnementer.
       *[other] { $n } afsendere mangler at blive gjort færdige i hånden, under Abonnementer.
    }
