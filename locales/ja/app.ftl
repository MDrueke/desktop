# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = 表示
app-cancel = キャンセル
app-settings-window = 設定

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = { -secrets }からサインイン情報を読み取れませんでした。何も削除されておらず、サインインしたままです。もう一度お試しください。{ $os ->
        [linux] デスクトップ
       *[other] { -os }
    }から確認された場合は、アクセスを許可してください。
app-keychain-waiting = { $os ->
        [linux] デスクトップ
       *[other] { -os }
    }がパスワードまたは許可を求めている可能性があります。別のウインドウの後ろに隠れているかもしれません。応答があり次第、Nimbraは続行します。
app-store-unavailable = この{ -device }に保存されたデータを開けませんでした。何も削除されていません。{ $os ->
        [macos] キーチェーン
        [windows] 資格情報マネージャー
       *[linux] キーリング
    }へのアクセスを許可して、Nimbraを開き直してください。
app-keyring-unavailable = サインイン情報を保存または読み取れません。キーリングが起動しませんでした。GNOME Keyring、KWallet、KeePassXC など Secret Service を提供するキーリングをインストールまたは起動してから、もう一度お試しください。

## Mailbox names, as titles.

app-view-all-inboxes = すべての受信ボックス
app-view-inbox = 受信ボックス
app-view-primary = 人
app-view-updates = 通知
app-view-promotions = ニュースレター
app-view-social = ソーシャル
app-view-other = その他
app-view-starred = スター付き
app-view-snoozed = スヌーズ中
app-view-reminders = リマインダー
app-view-screener = Gatekeeper
app-view-scheduled = 送信予定
app-view-files = ファイル
app-view-drafts = 下書き
app-view-sent = 送信済み
app-view-done = 完了
app-view-all-mail = すべてのメール
app-view-archive = アーカイブ
app-view-important = 重要
app-view-spam = 迷惑メール
app-view-trash = ゴミ箱
# Settings › Appearance › Mailbox names: what Apple Mail (junk) and Outlook (the others) call
# Spam, Sent and Trash. Use the words those apps have in your language.
app-view-junk = 迷惑メール
app-view-junk-email = 迷惑メール
app-view-sent-items = 送信済みアイテム
app-view-deleted-items = 削除済みアイテム
app-view-search = 検索
# A label whose name is not known yet.
app-view-label = ラベル
app-view-blocked = ブロック中

## Search fields.

app-search-placeholder = メールを検索
app-finder-placeholder = メール、人、件名を検索
app-palette-placeholder = コマンド、メールボックス、検索語を入力
app-label-name = ラベル名

## Notices.

app-list-changed = その間にリストが変わったため、何も実行されませんでした。
# { $whose } is the account’s address.
app-other-sign-in-expired = { $whose }のサインインの有効期限が切れました。そのアカウントに切り替えて、もう一度接続してください。
app-another-sign-in-expired = 別のアカウントのサインインの有効期限が切れました。そのアカウントに切り替えて、もう一度接続してください。
app-portable-unguarded = Nimbraはこのドライブ上のフォルダーをあなた専用にできませんでした。このPCを使うほかの人も、開いたり変更したりできます。
app-microsoft-expired = Microsoftのサインインの有効期限が切れました。続けるには、もう一度サインインしてください。
app-password-refused = サーバーがこのアカウントのパスワードを受け付けなくなりました。続けるには、もう一度サインインしてください。
app-token-refused = サーバーがこのアカウントのAPIトークンを受け付けなくなりました。続けるには、もう一度サインインしてください。
app-google-expired = Googleのサインインの有効期限が切れました。続けるには、もう一度接続してください。

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
       *[other] { $n }件を完全に削除しますか？
    }
app-delete-forever-body = サーバーから完全に削除されます。この操作は取り消せません。
app-delete-forever = 完全に削除
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = { $name }を許可しますか？
app-allow-assistant-body = { $name }がNimbraのアシスタントツールを使おうとしています。アクセスできるのは「設定 › MCPアシスタント」でオンにしたアカウントだけで、何かを送信する前には必ずNimbraが確認します。読み取られたメールは、そのアシスタントの提供元に送られます。
app-allow-assistant = 許可
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = { $name }の代わりに送信しますか？
app-assistant-send-body = { $name }が{ $account }から送るメッセージを作成しました。そのまま送信するか、先に編集してください。送信後も数秒間は取り消せます。
app-assistant-send = 送信
app-assistant-edit = 編集
app-assistant-send-new = 新規
app-assistant-send-from = 差出人
app-assistant-send-to = 宛先
app-assistant-send-cc = Cc
app-assistant-send-bcc = Bcc
app-assistant-send-subject = 件名
app-assistant-send-files = ファイル
app-assistant-delete-title = この下書きを削除しますか？
app-assistant-send-unknown = { $people } にメールを送ったことはありません。
app-assistant-send-in = { $n } 秒後に送信
app-assistant-sending = { $name }の代わりに送信中…
app-assistant-unsent = 送信されていません。下書きは「下書き」に残っています。
# Edit was pressed on an assistant's message while another one is being written in Nimbra.
app-assistant-edit-busy = 先にNimbraで開いているものを終えるか閉じてから、このメッセージを編集してください。
# Edit was pressed on it, but its draft had been changed meanwhile: the composer shows that one.
app-assistant-edit-changed = この下書きは、その間に変更されました。表示しているのは現在の内容で、会話の中で加えた変更は含まれていません。
# In the command palette, while an assistant's question waits in its own window: goes to it.
app-assistant-answer = アシスタントの質問に答える
# How many people a message goes to, over a list too long to show whole. { $n } is 4 or more.
app-assistant-send-people =
    { $n ->
       *[other] 受信者{ $n }人
    }
app-assistant-filter-title = { $name }によるフィルタの追加を許可しますか？
app-assistant-filter-body = { $name }が{ $account }にこのフィルタを追加しようとしています。今後、そこに届く新着メールを振り分けます。「設定 › フィルタ」で変更できます。
app-assistant-filter-delete-title = { $name }によるフィルタの削除を許可しますか？
app-assistant-filter-delete-body = { $name }が{ $account }からこのフィルタを削除しようとしています。振り分け済みのメールは今の場所に残ります。
# An assistant asks to set up a smart mailbox or change a setting, which is shown below.
# { $name } is the assistant.
app-assistant-smart-title = { $name }によるスマートメールボックスの追加を許可しますか？
app-assistant-smart-body = { $name }がサイドバーにこのスマートメールボックスを追加しようとしています。メールを一覧表示するだけで、何も移動しません。
app-assistant-smart-add = スマートメールボックスを追加
app-assistant-smart-change-title = { $name }によるスマートメールボックスの変更を許可しますか？
# { $mailbox } is the name it has now.
app-assistant-smart-change-body = { $name }が「{ $mailbox }」を次のように変更しようとしています。
app-assistant-smart-delete-title = { $name }によるスマートメールボックスの削除を許可しますか？
app-assistant-smart-delete-body = { $name }がこのスマートメールボックスを削除しようとしています。表示されているメールは今の場所に残ります。
# Before what else a smart mailbox lists: "Include messages from Trash".
app-assistant-smart-also = 追加条件
app-assistant-change = 変更
app-assistant-setting-title = { $name }による設定の変更を許可しますか？
app-assistant-setting-body = { $name }がこの設定を変更しようとしています。「設定」で元に戻せます。
app-assistant-setting = 設定
app-assistant-setting-now = 現在
# Before the value the setting would have.
app-assistant-setting-then = 変更後
app-assistant-setting-on = オン
app-assistant-setting-off = オフ
app-assistant-suggest-title = { $name }によるこの下書きへの変更の提案を許可しますか？
app-assistant-suggest-body = { $name }が{ $account }の「{ $subject }」への変更を提案しようとしています。変更はメッセージの中で承認または却下できます。Nimbraを終了するまで、{ $name }はこの下書きに入力した内容を読み、再び提案できます。
app-assistant-settings-title = { $n ->
        [1] { $name }による設定の変更を許可しますか？
       *[other] { $name }による { $n } 件の設定の変更を許可しますか？
    }
app-assistant-settings-body = { $n ->
        [1] { $name }がこの設定を変更しようとしています。「設定」で元に戻せます。
       *[other] { $name }がこれらの設定をまとめて変更しようとしています。「設定」で元に戻せます。
    }
# A setting's value now, then the one an assistant would give it: "Off → On".
app-assistant-settings-change = { $from } → { $to }
# In place of a value: there is none, such as an action with no keys.
app-assistant-settings-none = なし
# A keyboard shortcut an assistant would change. $action is what it does ("Archive").
app-assistant-settings-shortcut = ショートカット：{ $action }
app-assistant-settings-hide-sidebar = サイドバーを非表示
app-assistant-settings-hidden-mailboxes = 非表示のメールボックス
app-full-access-title = もう1つ許可が必要です
app-full-access-body = 完全に削除するには、Googleのメールへのフルアクセスが必要です。Nimbraは必要になるまでこの許可を求めません。許可するためにブラウザでGoogleが開きます。許可するまで何も削除されません。
app-full-access-continue = ブラウザで続ける
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] 迷惑メールを空にしますか？
       *[trash] ゴミ箱を空にしますか？
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [1] 迷惑メール内のすべてがサーバーから完全に削除されます。この操作は取り消せません。
           *[other] { $n }個すべてのアカウントで、迷惑メール内のすべてがサーバーから完全に削除されます。この操作は取り消せません。
        }
       *[trash] { $n ->
            [1] ゴミ箱内のすべてがサーバーから完全に削除されます。この操作は取り消せません。
           *[other] { $n }個すべてのアカウントで、ゴミ箱内のすべてがサーバーから完全に削除されます。この操作は取り消せません。
        }
    }
app-empty-bin = { $bin ->
        [spam] 迷惑メールを空にする
       *[trash] ゴミ箱を空にする
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = 「{ $name }」を削除しますか？
app-delete-folder-body = このアカウントのサーバー上のフォルダです。中のメールも一緒に削除されます。
app-delete-label-body = ラベルはGmailから削除されます。ラベルが付いていたメールはそのまま残ります。
# A label of a JMAP account (Fastmail): its server, not Gmail. “Done” is app-view-done.
app-delete-jmap-label-body = ラベルはメールサーバーから削除されます。このラベルだけにあるメールは「完了」に移動し、それ以外はそのまま残ります。
app-delete-proton-label-body = ラベルはProton Mailから削除されます。ラベルが付いていたメールはそのまま残ります。
app-delete-proton-folder-body = フォルダはProton Mailから削除されます。中のメールは「すべてのメール」に残ります。
# A tag of an IMAP account (a keyword on its messages).
app-delete-tag-body = タグはメールサーバー上のメールから外されます。メールはそのまま残ります。
app-delete-folder = フォルダを削除
app-delete-label = ラベルを削除
app-delete-tag = タグを削除
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [1] このアカウントから削除されます：
       *[other] { $n }個のアカウントにあります。削除するアカウントを選んでください：
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = もう一度サインイン
app-status-sign-in = サインイン
app-status-microsoft-ended = Microsoftがこのアカウントのサインインを終了しました。もう一度サインインするために、ブラウザでMicrosoftが開きます。
app-status-waiting-microsoft = Microsoftを待っています
app-status-waiting-google = Googleを待っています
app-status-finish-in-browser = ブラウザでサインインを完了してから、ここに戻ってきてください。
app-status-google-app-password = Googleがこのアカウントのアプリパスワードを受け付けなくなりました。新しいアプリパスワードでもう一度サインインしてください。
app-status-jmap-password = サーバーがこのアカウントのパスワードを受け付けなくなりました。もう一度サインインするか、サーバーが発行している場合はアプリパスワードかAPIキーを使ってください。
app-status-jmap-token = サーバーがこのアカウントのAPIトークンを受け付けなくなりました。新しいトークンでもう一度サインインしてください。
app-status-own-servers = メールサーバーがこのアカウントのパスワードを受け付けなくなりました。もう一度サインインするか、2段階認証を使っている場合はアプリパスワードを使ってください。
app-status-connect = 受信ボックスを接続
app-status-first-gmail = Googleアカウントのアプリパスワードを使ってGmailを、またはほかのアドレスを追加します。メールは暗号化され、この{ -device }に保存されます。
app-status-add-gmail = Gmailを追加
app-status-google = サインインするために、ブラウザでGoogleが開きます。Nimbraはメールを読んでアーカイブし、作成したメールを送信できます。メールを完全に削除するときは、先にGoogleに許可を求めます。
app-status-connect-gmail = Gmailを接続
app-status-failed = 問題が起きました
app-status-try-again = もう一度試す
app-status-waiting-secrets = { $os ->
        [macos] キーチェーンを待っています
        [windows] 資格情報マネージャーを待っています
       *[linux] キーリングを待っています
    }
app-status-fetching = 受信ボックスを取得しています
app-status-few-seconds = 数秒かかります。
app-welcome-private = Nimbraはプロバイダ経由でサインインします。メールは暗号化され、この{ -device }に保存されます。
app-status-other-address = 別のアドレスを使う
app-google-before = 以前Googleでサインインしましたか？
app-use-google-sign-in = Googleサインインを使う
app-google-stuck = Googleのページから進めませんか？
app-use-app-password = アプリパスワードを使う

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = 通知は正常に動作しています。
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
       *[other] ほかに{ $n }件の新着メッセージ
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = まだ返信がありません
app-mailbox-back-from-snooze = スヌーズから戻りました
# An account whose server has stopped answering, or several ("Work, Home +1"); { $time }
# is when it last answered: "9:41 PM", with the date when not today.
app-mailbox-last-updated = { $account }：最終更新 { $time }
# The same, when it has not answered since Nimbra started.
app-mailbox-not-checked = { $account }：新着メールを確認できませんでした
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = 下書きは削除されませんでした：{ $error }
app-mailbox-account-offline = そのアカウントはオフラインです。オンラインに戻ると変更が反映されます。

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = 送信元のアカウントを追加するか、代わりにレポートをコピーしてください。
app-diagnostics-composing = 作成中のメッセージを完了するか閉じてから、もう一度お試しください。
app-diagnostics-not-opened = メッセージを開けませんでした。代わりにレポートをコピーしてください。
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    何が起きましたか？そのとき何をしていましたか？{"\u000A"}{"\u000A"}{"\u000A"}診断レポートを添付しています。メール、アドレス、パスワードは含まれていません。

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = このMacの連絡先から、アドレスを候補に表示し、検索で人を見つけ、写真を表示します。どこにも送信されません。
app-contacts-restricted = このMacではApple連絡先を利用できません。
app-contacts-denied = Nimbraは連絡先の読み取りを許可されていません。システム設定で許可できます。
app-contacts-not-asked = Nimbraが連絡先を読み取るには、許可が必要です。
app-contacts-waiting = macOSがアクセスの許可を求めるのを待っています。
app-contacts-not-read = 連絡先を読み取れませんでした。
app-contacts-reading = 連絡先を読み取っています。
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] このMacにはメールアドレスのある連絡先がありません。
       *[other] メールアドレスのある連絡先：{ $count }件。
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = { $date }以降を保存済み
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
       *[other] メールを数えています：これまでに{ $count }件の会話
    }
# With conversations off, after the conversations: their messages one by one, listed
# before they download. { $n } is the count, for the plural; { $count } is the same
# count as shown ("12,350").
app-kept-listing-messages = { $n ->
       *[other] メッセージを一覧表示中：これまでに{ $count }件
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
       *[other] メールをダウンロード中：残り{ $count }件の会話
    }
app-kept-paused-offline = オフラインです
app-kept-paused-signed-out = サインアウトしました。続けるには再度サインインしてください
app-kept-paused-slow-down = サーバーから速度を落とすよう求められました
app-kept-paused-no-answer = サーバーが応答しません
app-kept-paused-daily-limit = 1日のダウンロード上限に達しました
app-kept-paused-retry = { $why }。{ $time }に再試行
app-kept-paused-retry-day = { $why }。{ $when }に再試行

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = ダウンロード

## The loading screen, while the first load waits for the server.

app-loading-slow = メールサーバーの応答に時間がかかっています。大きなメールボックスでは、初回に数分かかることがあります。Nimbraは自動的に再試行するので、操作は必要ありません。
app-loading-rate-limited = メールサービスから、少し速度を落とすよう求められました。自動的に再試行するので、操作は必要ありません。

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit), under app-cooldown-title. { $account } is its
# address.
app-cooldown-card = メールサービスの上限に達しました：{ $account }
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = { $time } 後に再試行
# The same, once the wait is over and it is being checked.
app-cooldown-now = 再試行中…
# The card's title, and the notification when that starts.
app-cooldown-title = 同期を一時停止しました
app-cooldown-body = { $account } がメールサービスの上限に達しました。Nimbraは { $time } 後に自動的に再試行します。

## For screen readers: the main window's panes.

# The list of conversations beside the sidebar.
app-list-a11y = 会話
app-file-window-failed = ファイルの選択画面を開けませんでした：{ $error }
