# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = 订阅
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = 管理订阅
subscriptions-reading = 正在查看你的邮件…
subscriptions-none = 保存在这台电脑上的邮件中没有新闻通讯。
subscriptions-counted-since = 统计自 { $date } 起你在这台电脑的 Nimbra 中打开的邮件。未打开就标为已读的邮件不计入。

## The page's parts

subscriptions-by-hand = 需手动完成
subscriptions-waiting = 进行中
subscriptions-left = 已退订
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } / { $n }
subscriptions-still = 仍在订阅
subscriptions-left-before = 之前已退订
subscriptions-senders = { $n } 个发件人

## The senders, to tick

subscriptions-pick = 勾选你想退订的发件人。
subscriptions-picked = 已选择 { $n } 个
subscriptions-pick-none = 全部取消勾选
# A button: ticks every sender with no email opened in Nimbra on this computer.
subscriptions-pick-unopened = 勾选未在此处打开的 { $n } 个
# Under a sender's name: how many emails, and the account they come to.
subscriptions-row = { $n } 封邮件 · { $account }
# How many of a sender's emails were opened, under a bar.
subscriptions-never = 从未打开
subscriptions-some = { $opened } / { $n }
subscriptions-not-counted = 尚未统计
subscriptions-keep = 保留
subscriptions-kept = 已保留

## The bar at the bottom

subscriptions-picked-senders = 已选择 { $n } 个发件人
subscriptions-ask = 要退订 { $n } 个发件人吗？
subscriptions-ask-now = { $n } 个请求会立即发出。
# Those that only take it on their website or by email.
subscriptions-ask-hand = { $n } 个需要你手动完成。
subscriptions-archive = 同时归档收件箱中他们的 { $n } 个对话
# How many senders have answered, of all those asked.
subscriptions-answers = 已收到 { $n } / { $all } 个答复

## What came of it, beside a sender

subscriptions-sent = 请求已发送
subscriptions-accepted = 请求已接受
subscriptions-done-by-hand = 已手动完成
subscriptions-watch = 三天后仍给你写信的发件人会重新出现在顶部。

## To finish by hand: why, and the buttons

subscriptions-why-page = 只能在其网站上退订
subscriptions-why-email = 只能通过邮件退订
subscriptions-why-refused = 拒绝了自动请求
subscriptions-why-unreached = Nimbra 无法连接
subscriptions-why-unsure = Nimbra 在收到答复前已关闭
subscriptions-why-still-writes = 退订后仍在给你写信
subscriptions-opened-page = 你已打开其页面。完成了吗？
subscriptions-opened-email = 你已准备好邮件。发送了吗？
subscriptions-open-page = 打开其页面
subscriptions-reopen-page = 再次打开
subscriptions-prepare-email = 准备邮件
subscriptions-again = 重试
subscriptions-done = 已完成
subscriptions-stay = 继续订阅 { $name }

## Once all have answered, when the page is closed

subscriptions-left-many = { $n } 个发件人接受了你的退订请求。
subscriptions-not-left-many = 还有 { $n } 个发件人需要在“订阅”中手动完成。
