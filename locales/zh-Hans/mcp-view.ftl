# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = 正在查看你的邮件…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = 全部归档
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = 打开 { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others =
    { $n ->
       *[other] 另外 { $n } 封：
    }
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = 邮箱
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = 新发件人
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
       *[other] 还有 { $n } 封邮件
    }
# { $name } is a person or a company.
mcp-view-blocked = 已阻止 { $name }
mcp-view-left-list = 已退订 { $name }
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = 请在 Nimbra 的窗口中回答。
# The user said no there.
mcp-view-nothing-changed = 未做任何更改。
mcp-view-mailbox-empty = 此邮箱中已没有待处理的邮件。
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = 全部完成
mcp-view-nothing-left = 这里已经没有邮件了。
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
       *[other] { $n } 封邮件稍后会回来。
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = 已归档：{ $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } 的邮件将于 { $when } 回来
mcp-view-archived-all =
    { $n ->
       *[other] 已归档 { $n } 封邮件
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = 部分邮件无法归档。
mcp-view-file-opened = 已在你的电脑上打开 { $file }。
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = 回复我在 Nimbra 列表中选中的邮件
# The assistant's app can't take that message.
mcp-view-ask-yourself = 请在对话中要求回复这封邮件。
mcp-view-opening = 正在打开…
mcp-view-cut = 这封邮件的其余内容请在 Nimbra 中查看。

## The draft

mcp-view-writing = 正在撰写草稿…
mcp-view-no-subject = 无主题
# For screen readers: the text field.
mcp-view-draft-text = 草稿正文
# { $address } is the account it is sent from.
mcp-view-from = 发件人：{ $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = 移除 { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = 在 Nimbra 中打开
mcp-view-opened-in-nimbra = 已在 Nimbra 的撰写窗口中打开。
# A button: goes on in the conversation after all.
mcp-view-edit-here = 在此编辑
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = 签名和引用的邮件会加在下方。
mcp-view-signed = 签名会加在下方。
mcp-view-quoted = 引用的邮件会加在下方。
# What became of the draft.
mcp-view-made = 草稿已创建，可在 Nimbra 中查看。
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = 草稿已创建，请从 Nimbra 发送。
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = 草稿已创建，请从电脑上的 Nimbra 发送。
mcp-view-edits = 你的更改会随邮件一起发送。打开邮件会将更改保存在 Nimbra 中。
mcp-view-edited = 已在此更改
mcp-view-confirm-there = 正在等待你在 Nimbra 中确认…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = 已确认：Nimbra 正在发送。
mcp-view-sent = 已发送。
mcp-view-not-sent = 未发送。
mcp-view-deleted = 草稿已删除。
mcp-view-gone = 此草稿已发送、已删除，或已在 Nimbra 中继续编辑。
mcp-view-scheduled = 已在 Nimbra 中定时发送：如需更改，请先在那里取消定时。
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = 此草稿在此期间已在别处更改。
mcp-view-see-theirs = 查看新版本
mcp-view-keep-mine = 保留我的版本

## When something doesn't work

mcp-view-failed = 操作未成功。请稍后再试，或在 Nimbra 中操作。
mcp-view-error-level = 此账户不允许这项操作。你可以在“设置 › MCP 助手”中更改。
mcp-view-error-busy = Nimbra 正忙。请稍后再试。
mcp-view-error-too-many = 一次请求过多。请过一分钟再试。
mcp-view-error-asking = Nimbra 正在询问你另一件事。请先回答。
mcp-view-error-open = Nimbra 中打开了其他内容。请先完成或关闭它。
# Someone new was accepted or blocked already.
mcp-view-error-answered = 那里已经没有人在等待答复了。
