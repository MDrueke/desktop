# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Nimbraについて
menu-app-check-for-updates = アップデートを確認…
menu-app-settings = 設定…
menu-app-hide-nimbra = Nimbraを隠す
menu-app-hide-others = ほかを隠す
menu-app-show-all = すべてを表示
menu-app-quit-nimbra = Nimbraを終了

menu-file = ファイル
menu-file-new-message = 新規メッセージ
menu-file-check-for-mail = 新着メールを確認
menu-file-print-conversation = 会話をプリント…
menu-file-print-this-message = このメッセージをプリント…
menu-file-close-window = ウインドウを閉じる

menu-edit = 編集
menu-edit-cut = カット
menu-edit-copy = コピー
menu-edit-paste = ペースト
menu-edit-select-all = すべてを選択
menu-edit-find-mail = メールを検索
menu-edit-command-palette = コマンドパレット…

menu-view = 表示
menu-view-show-or-hide-sidebar = サイドバーを表示/非表示
menu-view-show-or-hide-list = リストを表示/非表示
menu-view-original-formatting-or-reader = オリジナルのフォーマット/リーダー
menu-view-default-text-size = デフォルトの文字サイズ
menu-view-bigger-text = 文字を大きく
menu-view-smaller-text = 文字を小さく
menu-view-actual-size = 実際のサイズ
menu-view-zoom-in = 拡大
menu-view-zoom-out = 縮小

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = 外観
menu-appearance-system = システム
menu-appearance-light = ライト
menu-appearance-dark = ダーク
menu-appearance-switch-light-and-dark = ライト/ダークを切り替え

menu-message = メッセージ
menu-message-reply = 返信
menu-message-reply-all = 全員に返信
menu-message-forward = 転送
menu-message-forward-as-attachment = 添付ファイルとして転送
menu-message-mark-done = 完了にする
menu-message-mark-read-or-unread = 既読/未読にする
menu-message-star = スターを付ける
menu-message-snooze = スヌーズ…
menu-message-move-to = 移動…
menu-message-move-to-trash = ゴミ箱に入れる
menu-message-report-spam = 迷惑メールとして報告
menu-message-undo = 取り消す

# The system's Window menu: macOS adds its list of windows to it.
menu-window = ウインドウ
menu-window-minimize = しまう
menu-window-close-window = ウインドウを閉じる

menu-window-button-minimize = 最小化
menu-window-button-maximize = 最大化
menu-window-button-restore = 元に戻す

menu-help = ヘルプ
menu-help-report-a-problem = 問題を報告…
menu-help-keyboard-shortcuts = キーボードショートカット
menu-help-release-notes = リリースノート
menu-help-diagnostics = 診断…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = 新規メッセージ
menu-dock-inbox = 受信ボックス
menu-dock-starred = スター付き
menu-dock-snoozed = スヌーズ中
menu-dock-drafts = 下書き
menu-dock-sent = 送信済み

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = コマンド、メールボックス、検索語を入力
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] フォルダまたはラベル
        [1] フォルダまたはラベル
       *[other] { $n }件の会話の移動先フォルダまたはラベル
    }
palette-move-to = 移動…
palette-hide-images = リーダー表示で画像を非表示にする
palette-show-images = リーダー表示で画像を表示
palette-snooze = スヌーズ…
palette-all-inboxes = すべての受信ボックス
# Beside an account's row, dimmed.
palette-account = アカウント
# The last row while typing; $words is what was typed.
palette-search-mail = メールで「{ $words }」を検索
palette-inbox = 受信ボックス
palette-spam = 迷惑メール
palette-new-folder = 新規フォルダ…
palette-new-label = 新規ラベル…
# Group headings, shown in capitals.
palette-head-conversation = この会話
palette-head-commands = コマンド
palette-head-go-to = 移動
palette-head-mail = メール
palette-head-recent = 最近
palette-head-move-to = 移動先
palette-head-everywhere = すべての場所
# The badge before the field in Move to.
palette-move-to-badge = 移動先
palette-nowhere = 移動先がまだありません。
palette-no-matches = 一致する項目はありません
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = 移動
palette-enter-open = 開く
palette-enter-search = 検索
palette-enter-run = 実行
palette-hint-navigate = 選択
palette-hint-commands = コマンド
palette-hint-close = 閉じる
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = ショートカットを変更
palette-hint-remove = ショートカットを削除

menu-message-view-source = ソースを表示
palette-view-source = ソースを表示
palette-copy-source = ソースをコピー

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = コマンドパレット
palette-results-a11y = 結果
palette-count-a11y =
    { $n ->
       *[other] { $n }件の一致
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = { $account }の「{ $folder }」に移動中…
palette-across-moved = { $account }の「{ $folder }」に移動しました。取り消しで戻るのは元の会話だけです。
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
       *[other] { $account }の「{ $folder }」にコピーしました。その間に変更があったため、{ $n }件の元の会話は移動していません。
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = { $account }の「{ $folder }」に移動しました。元の会話はゴミ箱にあります。
palette-across-failed = { $account }に移動できませんでした。元の会話はそのままです: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = 一部のメッセージはすでに{ $account }にあります。
palette-across-not-connected = { $account }は接続されていません。
palette-across-copy-badge = コピー先
palette-across-copy-placeholder =
    { $n ->
        [0] コピー先にする別のアカウントのフォルダ
        [1] コピー先にする別のアカウントのフォルダ
       *[other] { $n }件の会話のコピー先にする別のアカウントのフォルダ
    }
palette-across-enter-copy = コピー
palette-across-copying = { $account }の「{ $folder }」にコピー中…
palette-across-copy-done = { $account }の「{ $folder }」にコピーしました。元の会話はそのまま残ります。
palette-across-copy-failed = { $account }にコピーできませんでした: { $why }
palette-across-into-placeholder = { $account }のフォルダ
palette-across-menu-account = { $account }へ…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = この会話には未送信の下書きがあります。先に送信または破棄するか、会話をコピーしてください。
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = この会話には移動またはコピーできるメッセージがありません。
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
       *[other] { $n }件は{ $account }にあります。残りはそのままです: { $why }
    }
