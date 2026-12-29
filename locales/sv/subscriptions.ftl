# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Prenumerationer
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Hantera prenumerationer
subscriptions-reading = Går igenom din e-post…
subscriptions-none = Inga nyhetsbrev i den e-post som sparats på den här datorn.
subscriptions-counted-since = Räknar det du öppnar i Nimbra på den här datorn sedan { $date }. Ett mejl som markerats som läst utan att öppnas räknas inte.

## The page's parts

subscriptions-by-hand = Att slutföra för hand
subscriptions-waiting = Pågår
subscriptions-left = Avslutade
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } av { $n }
subscriptions-still = Prenumererar fortfarande
subscriptions-left-before = Avslutade tidigare
subscriptions-senders = { $n } avsändare

## The senders, to tick

subscriptions-pick = Bocka för dem du vill lämna.
subscriptions-picked = { $n } markerade
subscriptions-pick-none = Avmarkera alla
# A button: ticks every sender with no email opened in Nimbra on this computer.
subscriptions-pick-unopened =
    { $n ->
        [one] Bocka för den { $n } som inte öppnats här
       *[other] Bocka för de { $n } som inte öppnats här
    }
# Under a sender's name: how many emails, and the account they come to.
subscriptions-row = { $n } mejl · { $account }
# How many of a sender's emails were opened, under a bar.
subscriptions-never = Aldrig öppnat
subscriptions-some = { $opened } av { $n }
subscriptions-not-counted = Inte räknat än
subscriptions-keep = Behåll
subscriptions-kept = Behållen

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } avsändare vald
       *[other] { $n } avsändare valda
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
