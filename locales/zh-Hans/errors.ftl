# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = 你已离线。连接恢复后，Nimbra 会自动同步。
errors-no-answer = { $host } 响应时间过长。请稍后再试。
errors-signed-out = 你的登录已过期
errors-rate-limited = Gmail 目前繁忙（请求过多）。请过一分钟再试。
errors-busy = 邮件服务器繁忙。请稍后再试。
errors-other-mailbox = 暂时还不能在共享邮箱和其他邮箱之间移动邮件。
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = 此邮件没有 Message-ID，因此无法放入另一个账户。
errors-not-kept = 服务器接受了此邮件，但它不在该文件夹中。
errors-all-mail-hidden = 在 IMAP 中隐藏“所有邮件”时，Gmail 无法将邮件移出邮箱。请在 Gmail 设置的“标签”中，为“所有邮件”开启“在 IMAP 中显示”。
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft 不允许你打开 { $address }。请检查你是否拥有它的完全访问权限，以及是否为它开启了 IMAP（你的管理员可以检查这两项）。新权限最多可能需要一小时才会生效。
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = 这不是电子邮件地址。
errors-shared-mailbox-own-address = 这是此账户本身的地址。请添加与它共享的邮箱。
errors-shared-mailbox-already-there = 该共享邮箱已存在。
errors-shared-mailbox-not-microsoft = 只有 Microsoft 账户能以这种方式打开共享邮箱。
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = 一个账户最多可以打开 { $most } 个共享邮箱。
errors-shared-mailbox-no-id = Nimbra 无法添加它。请重试。
errors-may-have-arrived = 未收到 Gmail 的回应。请检查你的网络连接。
errors-too-large = 此对话过大，无法在 Nimbra 中打开。
errors-draft-gone = 该草稿已不在 Gmail 中。
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] 此处 iCloud 需要 App 专用密码，而不是你的 Apple 账户密码。
       *[other] 此处 { $name } 需要 App 密码，而不是账户本身的密码。
    }
errors-auth-failed = 服务器不接受此用户名或密码。
errors-smtp-turned-off = 请重新登录 Microsoft 以发送此账户的邮件：其组织已关闭通过 SMTP 发送。
errors-needs-full-access = 永久删除还需要 Google 授予一项权限。
errors-needs-consent = 请重新登录 Microsoft 以显示账户的照片。
errors-alias-not-an-address = 这不是一个电子邮件地址。
errors-alias-own-address = 这是账户本身的地址。
errors-alias-already-there = 该地址已存在。
# A background request stopped because what started it was paused.
errors-held = 后台请求已让步
