# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = { $n }件すべてを選択中
# Some threads are picked; { $n } is how many.
list-selected = { $n }件を選択中
list-select-all = すべてを選択
list-clear-selection = 選択を解除
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
       *[other] 最初の{ $count }件の会話を選択しました。
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
       *[other] { $n }件の会話を選択中
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = 完了にする
list-move-to-inbox = 受信ボックスに移動
list-read-or-unread = 既読/未読
list-star = スター
list-label = ラベル
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = 受信日時
list-move-to = 移動
list-snooze = スヌーズ
list-spam = 迷惑メール
list-trash = ゴミ箱
list-select = 選択
list-deselect = 選択を解除
list-saving-to-drafts = 下書きに保存中
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = ローカルに保存済み、同期待ち
list-scheduled-to-send = 送信予定
list-remind-if-no-reply = 3日以内に返信がなければリマインド

## Pull to refresh

list-pull-to-refresh = 引っ張って更新
list-release-to-refresh = 指を離して更新
list-checking-for-mail = 新着メールを確認中…
# Shown when a refresh has finished.
list-pull-done = 完了

## The list's header

# Filter: every thread.
list-filter-all = すべて
# Filter: unread threads only.
list-filter-unread = 未読
list-filter-needs-reply = 要返信
list-compose = 作成
list-new-message = 新規メッセージ

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = { $mailbox }に未読はありません
list-empty-unread-line = 既読のメールはここに残っています。
list-empty-search-title = 結果なし
# { $query } is what was searched for.
list-empty-search-line = 「{ $query }」に一致するものはありません。
list-search-for = 「{ $query }」の検索結果
list-create-filter = フィルタを作成
list-search-count =
    { $n ->
       *[other] { $count }件の結果
    }
list-search-about =
    { $n ->
       *[other] 約{ $count }件の結果
    }
list-empty-unlisted-title = まだすべて揃っていません
list-empty-unlisted-line = 残りを確認できませんでした。再読み込みしてもう一度お試しください。
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = { $mailbox }には何もありません
list-empty-snoozed-line = 会話でHを押すと、あとまで片付けておけます。
new-senders-show-all = すべて表示 ({ $n })
list-empty-screener-title = 待っている人はいません
list-empty-screener-line = 知らない人からのメールは、ここで返答を待ちます。
list-empty-scheduled-line = 「あとで送信」にしたメッセージは、送信されるまでここで待機します。
list-empty-reminders-line = Hを押して「返信がなければリマインド」を選ぶと、誰も返信しないときに知らせます。
list-empty-line = 会話はここに表示されます。

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] 未読はありません。
       *[other] 未読の会話 { $count }件
    }
list-idle-drafts-line = 書きかけのメッセージは、送信するまでここで待機します。
# Beside the J and K keys: they move through the list.
list-idle-move = 移動
# Beside the Return key: it opens the conversation.
list-idle-open = 開く

## Inbox Zero

list-inbox-zero = インボックスゼロ。
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = 取り消すには
list-undo-after = を押します
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = 送信予定
list-mailbox-trash = ゴミ箱
list-mailbox-spam = 迷惑メール
list-mailbox-inbox = 受信ボックス
list-mailbox-drafts = 下書き
list-mailbox-sent = 送信済み
list-mailbox-done = 完了

## The list's sections

list-section-senders = 新しい送信者
list-section-starred = スター付き
list-section-rest = その他すべて

## Dragging threads

list-drag-other-account = それらの会話は別のアカウントのもので、このアカウントでは受け取れません。
list-drag-already-in-inbox = すでに受信ボックスにあります。
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = 自分

## Screen readers

list-filters-a11y = フィルタ
list-row-a11y = { $sender }、{ $subject }、{ $time }
list-row-unread-a11y = 未読
list-row-starred-a11y = スター付き
list-row-draft = 下書き
list-row-more-people-a11y =
    { $n ->
       *[other] { $sender } ほか{ $n }人
    }
list-row-snoozed-a11y = { $when }までスヌーズ
list-row-reminder-a11y = 返信がなければ{ $when }に戻ります
list-row-messages-a11y =
    { $n ->
       *[other] { $n }件のメッセージ
    }
list-row-group-a11y = グループ
list-group-count-more-a11y = { $n }件以上
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = 受信ボックスに戻る
list-group-done-title = { $n }件の会話を完了にしますか？
list-group-trash-title = { $n }件の会話をゴミ箱に入れますか？
list-group-ask-starred = うち{ $n }件にスターが付いています。
list-group-ask-older = この送信者とのこれより古い会話は残ります。
list-row-invite-a11y = 招待
list-row-attachments-a11y = 添付ファイル
list-row-note-a11y = メモ：{ $note }
list-loading-a11y = メールを読み込み中
list-loading-more-a11y = さらに会話を読み込み中

list-duplicate-also-in = { $accounts } にもあります

## Files: every file attached to the mail kept on this device.

files-all = すべてのファイル
files-kind-image = 画像
files-kind-pdf = PDF
files-kind-document = 書類
files-kind-sheet = スプレッドシート
files-kind-slides = プレゼンテーション
files-kind-video = ビデオ
files-kind-audio = オーディオ
files-kind-archive = ZIPファイル
files-kind-invite = カレンダーの招待
files-kind-code = コード
files-kind-other = その他のファイル
files-anyone = すべての送信者
files-you = 自分
files-find = ファイルを検索
files-kinds-a11y = ファイルの種類
files-senders-a11y = 送信者
files-since = { $date } 以降のファイル
files-everything = すべてのファイル
files-kept = 各アカウントで保存したメールのファイル
files-keep-more = 古いメールも保存
files-downloading = 古いメールはまだダウンロード中です。
files-empty = ファイルはまだありません
files-empty-line = 送受信したファイル。
files-empty-match = 一致するファイルはありません
files-show-all = すべてのファイルを表示
files-save-all = すべて保存
files-clear = 選択解除
files-picked = { $n ->
   *[other] { $n }個のファイルを選択
}
files-saved = { $n ->
   *[other] { $n }個のファイルを{ $folder }に保存しました。
}
