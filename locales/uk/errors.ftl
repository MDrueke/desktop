# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Ви офлайн. Nimbra наздожене, щойно з’єднання відновиться.
errors-no-answer = { $host } надто довго не відповідає. Спробуйте ще раз трохи згодом.
errors-signed-out = Термін дії входу минув
errors-rate-limited = Gmail зараз зайнятий (забагато запитів). Спробуйте ще раз за хвилину.
errors-busy = Поштовий сервер зараз зайнятий. Спробуйте ще раз трохи згодом.
errors-other-mailbox = Поки що не можна переміщувати листи між спільною поштовою скринькою та іншою скринькою.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Цей лист не має Message-ID, тому його не можна помістити в інший обліковий запис.
errors-not-kept = Сервер прийняв цей лист, але в цій папці його немає.
errors-all-mail-hidden = Gmail не може прибрати листи зі скриньки, поки «Уся пошта» прихована від IMAP. У налаштуваннях Gmail, у розділі «Мітки», увімкніть «Показувати в IMAP» для «Уся пошта».
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft не дав відкрити { $address }. Перевірте, що у вас є повний доступ до неї і що для неї ввімкнено IMAP (адміністратор може перевірити і те, і те). Новий дозвіл може запрацювати лише за годину.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Це не адреса електронної пошти.
errors-shared-mailbox-own-address = Це власна адреса цього облікового запису. Додайте скриньку, до якої йому надано доступ.
errors-shared-mailbox-already-there = Ця спільна поштова скринька вже є.
errors-shared-mailbox-not-microsoft = Відкрити спільну поштову скриньку так може лише обліковий запис Microsoft.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Обліковий запис може відкрити не більше { $most } спільних поштових скриньок.
errors-shared-mailbox-no-id = Nimbra не вдалося її додати. Спробуйте ще раз.
errors-may-have-arrived = Відповідь від Gmail не надійшла. Перевірте з’єднання.
errors-too-large = Ця розмова завелика, щоб відкрити її в Nimbra.
errors-draft-gone = Цієї чернетки вже немає в Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] Тут iCloud потребує пароля для програми, а не пароля вашого облікового запису Apple.
       *[other] Тут { $name } потребує пароля застосунку, а не власного пароля облікового запису.
    }
errors-auth-failed = Сервер не прийняв ім’я користувача або пароль.
errors-smtp-turned-off = Увійдіть у Microsoft ще раз, щоб надсилати пошту цього облікового запису: його організація вимкнула надсилання через SMTP.
errors-needs-full-access = Для остаточного видалення потрібен ще один дозвіл від Google.
errors-needs-consent = Увійдіть у Microsoft ще раз, щоб показати фото облікового запису.
errors-alias-not-an-address = Це не адреса електронної пошти.
errors-alias-own-address = Це власна адреса облікового запису.
errors-alias-already-there = Ця адреса вже є.
# A background request stopped because what started it was paused.
errors-held = фоновий запит поступився місцем
