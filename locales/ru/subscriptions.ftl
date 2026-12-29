# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Подписки
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Управлять подписками
subscriptions-reading = Просматриваем вашу почту…
subscriptions-none = В почте, сохранённой на этом компьютере, нет рассылок.

## The page's parts

subscriptions-by-hand = Завершить вручную
subscriptions-waiting = Выполняется
subscriptions-left = Вы отписаны
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } из { $n }
subscriptions-left-before = Отписаны ранее
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = Ни разу не открыты
subscriptions-part-others = Остальные
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = Показанный ящик

## The senders, to tick

subscriptions-picked = Выбрано: { $n }
subscriptions-pick-none = Снять все отметки
# Beside a sender: how many emails it sent, how many of them were opened, or how many were
# already read when Nimbra began to count.
subscriptions-emails =
    { $n ->
        [one] { $n } письмо
        [few] { $n } письма
        [many] { $n } писем
       *[other] { $n } письма
    }
subscriptions-opened = Открыто { $opened } из { $n }
subscriptions-marked-read = Отмечено прочитанными: { $read } из { $n }
subscriptions-keep = Оставить
subscriptions-kept = Оставлено

## The bar at the bottom

subscriptions-picked-senders = Выбрано отправителей: { $n }
# Under the one above: how many of them write to a mailbox ("2 in Work"), or to how many
# mailboxes.
subscriptions-in = { $account }: { $n }
subscriptions-in-mailboxes =
    { $n ->
        [one] в { $n } ящике
        [few] в { $n } ящиках
        [many] в { $n } ящиках
       *[other] в { $n } ящиках
    }
subscriptions-ask = Отписаться? Отправителей: { $n }
subscriptions-ask-now = Запросов уйдёт сразу: { $n }.
# Those that only take it on their website or by email.
subscriptions-ask-hand = Завершить вручную: { $n }.
subscriptions-archive = Также архивировать их цепочки во входящих ({ $n })
# How many senders have answered, of all those asked.
subscriptions-answers = Ответы: { $n } из { $all }

## What came of it, beside a sender

subscriptions-sent = Запрос отправлен
subscriptions-accepted = Запрос принят
subscriptions-done-by-hand = Сделано вручную
subscriptions-watch = Отправитель, который пишет вам и через три дня, снова появится наверху.

## To finish by hand: why, and the buttons

subscriptions-why-page = Отписка только на сайте
subscriptions-why-email = Отписка только по почте
subscriptions-why-refused = Автоматический запрос отклонён
subscriptions-why-unreached = Nimbra не удалось связаться
subscriptions-why-unsure = Nimbra закрылась до ответа
subscriptions-why-still-writes = Всё ещё пишет вам после отписки
subscriptions-opened-page = Вы открыли страницу. Готово?
subscriptions-opened-email = Вы подготовили письмо. Оно отправлено?
subscriptions-open-page = Открыть страницу
subscriptions-reopen-page = Открыть снова
subscriptions-prepare-email = Подготовить письмо
subscriptions-again = Повторить
subscriptions-done = Готово
subscriptions-stay = Остаться подписанным: { $name }

## Once all have answered, when the page is closed

subscriptions-left-many = Отправителей, принявших ваш запрос: { $n }.
subscriptions-not-left-many = Осталось завершить вручную в разделе «Подписки»: { $n }.
