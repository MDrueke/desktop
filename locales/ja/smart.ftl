# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = スマートメールボックス
smart-new = 新規スマートメールボックス
smart-edit = スマートメールボックスを編集…
smart-delete = スマートメールボックスを削除

smart-title-new = 新規スマートメールボックス
smart-title-edit = スマートメールボックスを編集
smart-name = 名前
smart-name-hint = スマートメールボックスの名前
# Before and after the choice between any and all.
smart-match-before = 次の条件の
smart-match-after = を満たすメッセージを含む：
smart-match = 満たす必要のある条件の数
smart-any = いずれか
smart-all = すべて
smart-field = 確認する項目
smart-how = 一致のしかた
smart-value = 値
smart-value-hint = 値
smart-choose = 選択…
# After a number of days.
smart-days = 日
smart-condition-a11y = 条件{ $n }
smart-remove = 条件{ $n }を削除
smart-add = 条件を追加
smart-include-trash = ゴミ箱のメッセージを含める
smart-include-sent = 送信済みのメッセージを含める
smart-save = 保存
smart-too-long = 一度に検索するには条件が多すぎます。条件を減らすか短くしてください。

## Settings › Smart mailboxes

settings-tab-smart = スマートメールボックス
settings-smart-what = 条件に合うメッセージを、どこにあっても一覧表示します。何も移動されません。
settings-smart-none = スマートメールボックスはありません
settings-smart-how = 作成するには、「新規スマートメールボックス」を選ぶか、サイドバーの + を押します。
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = いずれか：{ $conditions }
settings-smart-all = すべて：{ $conditions }
settings-smart-delete-detail = 表示されているメッセージは元の場所に残ります。

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Apple Mailから読み込む
smart-import-what = このMacの「メール」にあるスマートメールボックスを取り込みます。
smart-import-choose = 読み込む…
# The button of the window a file is chosen in.
smart-import-prompt = 読み込む
smart-imported = { $n ->
   *[other] Apple Mailから{ $n }個のスマートメールボックスを読み込みました。
}
smart-import-none = Apple Mailには、まだここにないスマートメールボックスはありません。
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Nimbraにない条件があるため除外：{ $names }。
smart-import-unreadable = このファイルにはApple Mailのスマートメールボックスがありません。SyncedSmartMailboxes.plist を選択してください。
# While the window a file is chosen in is open.
smart-import-which = ~/Library/Mail/V10/MailData にある SyncedSmartMailboxes.plist を選択してください。Library フォルダは非表示です。⇧⌘G を押してパスを入力してください。
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = これはiCloudが保持しているコピーで、少し古い場合があります。代わりに「メール」自身のファイルを使うには、そのファイルを選択してください。
smart-import-file = ファイルを選択…

## What a condition looks at

smart-field-message = メッセージ全体
smart-field-from = 差出人
smart-field-recipient = いずれかの宛先
smart-field-subject = 件名
smart-field-received = 受信日
smart-field-account = アカウント
smart-field-flagged = スター付きのメッセージ
smart-field-unflagged = スターなしのメッセージ
smart-field-read = 既読のメッセージ
smart-field-unread = 未読のメッセージ
smart-field-in-mailbox = 次のメールボックスにある
smart-field-not-in-mailbox = 次のメールボックスにない
smart-field-attachments = 添付ファイルあり
smart-field-attachment-name = 添付ファイル名

## How it matches

smart-how-contains = が次を含む
smart-how-contains-not = が次を含まない
smart-how-begins = が次で始まる
smart-how-ends = が次で終わる
smart-how-is = が次と一致
smart-how-is-not = が次と一致しない
smart-how-today = が今日
smart-how-within = が次の日数以内
smart-how-not-within = が次の日数以内でない
