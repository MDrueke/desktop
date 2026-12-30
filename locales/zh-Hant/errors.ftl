# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = 你目前離線。連線恢復後，Nimbra 會自動同步。
errors-no-answer = { $host } 回應時間過長。請稍後再試一次。
errors-signed-out = 你的登入已過期
errors-rate-limited = Gmail 目前忙碌中（請求過多）。請過一分鐘再試一次。
errors-busy = 郵件伺服器忙碌中。請稍後再試一次。
errors-other-mailbox = 目前還無法在共用信箱與其他信箱之間移動郵件。
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = 此郵件沒有 Message-ID，因此無法放入另一個帳號。
errors-not-kept = 伺服器接受了此郵件，但它不在該資料夾中。
errors-all-mail-hidden = 在 IMAP 中隱藏「所有郵件」時，Gmail 無法將郵件移出信箱。請在 Gmail 設定的「標籤」中，為「所有郵件」開啟「在 IMAP 中顯示」。
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft 不允許你開啟 { $address }。請確認你擁有它的完整存取權，且已為它開啟 IMAP（你的管理員可以確認這兩項）。新的權限最多可能需要一小時才會生效。
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = 這不是電子郵件地址。
errors-shared-mailbox-own-address = 這是此帳號本身的地址。請加入與它共用的信箱。
errors-shared-mailbox-already-there = 此共用信箱已存在。
errors-shared-mailbox-not-microsoft = 只有 Microsoft 帳號能以這種方式開啟共用信箱。
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = 一個帳號最多可以開啟 { $most } 個共用信箱。
errors-shared-mailbox-no-id = Nimbra 無法加入它。請再試一次。
errors-may-have-arrived = 沒有收到 Gmail 的回應。請檢查你的連線。
errors-too-large = 此對話過大，無法在 Nimbra 中開啟。
errors-draft-gone = 該草稿已不在 Gmail 中。
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud 在此需要 App 專用密碼，而不是你的 Apple 帳號密碼。
       *[other] { $name } 在此需要應用程式密碼，而不是帳號本身的密碼。
    }
errors-auth-failed = 伺服器不接受此使用者名稱或密碼。
errors-smtp-turned-off = 請再次登入 Microsoft 以寄送此帳號的郵件：其組織已關閉透過 SMTP 寄送。
errors-needs-full-access = 永久刪除需要 Google 再授予一項權限。
errors-needs-consent = 請再次登入 Microsoft 以顯示帳號的照片。
errors-alias-not-an-address = 這不是電子郵件地址。
errors-alias-own-address = 這是帳號本身的地址。
errors-alias-already-there = 此地址已存在。
# A background request stopped because what started it was paused.
errors-held = 背景請求已讓出
