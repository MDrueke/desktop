# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = メールを確認中…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = すべてアーカイブ
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = { $file }を開く
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others =
    { $n ->
       *[other] ほか{ $n }件：
    }
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = メールボックス
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = 新しい送信者
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
       *[other] ほか{ $n }件のメール
    }
# { $name } is a person or a company.
mcp-view-blocked = { $name }をブロックしました
mcp-view-left-list = { $name }の登録を解除しました
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Nimbraのウインドウで回答してください。
# The user said no there.
mcp-view-nothing-changed = 何も変更されていません。
mcp-view-mailbox-empty = このメールボックスにはもう何もありません。
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = すべて完了
mcp-view-nothing-left = ここにはもう何もありません。
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
       *[other] { $n }件のメールが後で戻ってきます。
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = アーカイブしました：{ $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name }のメールは{ $when }に戻ります
mcp-view-archived-all =
    { $n ->
       *[other] { $n }件のメールをアーカイブしました
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = 一部のメールはアーカイブできませんでした。
mcp-view-file-opened = { $file }をコンピュータで開きました。
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Nimbraの一覧で選んだメールに返信して
# The assistant's app can't take that message.
mcp-view-ask-yourself = このメールへの返信は、会話の中で頼んでください。
mcp-view-opening = 開いています…
mcp-view-cut = このメールの続きはNimbraにあります。

## The draft

mcp-view-writing = 下書きを作成中…
mcp-view-no-subject = 件名なし
# For screen readers: the text field.
mcp-view-draft-text = 下書きの本文
# { $address } is the account it is sent from.
mcp-view-from = 差出人：{ $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = { $name }を削除
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Nimbraで開く
mcp-view-opened-in-nimbra = Nimbraの作成画面で開いています。
# A button: goes on in the conversation after all.
mcp-view-edit-here = ここで編集
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = この下に署名と引用されたメッセージが入ります。
mcp-view-signed = この下に署名が入ります。
mcp-view-quoted = この下に引用されたメッセージが入ります。
# What became of the draft.
mcp-view-made = 下書きを作成しました。Nimbraで確認できます。
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = 下書きを作成しました。Nimbraから送信してください。
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = 下書きを作成しました。コンピュータのNimbraから送信してください。
mcp-view-edits = 変更内容はメッセージと一緒に送信されます。開くと、変更がNimbraに保存されます。
mcp-view-edited = ここで変更済み
mcp-view-confirm-there = Nimbraでの確認を待っています…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = 確認済み：Nimbraが送信しています。
mcp-view-sent = 送信しました。
mcp-view-not-sent = 送信されませんでした。
mcp-view-deleted = 下書きを削除しました。
mcp-view-gone = この下書きは送信または削除されたか、Nimbraで引き継がれました。
mcp-view-scheduled = Nimbraで送信予約されています。変更するには、Nimbraで予約をキャンセルしてください。
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = この下書きは、その間に別の場所で変更されました。
mcp-view-see-theirs = 新しい方を見る
mcp-view-keep-mine = 自分の方を残す

## When something doesn't work

mcp-view-failed = うまくいきませんでした。しばらくしてからもう一度お試しいただくか、Nimbraで操作してください。
mcp-view-error-level = このアカウントでは許可されていません。「設定 › MCPアシスタント」で変更できます。
mcp-view-error-busy = Nimbraは処理中です。しばらくしてからもう一度お試しください。
mcp-view-error-too-many = 一度にリクエストが多すぎます。1分後にもう一度お試しください。
mcp-view-error-asking = Nimbraが別の確認をしています。先にそちらに回答してください。
mcp-view-error-open = Nimbraで別のものが開いています。先に終えるか閉じてください。
# Someone new was accepted or blocked already.
mcp-view-error-answered = 回答を待っている人はもういません。
