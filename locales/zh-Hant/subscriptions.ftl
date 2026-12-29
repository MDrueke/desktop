# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = 訂閱
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = 管理訂閱
subscriptions-reading = 正在查看你的郵件…
subscriptions-none = 保存在這部電腦上的郵件中沒有電子報。

## The page's parts

subscriptions-by-hand = 需手動完成
subscriptions-waiting = 進行中
subscriptions-left = 已取消訂閱
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } / { $n }
subscriptions-left-before = 先前已取消訂閱
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = 從未開啟
subscriptions-part-others = 其他
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = 顯示的信箱

## The senders, to tick

subscriptions-picked = 已選取 { $n } 個
subscriptions-pick-none = 全部取消勾選
# Beside a sender: how many emails it sent, how many of them were opened, or how many were
# already read when Nimbra began to count.
subscriptions-emails = { $n } 封郵件
subscriptions-opened = 已開啟 { $opened }/{ $n }
subscriptions-marked-read = 已標為已讀 { $read }/{ $n }
subscriptions-keep = 保留
subscriptions-kept = 已保留

## The bar at the bottom

subscriptions-picked-senders = 已選取 { $n } 位寄件者
# Under the one above: how many of them write to a mailbox ("2 in Work"), or to how many
# mailboxes.
subscriptions-in = { $account }：{ $n }
subscriptions-in-mailboxes = 在 { $n } 個信箱中
subscriptions-ask = 要取消訂閱 { $n } 位寄件者嗎？
subscriptions-ask-now = { $n } 個請求會立即送出。
# Those that only take it on their website or by email.
subscriptions-ask-hand = { $n } 個需要你手動完成。
subscriptions-archive = 同時封存收件匣中他們的 { $n } 個對話
# How many senders have answered, of all those asked.
subscriptions-answers = 已收到 { $n } / { $all } 個回覆

## What came of it, beside a sender

subscriptions-sent = 請求已送出
subscriptions-accepted = 請求已接受
subscriptions-done-by-hand = 已手動完成
subscriptions-watch = 三天後仍寫信給你的寄件者會重新出現在最上方。

## To finish by hand: why, and the buttons

subscriptions-why-page = 只能在其網站上取消訂閱
subscriptions-why-email = 只能透過郵件取消訂閱
subscriptions-why-refused = 拒絕了自動請求
subscriptions-why-unreached = Nimbra 無法連線
subscriptions-why-unsure = Nimbra 在收到回覆前已關閉
subscriptions-why-still-writes = 取消訂閱後仍寫信給你
subscriptions-opened-page = 你已開啟其頁面。完成了嗎？
subscriptions-opened-email = 你已準備好郵件。寄出了嗎？
subscriptions-open-page = 開啟其頁面
subscriptions-reopen-page = 再次開啟
subscriptions-prepare-email = 準備郵件
subscriptions-again = 再試一次
subscriptions-done = 已完成
subscriptions-stay = 繼續訂閱 { $name }

## Once all have answered, when the page is closed

subscriptions-left-many = { $n } 位寄件者接受了你的取消訂閱請求。
subscriptions-not-left-many = 還有 { $n } 位寄件者需要在「訂閱」中手動完成。
