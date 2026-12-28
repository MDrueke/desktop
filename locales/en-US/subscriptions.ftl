# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Subscriptions
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Manage subscriptions
subscriptions-reading = Looking through your mail…
subscriptions-none = No newsletters in the mail kept on this computer.
subscriptions-counted-since = Counts what you open in Nimbra on this computer, since { $date }. An email marked read without being opened doesn’t count.

## The page's parts

subscriptions-by-hand = To finish by hand
subscriptions-waiting = In progress
subscriptions-left = Unsubscribed
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } of { $n }
subscriptions-still = Still subscribed
subscriptions-left-before = Unsubscribed earlier
subscriptions-senders =
    { $n ->
        [one] { $n } sender
       *[other] { $n } senders
    }

## The senders, to tick

subscriptions-pick = Tick the ones you want to leave.
subscriptions-picked =
    { $n ->
        [one] { $n } selected
       *[other] { $n } selected
    }
subscriptions-pick-none = Untick all
# A button: ticks every sender with no email opened in Nimbra on this computer.
subscriptions-pick-unopened =
    { $n ->
        [one] Tick the { $n } not opened here
       *[other] Tick the { $n } not opened here
    }
# Under a sender's name: how many emails, and the account they come to.
subscriptions-row =
    { $n ->
        [one] { $n } email · { $account }
       *[other] { $n } emails · { $account }
    }
# How many of a sender's emails were opened, under a bar.
subscriptions-never = Never opened
subscriptions-some = { $opened } of { $n }
subscriptions-not-counted = Not counted yet
subscriptions-keep = Keep
subscriptions-kept = Kept

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } sender selected
       *[other] { $n } senders selected
    }
subscriptions-ask =
    { $n ->
        [one] Unsubscribe from { $n } sender?
       *[other] Unsubscribe from { $n } senders?
    }
subscriptions-ask-now =
    { $n ->
        [one] { $n } request goes out right away.
       *[other] { $n } requests go out right away.
    }
# Those that only take it on their website or by email.
subscriptions-ask-hand =
    { $n ->
        [one] { $n } is for you to finish by hand.
       *[other] { $n } are for you to finish by hand.
    }
subscriptions-archive =
    { $n ->
        [one] Also archive their { $n } conversation in your inbox
       *[other] Also archive their { $n } conversations in your inbox
    }
# How many senders have answered, of all those asked.
subscriptions-answers =
    { $n ->
        [one] { $n } answer of { $all }
       *[other] { $n } answers of { $all }
    }

## What came of it, beside a sender

subscriptions-sent = Request sent
subscriptions-accepted = Request accepted
subscriptions-done-by-hand = Done by hand
subscriptions-watch = A sender that still writes to you after three days comes back to the top.

## To finish by hand: why, and the buttons

subscriptions-why-page = Only takes it on its website
subscriptions-why-email = Only takes it by email
subscriptions-why-refused = Refused the automatic request
subscriptions-why-unreached = Nimbra couldn’t reach it
subscriptions-why-unsure = Nimbra closed before it answered
subscriptions-why-still-writes = Still writes to you after you unsubscribed
subscriptions-opened-page = You opened its page. Is it done?
subscriptions-opened-email = You prepared the email. Is it sent?
subscriptions-open-page = Open its page
subscriptions-reopen-page = Open again
subscriptions-prepare-email = Prepare the email
subscriptions-again = Try again
subscriptions-done = It’s done
subscriptions-stay = Stay subscribed to { $name }

## Once all have answered, when the page is closed

subscriptions-left-many =
    { $n ->
        [one] { $n } sender accepted your request to unsubscribe.
       *[other] { $n } senders accepted your request to unsubscribe.
    }
subscriptions-not-left-many =
    { $n ->
        [one] { $n } sender is left to finish by hand, in Subscriptions.
       *[other] { $n } senders are left to finish by hand, in Subscriptions.
    }
