# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = 購読
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = 購読を管理
subscriptions-reading = メールを確認しています…
subscriptions-none = このコンピュータに保存されたメールにニュースレターはありません。

## The page's parts

subscriptions-by-hand = 手動で完了
subscriptions-waiting = 進行中
subscriptions-left = 登録解除済み
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $n }件中{ $left }件
subscriptions-left-before = 以前に登録解除済み
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = 一度も開いていない
subscriptions-part-others = その他
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = 表示中のメールボックス

## The senders, to tick

subscriptions-picked = { $n }件を選択中
subscriptions-pick-none = すべての選択を解除
# Beside a sender: how many emails it sent, how many of them were opened, or how many were
# already read when Nimbra began to count.
subscriptions-emails = { $n } 通
subscriptions-opened = { $n } 通中 { $opened } 通を開封
subscriptions-marked-read = { $n } 通中 { $read } 通が既読
subscriptions-keep = 残す
subscriptions-kept = 残しました

## The bar at the bottom

subscriptions-picked-senders = 送信者{ $n }件を選択中
# Under the one above: how many of them write to a mailbox ("2 in Work"), or to how many
# mailboxes.
subscriptions-in = { $account }: { $n }
subscriptions-in-mailboxes = { $n } 個のメールボックス
subscriptions-ask = { $n }件の送信者の登録を解除しますか？
subscriptions-ask-now = { $n }件はすぐに依頼を送信します。
# Those that only take it on their website or by email.
subscriptions-ask-hand = { $n }件は手動で完了する必要があります。
subscriptions-archive = 受信ボックスにある会話{ $n }件もアーカイブ
# How many senders have answered, of all those asked.
subscriptions-answers = { $all }件中{ $n }件の回答

## What came of it, beside a sender

subscriptions-sent = 依頼を送信しました
subscriptions-accepted = 依頼が受け付けられました
subscriptions-done-by-hand = 手動で完了しました
subscriptions-watch = 3日後もメールを送ってくる送信者は、もう一度上に表示されます。

## To finish by hand: why, and the buttons

subscriptions-why-page = Webサイトでのみ解除できます
subscriptions-why-email = メールでのみ解除できます
subscriptions-why-refused = 自動の依頼が拒否されました
subscriptions-why-unreached = Nimbraが接続できませんでした
subscriptions-why-unsure = 回答の前にNimbraが終了しました
subscriptions-why-still-writes = 登録解除後もメールが届いています
subscriptions-opened-page = ページを開きました。完了しましたか？
subscriptions-opened-email = メールを用意しました。送信しましたか？
subscriptions-open-page = ページを開く
subscriptions-reopen-page = もう一度開く
subscriptions-prepare-email = メールを用意
subscriptions-again = もう一度試す
subscriptions-done = 完了しました
subscriptions-stay = { $name }の登録を続ける

## Once all have answered, when the page is closed

subscriptions-left-many = { $n }件の送信者が登録解除を受け付けました。
subscriptions-not-left-many = { $n }件の送信者は「購読」で手動の完了が必要です。
