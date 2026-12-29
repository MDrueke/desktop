# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Prenumerationer
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Hantera prenumerationer
subscriptions-reading = Går igenom din e-post…
subscriptions-none = Inga nyhetsbrev i den e-post som sparats på den här datorn.

## The page's parts

subscriptions-by-hand = Att slutföra för hand
subscriptions-waiting = Pågår
subscriptions-left = Avslutade
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } av { $n }
subscriptions-left-before = Avslutade tidigare
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = Aldrig öppnade
subscriptions-part-others = Övriga
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = Brevlåda som visas

## The senders, to tick

subscriptions-picked = { $n } markerade
subscriptions-pick-none = Avmarkera alla
# Beside a sender: how many emails it sent, how many of them were opened, or how many were
# already read when Nimbra began to count.
subscriptions-emails = { $n } mejl
subscriptions-opened = { $opened } av { $n } öppnade
subscriptions-marked-read = { $read } av { $n } markerade som lästa
subscriptions-keep = Behåll
subscriptions-kept = Behållen

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } avsändare vald
       *[other] { $n } avsändare valda
    }
# Under the one above: how many of them write to a mailbox ("2 in Work"), or to how many
# mailboxes.
subscriptions-in = { $n } i { $account }
subscriptions-in-mailboxes =
    { $n ->
        [one] i { $n } brevlåda
       *[other] i { $n } brevlådor
    }
subscriptions-ask = Avsluta prenumerationen hos { $n } avsändare?
subscriptions-ask-now =
    { $n ->
        [one] { $n } begäran skickas direkt.
       *[other] { $n } begäranden skickas direkt.
    }
# Those that only take it on their website or by email.
subscriptions-ask-hand = { $n } får du slutföra för hand.
subscriptions-archive =
    { $n ->
        [one] Arkivera även { $n } konversation med dem i inkorgen
       *[other] Arkivera även deras { $n } konversationer i inkorgen
    }
# How many senders have answered, of all those asked.
subscriptions-answers = { $n } svar av { $all }

## What came of it, beside a sender

subscriptions-sent = Begäran skickad
subscriptions-accepted = Begäran godkänd
subscriptions-done-by-hand = Gjort för hand
subscriptions-watch = En avsändare som fortfarande skriver till dig efter tre dagar hamnar överst igen.

## To finish by hand: why, and the buttons

subscriptions-why-page = Går bara på webbplatsen
subscriptions-why-email = Går bara via e-post
subscriptions-why-refused = Avvisade den automatiska begäran
subscriptions-why-unreached = Nimbra kunde inte nå den
subscriptions-why-unsure = Nimbra stängdes före svaret
subscriptions-why-still-writes = Skriver fortfarande till dig efter avslutet
subscriptions-opened-page = Du öppnade sidan. Är det klart?
subscriptions-opened-email = Du förberedde mejlet. Är det skickat?
subscriptions-open-page = Öppna sidan
subscriptions-reopen-page = Öppna igen
subscriptions-prepare-email = Förbered mejlet
subscriptions-again = Försök igen
subscriptions-done = Det är klart
subscriptions-stay = Fortsätt prenumerera på { $name }

## Once all have answered, when the page is closed

subscriptions-left-many = { $n } avsändare godkände din begäran.
subscriptions-not-left-many = { $n } avsändare återstår att slutföra för hand, i Prenumerationer.
