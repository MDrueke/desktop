# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = 正在查看你的郵件…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = 全部封存
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = 打開 { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others =
    { $n ->
       *[other] 另外 { $n } 封：
    }
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = 信箱
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = 新寄件人
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
       *[other] 還有 { $n } 封郵件
    }
# { $name } is a person or a company.
mcp-view-blocked = 已封鎖 { $name }
mcp-view-left-list = 已取消訂閱 { $name }
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = 請在 Nimbra 的視窗中回答。
# The user said no there.
mcp-view-nothing-changed = 未做任何更改。
mcp-view-mailbox-empty = 此信箱中已沒有待處理的郵件。
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = 全部完成
mcp-view-nothing-left = 這裡已經沒有郵件了。
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
       *[other] { $n } 封郵件稍後會回來。
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = 已封存：{ $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } 的郵件將於 { $when } 回來
mcp-view-archived-all =
    { $n ->
       *[other] 已封存 { $n } 封郵件
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = 部分郵件無法封存。
mcp-view-file-opened = 已在你的電腦上打開 { $file }。
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = 回覆我在 Nimbra 列表中選取的郵件
# The assistant's app can't take that message.
mcp-view-ask-yourself = 請在對話中要求回覆這封郵件。
mcp-view-opening = 正在打開…
mcp-view-cut = 這封郵件的其餘內容請在 Nimbra 中查看。

## The draft

mcp-view-writing = 正在撰寫草稿…
mcp-view-no-subject = 無主旨
# For screen readers: the text field.
mcp-view-draft-text = 草稿內文
# { $address } is the account it is sent from.
mcp-view-from = 寄件人：{ $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = 移除 { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = 在 Nimbra 中打開
mcp-view-opened-in-nimbra = 已在 Nimbra 的撰寫視窗中打開。
# A button: goes on in the conversation after all.
mcp-view-edit-here = 在此編輯
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = 簽名和引用的郵件會加在下方。
mcp-view-signed = 簽名會加在下方。
mcp-view-quoted = 引用的郵件會加在下方。
# What became of the draft.
mcp-view-made = 草稿已建立，可在 Nimbra 中查看。
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = 草稿已建立，請從 Nimbra 寄出。
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = 草稿已建立，請從電腦上的 Nimbra 寄出。
mcp-view-edits = 你的更改會隨郵件一起寄出。打開郵件會將更改保存在 Nimbra 中。
mcp-view-edited = 已在此更改
mcp-view-confirm-there = 正在等待你在 Nimbra 中確認…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = 已確認：Nimbra 正在寄出。
mcp-view-sent = 已寄出。
mcp-view-not-sent = 未寄出。
mcp-view-deleted = 草稿已刪除。
mcp-view-gone = 此草稿已寄出、已刪除，或已在 Nimbra 中繼續編輯。
mcp-view-scheduled = 已在 Nimbra 中排程寄出：如需更改，請先在那裡取消排程。
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = 此草稿在此期間已在別處更改。
mcp-view-see-theirs = 查看新版本
mcp-view-keep-mine = 保留我的版本

## When something doesn't work

mcp-view-failed = 操作未成功。請稍後再試一次，或在 Nimbra 中操作。
mcp-view-error-level = 此帳號不允許這項操作。你可以在「設定 › MCP 助理」中更改。
mcp-view-error-busy = Nimbra 忙碌中。請稍後再試一次。
mcp-view-error-too-many = 一次請求過多。請過一分鐘再試一次。
mcp-view-error-asking = Nimbra 正在詢問你另一件事。請先回答。
mcp-view-error-open = Nimbra 中打開了其他內容。請先完成或關閉它。
# Someone new was accepted or blocked already.
mcp-view-error-answered = 那裡已經沒有人在等待答覆了。
