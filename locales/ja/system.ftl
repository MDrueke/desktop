# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = このビルドは自動でアップデートされません。
system-update-not-here-notice = このビルドは自動でアップデートされません。アップデートはnimbra.meからNimbraをダウンロードしてください。
system-update-checking = アップデートを確認中…
# Linux: while the system installs the newer version.
system-update-installing = アップデート中…
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version }の準備ができました。
system-update-available = Nimbra { $version }が利用可能です。
system-update-current = Nimbraは最新です。
system-update-check-failed = アップデートを確認できませんでした。
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = アップデートを確認できませんでした：{ $error }。
system-update-install-failed = アップデートできませんでした。
system-update-install-failed-notice = Nimbraをアップデートできませんでした：{ $error }。
# The update's card.
system-update-card-checking = アップデートを確認中…
system-update-card-current = すでに最新です
system-update-card-ready = Nimbra { $version }の準備ができました。再起動してアップデートしてください。

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = アップデートのバージョンが正しくありません
system-update-error-not-ours = アップデートがNimbraのリリースのものではありません
system-update-error-no-checksum = アップデートに有効なチェックサムがありません
system-update-error-not-here = このビルドは自動でアップデートされません
system-update-error-not-bundle = Nimbra.appから実行されていません
system-update-error-asking = 最新バージョンの問い合わせ中
system-update-error-reading = 最新バージョンの読み込み中
system-update-error-no-folder = フォルダがありません
system-update-error-folder = { $folder }ではNimbraを自動でアップデートできません
system-update-error-no-home = ホームフォルダがありません
system-update-error-making-folder = アップデート用フォルダの作成中
system-update-error-too-large = アップデートが大きすぎます
system-update-error-damaged = アップデートが破損しています（チェックサムの不一致）
system-update-error-not-signed = アップデートがNimbraによって署名されていません
system-update-error-not-notarized = アップデートが公証されていません
system-update-error-wrong-version = アップデートがバージョン{ $version }ではありません
system-update-error-quarantine = アップデートの検疫属性の解除中
system-update-error-system-installs = このシステムはアップデートを自動でインストールします
system-update-error-downloading = アップデートのダウンロード中
system-update-error-saving = アップデートの保存中
system-update-error-not-deb = アップデートをインストールできるのは.debでインストールしたNimbraのみです
system-update-error-reaching-system = システムへの接続中
system-update-error-not-in-source = Nimbra { $version }はまだパッケージソースにありません。数分後にもう一度お試しください
system-update-error-not-installed = システムがNimbra { $version }をインストールしませんでした
system-update-error-no-packagekit = PackageKitを利用できません（{ $error }）。「ソフトウェアの更新」からNimbraをアップデートしてください
system-update-error-asking-packagekit = PackageKitへの問い合わせ中
system-update-error-listening-packagekit = PackageKitの応答待ち中
system-update-error-asking-packagekit-to = PackageKitへの{ $method }の要求中
system-update-error-reading-packagekit = PackageKitの読み込み中
system-update-error-unfinished = システムがアップデートを完了しませんでした
system-update-error-packagekit-stopped = アップデートの完了前にPackageKitが停止しました
system-update-error-reaching-packagekit = PackageKitへの接続中

# A mailto: link opened from another app.
system-mailto-invalid = このメールリンクは無効です。
system-mailto-busy = 作成中のメッセージを完了するか閉じてから、もう一度リンクを開いてください。
system-link-not-found = そのメールはお使いのアカウントに見つかりませんでした。
system-link-not-understood = Nimbra はそのリンクを開けません。
system-eml-unreadable = Nimbra は { $name } を開けません。Nimbra が読み取れるメールではありません。
system-eml-too-big = { $name } はメールとして開くには大きすぎます。

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = 開く
system-notification-archive = アーカイブ
system-notification-mark-read = 既読にする
system-notification-trash = 削除
system-notification-mark-read-failed = メッセージを既読にできませんでした。
system-notification-archive-failed = メッセージをアーカイブできませんでした。
system-notification-trash-failed = メッセージを削除できませんでした。
system-notification-code-copied = 確認コードをコピーしました
system-notification-code-failed = コードをコピーできませんでした。

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] キーチェーンの鍵を読み取れないため、未送信のメールを保存できません。もう一度終了すると、メールは失われます。
        [windows] 資格情報マネージャーの鍵を読み取れないため、未送信のメールを保存できません。もう一度終了すると、メールは失われます。
       *[linux] キーリングの鍵を読み取れないため、未送信のメールを保存できません。もう一度終了すると、メールは失われます。
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = ログイン時に開く機能は、Nimbra.appから使えます。
system-login-item-needs-macos-13 = ログイン時に開くには、macOS 13以降が必要です。
system-login-item-unavailable = ログイン時に開く機能は利用できません。
system-login-item-refused-macos = macOSがNimbraのログイン時の起動を許可しませんでした。「システム設定 › 一般 › ログイン項目」を確認してください。
system-login-item-off-failed = ログイン時に開く設定をオフにできませんでした。
system-login-item-macos-only = ログイン時に開く機能は、現在macOSでのみ利用できます。
# Linux.
system-login-item-no-settings-folder = 設定フォルダが見つかりませんでした。
system-login-item-no-program = Nimbraのプログラムファイルが見つかりませんでした。
system-login-item-save-failed = ログイン項目を保存できませんでした。

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Nimbraはこのデスクトップにインストールされていません。
system-mail-app-failed = Nimbraをデフォルトのメールアプリにできませんでした。

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = 未読{ $n }件

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. NimbraはGNU General Public License v3.0以降のフリーソフトウェアであり、一切の保証はありません。ソースコードは下のリンクにあります。GPUIをはじめ、それぞれのライセンスに基づくオープンソースのライブラリで作られています。
system-about-source-code = ソースコード
system-about-license = ライセンス
system-about-changelog = 変更履歴

# A mailbox that took more than a minute to load.
system-checking-too-slow = メールサーバーの応答に時間がかかりすぎました。再読み込みしてもう一度お試しください。

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Nimbraを開く
tray-check = 新着メールを確認
tray-quit = Nimbraを終了
tray-still-running = Nimbraは動作中です
tray-still-running-detail = 新着メールを確認して通知します。もう一度Nimbraを開くとウインドウが戻ります。終了するには、ウインドウで{ -mod }Qを押します。
