# A row's right-click menu in the message list.

actions-menu-mark-read = 既読にする
actions-menu-mark-unread = 未読にする
actions-menu-star = スターを付ける
actions-menu-unstar = スターを外す
actions-menu-mark-done = 完了にする
actions-menu-move-to-inbox = 受信ボックスに移動
actions-menu-move-to-trash = ゴミ箱に入れる
actions-menu-delete-forever = 完全に削除
actions-menu-report-spam = 迷惑メールとして報告
actions-menu-open-in-gmail = Gmailで開く
actions-menu-find-from = { $address } からのメール
actions-menu-find-with = { $address } とのすべてのメール
actions-menu-find-subject = この件名のメール

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = { $service }を初めて読み込んでいます…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = メールを初めて読み込んでいます…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
       *[other] { $n }件の会話
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = 再起動
actions-menu-update = アップデート
actions-menu-updating = Nimbra { $version }にアップデート中…
actions-menu-checking = Nimbra { $version }を確認中…

# Notices and the Undo pill.
actions-menu-dismiss = 閉じる
actions-notice-in-palette-a11y = { $action } はコマンドパレット ({ $key }) にもあります。
actions-menu-undo = 取り消す
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = 送信済み

# The composer's From menu.
actions-menu-edit-addresses = アドレスを編集…

# The label picker.
actions-menu-search = 検索
actions-menu-no-matches = 一致する項目はありません
actions-menu-labels-need-account = ラベルを使うには、接続済みのアカウントが必要です。
actions-menu-one-account = 1つのアカウントの会話を選んでください。
actions-menu-no-labels = ラベルはまだありません。
actions-menu-no-tags = タグはまだありません。
actions-menu-create-new = 新規作成…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = 受信ボックス
actions-menu-spam = 迷惑メール
actions-menu-nowhere = 移動先がまだありません。

actions-menu-copy = コピー
actions-menu-open-link = リンクを開く
actions-menu-copy-link = リンクをコピー
actions-menu-save-image = 画像を別名で保存…
actions-menu-copy-image = 画像をコピー
actions-menu-open-image = 画像を開く
actions-menu-copy-nimbra-link = Nimbraのリンクをコピー
actions-link-copied = リンクをコピーしました
actions-address-copied = アドレスをコピーしました

# The composer's signature menu.
actions-menu-no-signature = 署名なし
actions-menu-edit-signatures = 署名を編集…
actions-menu-reset-signature = 保存した署名に戻す
# A signature saved without a name.
actions-menu-untitled-signature = 名称未設定

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = 編集…
actions-menu-new-folder-inside = 中に新規フォルダ…
actions-menu-delete-folder = フォルダを削除…
actions-menu-new-label-inside = 中に新規ラベル…
actions-menu-delete-label = ラベルを削除…
actions-menu-delete-tag = タグを削除…
actions-menu-move-up = 上へ移動
actions-menu-move-down = 下へ移動
actions-menu-mute-notifications = 通知をミュート
actions-menu-unmute-notifications = 通知のミュートを解除

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = サイドバーに表示
actions-menu-show-mailbox = { $name }を表示
actions-menu-show-all-hidden = すべて表示
actions-menu-sidebar-settings = サイドバーの設定…
actions-menu-hide-from-sidebar = サイドバーで非表示
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] 受信ボックスのカテゴリの順序をリセット
        [labels] ラベルの順序をリセット
        [folders] フォルダの順序をリセット
       *[other] メールボックスの順序をリセット
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] 迷惑メールを空にする…
       *[trash] ゴミ箱を空にする…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = リーダー表示
actions-menu-original = オリジナル表示
actions-menu-forward-attachment = 添付ファイルとして転送
actions-menu-print-conversation = 会話をプリント
actions-menu-print = プリント
actions-menu-save-all-attachments = 添付ファイルをすべて保存
actions-menu-avatar-color = アバターの色
actions-menu-always-show-in = 常に表示する場所…
actions-menu-category-automatic = 自動
actions-menu-category-put = { $name } は常に{ $category }に表示されます
actions-menu-category-put-automatic = { $name } は再び自動で分類されます
actions-menu-filter-like-this = このようなメッセージをフィルタ
actions-menu-block-name = { $name }をブロック
actions-menu-unblock-name = { $name }のブロックを解除
actions-menu-delete-message = このメッセージを削除
actions-menu-restore-message = このメッセージを復元
actions-menu-mark-unread-from-here = ここから未読にする
actions-menu-translate = 翻訳
actions-menu-remind-if-no-reply = 返信がなければリマインド

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = { $name }を空にしています…
actions-empty-already = { $name }はすでに空でした。
actions-emptied =
    { $n ->
       *[other] { $name }から{ $n }件のメッセージを完全に削除しました。
    }
# Shown with the error that stopped it.
actions-empty-failed = { $name }を空にできませんでした
# { $email } is another account's address.
actions-empty-other-account = { $email }の{ $name }を空にするには、そのアカウントを開いて一度そこで空にしてください。

# Trash or Spam, as the sidebar names it.
actions-bin-spam = 迷惑メール
actions-bin-trash = ゴミ箱

# Deleting permanently.
actions-deleted-forever =
    { $n ->
       *[other] { $n }件の会話を完全に削除しました。
    }
# { $email } is another account's address.
actions-delete-other-account = { $email }から完全に削除するには、そのアカウントを開いて一度そこで削除してください。

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = { $n }件を破棄しました
actions-removed-many-trash = { $n }件をゴミ箱に入れました
actions-removed-many-inbox = { $n }件を受信ボックスに移動しました
actions-removed-many-spam = { $n }件を迷惑メールとして報告しました
actions-removed-many-restored = { $n }件を復元しました
actions-removed-many-done = { $n }件を完了にしました

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = 下書きを破棄しました
actions-removed-trash = ゴミ箱に入れました
actions-removed-inbox = 受信ボックスに移動しました
actions-removed-spam = 迷惑メールとして報告しました
actions-removed-restored = 復元しました
actions-removed-done = 完了にしました

# The times offered when snoozing.
actions-snooze-later-today = 今日の後ほど
actions-snooze-in-three-hours = 3時間後
actions-snooze-tomorrow-morning = 明日の朝
actions-snooze-this-weekend = 今週末
actions-snooze-next-week = 来週
actions-snooze-no-reply-three-days = 3日以内に返信がなければリマインド
actions-snooze-no-reply-week = 1週間以内に返信がなければリマインド

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = 返信がなければ{ $when }に戻します
actions-snoozed-until = { $when }までスヌーズしました
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }。
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] 「{ $subject }」を変更できなかったため、リストに戻しました：{ $error }
       *[no] 「{ $subject }」を変更できませんでした：{ $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = まだ返信がありません
actions-woke-back = スヌーズから戻りました
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }：{ $subject }

actions-account-offline = このアカウントは現在接続されていません。
actions-not-in-mailbox = この会話は、開いているメールボックスにもうありません。

# Marking done what may be done already.
actions-marked-done = 完了にしました。
actions-done-already =
    { $n ->
       *[other] すでに完了しています。
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = なし
actions-swipe-done = 完了
actions-swipe-snooze = スヌーズ
actions-swipe-trash = ゴミ箱
actions-swipe-read = 既読
actions-swipe-star = スター

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = 受信
actions-swipe-button-inbox-tip = 受信ボックスに移動
actions-swipe-button-done = 完了
actions-swipe-button-done-tip = 完了にする
actions-swipe-button-snooze = スヌーズ
actions-swipe-button-snooze-tip = スヌーズ
actions-swipe-button-delete = 削除
actions-swipe-button-delete-tip = 完全に削除
actions-swipe-button-trash = ゴミ箱
actions-swipe-button-trash-tip = ゴミ箱に入れる
actions-swipe-button-read = 既読
actions-swipe-button-read-tip = 既読にする
actions-swipe-button-unread = 未読
actions-swipe-button-unread-tip = 未読にする
actions-swipe-button-star = スター
actions-swipe-button-star-tip = スターを付ける
actions-swipe-button-unstar = スター解除
actions-swipe-button-unstar-tip = スターを外す
actions-message-deleted = メッセージをゴミ箱に移動しました
actions-menu-send-now = 今すぐ送信

actions-menu-view-source = ソースを表示
actions-menu-appearance = 外観

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = 会話の操作
actions-menu-mailbox-a11y = メールボックスのアクション
actions-menu-account-a11y = アカウントのアクション
actions-menu-label-a11y = ラベルのアクション
actions-menu-image-a11y = 画像の操作
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = 前の月
actions-snooze-next-month-a11y = 次の月
