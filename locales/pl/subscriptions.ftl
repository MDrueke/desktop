# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Subskrypcje
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Zarządzaj subskrypcjami
subscriptions-reading = Przeglądanie twojej poczty…
subscriptions-none = Brak newsletterów w poczcie przechowywanej na tym komputerze.

## The page's parts

subscriptions-by-hand = Do dokończenia ręcznie
subscriptions-waiting = W toku
subscriptions-left = Wypisano
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } z { $n }
subscriptions-left-before = Wypisano wcześniej
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = Nigdy nieotwarte
subscriptions-part-others = Pozostałe
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = Wyświetlana skrzynka

## The senders, to tick

subscriptions-picked = Zaznaczono: { $n }
subscriptions-pick-none = Odznacz wszystko
# Beside a sender: how many emails it sent, how many of them were opened, or how many were
# already read when Nimbra began to count.
subscriptions-emails =
    { $n ->
        [one] { $n } e-mail
        [few] { $n } e-maile
        [many] { $n } e-maili
       *[other] { $n } e-maila
    }
subscriptions-opened = Otwarte: { $opened } z { $n }
subscriptions-marked-read = Oznaczone jako przeczytane: { $read } z { $n }
subscriptions-keep = Zachowaj
subscriptions-kept = Zachowano

## The bar at the bottom

subscriptions-picked-senders = Zaznaczeni nadawcy: { $n }
# Under the one above: how many of them write to a mailbox ("2 in Work"), or to how many
# mailboxes.
subscriptions-in = { $account }: { $n }
subscriptions-in-mailboxes =
    { $n ->
        [one] w { $n } skrzynce
        [few] w { $n } skrzynkach
        [many] w { $n } skrzynkach
       *[other] w { $n } skrzynkach
    }
subscriptions-ask = Wypisać się? Nadawcy: { $n }
subscriptions-ask-now = Prośby wysyłane od razu: { $n }.
# Those that only take it on their website or by email.
subscriptions-ask-hand = Do dokończenia ręcznie: { $n }.
subscriptions-archive = Zarchiwizuj też ich wątki w Odebranych ({ $n })
# How many senders have answered, of all those asked.
subscriptions-answers = Odpowiedzi: { $n } z { $all }

## What came of it, beside a sender

subscriptions-sent = Prośba wysłana
subscriptions-accepted = Prośba przyjęta
subscriptions-done-by-hand = Zrobione ręcznie
subscriptions-watch = Nadawca, który po trzech dniach nadal do ciebie pisze, wraca na górę.

## To finish by hand: why, and the buttons

subscriptions-why-page = Możliwe tylko na stronie internetowej
subscriptions-why-email = Możliwe tylko e-mailem
subscriptions-why-refused = Odrzucono automatyczną prośbę
subscriptions-why-unreached = Nimbra nie może się połączyć
subscriptions-why-unsure = Nimbra została zamknięta przed odpowiedzią
subscriptions-why-still-writes = Nadal do ciebie pisze po wypisaniu
subscriptions-opened-page = Strona została otwarta. Gotowe?
subscriptions-opened-email = E-mail jest przygotowany. Wysłany?
subscriptions-open-page = Otwórz stronę
subscriptions-reopen-page = Otwórz ponownie
subscriptions-prepare-email = Przygotuj e-mail
subscriptions-again = Spróbuj ponownie
subscriptions-done = Gotowe
subscriptions-stay = Pozostań na liście: { $name }

## Once all have answered, when the page is closed

subscriptions-left-many = Nadawcy, którzy przyjęli twoją prośbę: { $n }.
subscriptions-not-left-many = Nadawcy do dokończenia ręcznie w Subskrypcjach: { $n }.
