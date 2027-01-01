# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = オフラインです。接続が戻るとNimbraが同期します。
errors-no-answer = { $host } の応答に時間がかかりすぎました。しばらくしてからもう一度お試しください。
errors-signed-out = サインインの有効期限が切れました
errors-rate-limited = Gmailが混み合っています（リクエストが多すぎます）。1分後にもう一度お試しください。
errors-busy = メールサーバーが混み合っています。しばらくしてからもう一度お試しください。
errors-other-mailbox = 共有メールボックスと他のメールボックスの間では、まだメールを移動できません。
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = このメッセージにはMessage-IDがないため、別のアカウントに入れられません。
errors-not-kept = サーバーはこのメッセージを受け取りましたが、そのフォルダにはありません。
errors-all-mail-hidden = 「すべてのメール」が IMAP で非表示のあいだ、Gmail はメールボックスからメールを外せません。Gmail の設定の［ラベル］で、「すべてのメール」の［IMAP で表示する］をオンにしてください。
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft は { $address } を開くことを許可しませんでした。そのメールボックスへのフル アクセス権があり、IMAP が有効になっていることを確認してください (どちらも管理者が確認できます)。新しいアクセス許可が機能するまで最大 1 時間かかることがあります。
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = それはメールアドレスではありません。
errors-shared-mailbox-own-address = それはこのアカウント自体のアドレスです。このアカウントと共有されているメールボックスを追加してください。
errors-shared-mailbox-already-there = その共有メールボックスはすでにあります。
errors-shared-mailbox-not-microsoft = この方法で共有メールボックスを開けるのは Microsoft アカウントだけです。
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = 1 つのアカウントで開ける共有メールボックスは最大 { $most } 個です。
errors-shared-mailbox-no-id = Nimbra は追加できませんでした。もう一度お試しください。
errors-may-have-arrived = Gmailからの応答が届きませんでした。接続を確認してください。
errors-too-large = この会話は大きすぎるため、Nimbraで開けません。
errors-draft-gone = その下書きはGmailにもうありません。
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloudでは、Apple Accountのパスワードではなく、App用パスワードが必要です。
       *[other] { $name }では、アカウント自体のパスワードではなく、アプリパスワードが必要です。
    }
errors-auth-failed = サーバーがユーザ名またはパスワードを受け付けませんでした。
errors-smtp-turned-off = このアカウントのメールを送信するには、Microsoftにもう一度サインインしてください。組織がSMTPでの送信をオフにしています。
errors-needs-full-access = 完全に削除するには、Googleの追加の許可が必要です。
errors-needs-consent = アカウントの写真を表示するには、Microsoftにもう一度サインインしてください。
errors-alias-not-an-address = メールアドレスではありません。
errors-alias-own-address = それはアカウント自体のアドレスです。
errors-alias-already-there = そのアドレスはすでにあります。
# A background request stopped because what started it was paused.
errors-held = バックグラウンドのリクエストが中断されました
