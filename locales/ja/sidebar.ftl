# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = サイドバーを表示/非表示
sidebar-back = 戻る
sidebar-forward = 進む
sidebar-check-mail = 新着メールを確認

## Offline

sidebar-offline = オフライン
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting = オフライン · { $n }件のアクションが待機中
sidebar-offline-detail = 変更は保存され、接続が戻ると送信されます
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name }の応答が遅くなっています
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting = { $n }件のアクションが待機中
sidebar-waiting-detail = 変更は保存され、サーバーが応答すると送信されます

## Search field

sidebar-search = メールを検索
sidebar-clear-search = 検索を消去
sidebar-tree-a11y = メールボックス

## Section titles, drawn in capitals

sidebar-section-split = 受信ボックスのカテゴリ
sidebar-section-accounts = アカウント
sidebar-section-mailbox = メールボックス
sidebar-section-labels = ラベル
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = フォルダ
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = タグ
sidebar-section-shared = 共有

## Rows

sidebar-all-inboxes = すべての受信ボックス
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n }件を非表示
sidebar-hide-again = もう一度隠す
sidebar-new-label = 新規ラベル
sidebar-new-folder = 新規フォルダ
sidebar-new-tag = 新規タグ
sidebar-account-folders-a11y = { $account }、フォルダ
sidebar-account-labels-a11y = { $account }、ラベル
sidebar-new-folder-in = { $account } に新規フォルダ
sidebar-new-label-in = { $account } に新規ラベル
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = 中のラベルを表示
sidebar-show-folders-inside = 中のフォルダを表示
sidebar-hide-labels-inside = 中のラベルを隠す
sidebar-hide-folders-inside = 中のフォルダを隠す

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = チーム
sidebar-demo-calendar = カレンダー
sidebar-demo-newsletters = ニュースレター
sidebar-demo-other = その他
sidebar-demo-product = プロダクト
sidebar-demo-design = デザイン
sidebar-demo-finance = 経理
sidebar-demo-travel = 旅行
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = 仕事 · 3アカウント

## Updates, above Settings

# The update card's button.
sidebar-update-restart = 再起動
sidebar-update-install = アップデート
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version }の準備ができました
sidebar-update-available = Nimbra { $version }が利用可能です
sidebar-update-restart-detail = 再起動してアップデート
sidebar-update-install-detail = アップデートをインストール
# $version is the version just installed.
sidebar-just-updated = Nimbra { $version }にアップデートしました
sidebar-read-changelog = 変更履歴を読む
sidebar-open-release-notes = リリースノートを開く
sidebar-dismiss = 閉じる

## The Settings row at the bottom

sidebar-settings = 設定
sidebar-add-account = アカウントを追加
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
       *[other] { $n }個のアカウント
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = メールをダウンロード中
sidebar-counting = メールを数えています
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent }%
sidebar-downloading-tip = サーバーなしでも開いたり検索したりできるよう、メールをこのコンピュータに保存しています
sidebar-downloaded = メールのダウンロード完了
