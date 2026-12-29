# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Odběry
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Spravovat odběry
subscriptions-reading = Procházím tvoji poštu…
subscriptions-none = V poště uložené v tomto počítači nejsou žádné zpravodaje.

## The page's parts

subscriptions-by-hand = K ručnímu dokončení
subscriptions-waiting = Probíhá
subscriptions-left = Odhlášeno
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } z { $n }
subscriptions-left-before = Odhlášeno dříve
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = Nikdy neotevřené
subscriptions-part-others = Ostatní
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = Zobrazená schránka

## The senders, to tick

subscriptions-picked = Vybráno: { $n }
subscriptions-pick-none = Zrušit zaškrtnutí
# Beside a sender: how many emails it sent, how many of them were opened, or how many were
# already read when Nimbra began to count.
subscriptions-emails =
    { $n ->
        [one] { $n } e-mail
        [few] { $n } e-maily
        [many] { $n } e-mailu
       *[other] { $n } e-mailů
    }
subscriptions-opened = Otevřeno { $opened } z { $n }
subscriptions-marked-read = Označeno jako přečtené: { $read } z { $n }
subscriptions-keep = Ponechat
subscriptions-kept = Ponecháno

## The bar at the bottom

subscriptions-picked-senders = Vybraní odesílatelé: { $n }
# Under the one above: how many of them write to a mailbox ("2 in Work"), or to how many
# mailboxes.
subscriptions-in = { $account }: { $n }
subscriptions-in-mailboxes =
    { $n ->
        [one] v { $n } schránce
        [few] ve { $n } schránkách
        [many] v { $n } schránky
       *[other] v { $n } schránkách
    }
subscriptions-ask = Odhlásit odběr? Odesílatelé: { $n }
subscriptions-ask-now = Žádosti odeslané hned: { $n }.
# Those that only take it on their website or by email.
subscriptions-ask-hand = K ručnímu dokončení: { $n }.
subscriptions-archive = Archivovat i jejich konverzace v doručené poště ({ $n })
# How many senders have answered, of all those asked.
subscriptions-answers = Odpovědi: { $n } z { $all }

## What came of it, beside a sender

subscriptions-sent = Žádost odeslána
subscriptions-accepted = Žádost přijata
subscriptions-done-by-hand = Hotovo ručně
subscriptions-watch = Odesílatel, který ti po třech dnech stále píše, se vrátí nahoru.

## To finish by hand: why, and the buttons

subscriptions-why-page = Jde to jen na jeho webu
subscriptions-why-email = Jde to jen e-mailem
subscriptions-why-refused = Automatickou žádost odmítl
subscriptions-why-unreached = Nimbra se s ním nespojila
subscriptions-why-unsure = Nimbra se zavřela před odpovědí
subscriptions-why-still-writes = Po odhlášení ti stále píše
subscriptions-opened-page = Stránka je otevřená. Je to hotové?
subscriptions-opened-email = E-mail je připravený. Je odeslaný?
subscriptions-open-page = Otevřít stránku
subscriptions-reopen-page = Otevřít znovu
subscriptions-prepare-email = Připravit e-mail
subscriptions-again = Zkusit znovu
subscriptions-done = Hotovo
subscriptions-stay = Dál odebírat: { $name }

## Once all have answered, when the page is closed

subscriptions-left-many = Odesílatelé, kteří přijali tvoji žádost: { $n }.
subscriptions-not-left-many = Odesílatelé k ručnímu dokončení v Odběrech: { $n }.
