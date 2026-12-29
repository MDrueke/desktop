# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Підписки
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Керувати підписками
subscriptions-reading = Переглядаємо вашу пошту…
subscriptions-none = У пошті, збереженій на цьому комп’ютері, немає розсилок.

## The page's parts

subscriptions-by-hand = Завершити вручну
subscriptions-waiting = Виконується
subscriptions-left = Вас відписано
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } з { $n }
subscriptions-left-before = Відписано раніше
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = Жодного разу не відкриті
subscriptions-part-others = Інші
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = Показана скринька

## The senders, to tick

subscriptions-picked = Вибрано: { $n }
subscriptions-pick-none = Зняти всі позначки
# Beside a sender: how many emails it sent, how many of them were opened, or how many were
# already read when Nimbra began to count.
subscriptions-emails =
    { $n ->
        [one] { $n } лист
        [few] { $n } листи
        [many] { $n } листів
       *[other] { $n } листа
    }
subscriptions-opened = Відкрито { $opened } з { $n }
subscriptions-marked-read = Позначено прочитаними: { $read } з { $n }
subscriptions-keep = Залишити
subscriptions-kept = Залишено

## The bar at the bottom

subscriptions-picked-senders = Вибрано відправників: { $n }
# Under the one above: how many of them write to a mailbox ("2 in Work"), or to how many
# mailboxes.
subscriptions-in = { $account }: { $n }
subscriptions-in-mailboxes =
    { $n ->
        [one] в { $n } скриньці
        [few] у { $n } скриньках
        [many] у { $n } скриньках
       *[other] у { $n } скриньках
    }
subscriptions-ask = Відписатися? Відправників: { $n }
subscriptions-ask-now = Запитів піде одразу: { $n }.
# Those that only take it on their website or by email.
subscriptions-ask-hand = Завершити вручну: { $n }.
subscriptions-archive = Також архівувати їхні розмови у вхідних ({ $n })
# How many senders have answered, of all those asked.
subscriptions-answers = Відповіді: { $n } з { $all }

## What came of it, beside a sender

subscriptions-sent = Запит надіслано
subscriptions-accepted = Запит прийнято
subscriptions-done-by-hand = Зроблено вручну
subscriptions-watch = Відправник, який пише вам і через три дні, знову з’явиться вгорі.

## To finish by hand: why, and the buttons

subscriptions-why-page = Відписка лише на сайті
subscriptions-why-email = Відписка лише поштою
subscriptions-why-refused = Автоматичний запит відхилено
subscriptions-why-unreached = Nimbra не вдалося зв’язатися
subscriptions-why-unsure = Nimbra закрилася до відповіді
subscriptions-why-still-writes = Досі пише вам після відписки
subscriptions-opened-page = Ви відкрили сторінку. Готово?
subscriptions-opened-email = Ви підготували лист. Його надіслано?
subscriptions-open-page = Відкрити сторінку
subscriptions-reopen-page = Відкрити знову
subscriptions-prepare-email = Підготувати лист
subscriptions-again = Спробувати ще раз
subscriptions-done = Готово
subscriptions-stay = Залишити підписку: { $name }

## Once all have answered, when the page is closed

subscriptions-left-many = Відправників, які прийняли ваш запит: { $n }.
subscriptions-not-left-many = Залишилося завершити вручну в розділі «Підписки»: { $n }.
