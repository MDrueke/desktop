# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Нет подключения к сети. Nimbra наверстает, когда связь вернётся.
errors-no-answer = { $host } слишком долго не отвечает. Повторите чуть позже.
errors-signed-out = Срок входа истёк
errors-rate-limited = Gmail сейчас занят (слишком много запросов). Повторите через минуту.
errors-busy = Почтовый сервер сейчас занят. Повторите чуть позже.
errors-other-mailbox = Пока нельзя перемещать письма между общим почтовым ящиком и другим ящиком.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = У этого письма нет Message-ID, поэтому его нельзя поместить в другой аккаунт.
errors-not-kept = Сервер принял это письмо, но в этой папке его нет.
errors-all-mail-hidden = Gmail не может убрать письма из ящика, пока «Вся почта» скрыта от IMAP. В настройках Gmail, в разделе «Ярлыки», включите «Показывать в IMAP» для «Вся почта».
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft не дал открыть { $address }. Проверьте, что у вас есть полный доступ к нему и что для него включён IMAP (администратор может проверить и то, и другое). Новое разрешение может начать работать только через час.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Это не адрес электронной почты.
errors-shared-mailbox-own-address = Это собственный адрес этого аккаунта. Добавьте ящик, к которому ему дан доступ.
errors-shared-mailbox-already-there = Этот общий почтовый ящик уже добавлен.
errors-shared-mailbox-not-microsoft = Открыть общий почтовый ящик так может только аккаунт Microsoft.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Аккаунт может открыть не больше { $most } общих почтовых ящиков.
errors-shared-mailbox-no-id = Nimbra не удалось его добавить. Попробуйте ещё раз.
errors-may-have-arrived = Ответ от Gmail не пришёл. Проверьте подключение.
errors-too-large = Эта цепочка слишком велика, чтобы открыть её в Nimbra.
errors-draft-gone = Этого черновика больше нет в Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] Для iCloud здесь нужен пароль для приложения, а не пароль от аккаунта Apple.
       *[other] Для { $name } здесь нужен пароль приложения, а не пароль самого аккаунта.
    }
errors-auth-failed = Сервер не принял имя пользователя или пароль.
errors-smtp-turned-off = Войдите в Microsoft ещё раз, чтобы отправлять почту этого аккаунта: его организация отключила отправку через SMTP.
errors-needs-full-access = Для удаления навсегда нужно ещё одно разрешение от Google.
errors-needs-consent = Войдите в Microsoft ещё раз, чтобы показать фото аккаунта.
errors-alias-not-an-address = Это не адрес электронной почты.
errors-alias-own-address = Это собственный адрес аккаунта.
errors-alias-already-there = Этот адрес уже добавлен.
# A background request stopped because what started it was paused.
errors-held = фоновый запрос уступил очередь
