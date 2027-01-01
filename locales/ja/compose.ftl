# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = 新規メッセージ
compose-reply = 返信
compose-pill-draft = 下書き

# Fields
compose-from = 差出人
compose-from-tip = 別のアドレスから送信
compose-add-account = アカウントを追加
compose-to = 宛先
compose-cc = Cc
compose-bcc = Bcc
compose-subject = 件名
compose-body-placeholder = メッセージを入力…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Cc Bcc
compose-add-cc-bcc = CcとBccを追加
compose-hide-cc-bcc = CcとBccを隠す
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = アドレス欄を表示
compose-hide-addresses = アドレス欄を隠す
compose-moving-attachments = 添付ファイルを移動しています…

# The formatting toolbar (tooltips).
compose-format-bold = 太字
compose-format-italic = 斜体
compose-format-underline = 下線
compose-format-link = リンク
compose-format-bullets = 箇条書き
compose-format-numbers = 番号付きリスト
compose-format-quote = 引用
compose-format-clear = フォーマットを消去

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = ポップアウト
compose-dock = 会話の下に戻す
compose-open-window = 別ウインドウで開く
compose-close = 閉じる
compose-back-into-window = ウインドウに戻す

# Attachments
compose-attach = 添付
compose-attach-files = ファイルを添付
compose-preview-file = プレビュー
compose-remove-file = 削除
compose-files-fold = 1行で表示
compose-files-unfold = すべての添付ファイルを表示
compose-no-folders = フォルダは添付できません。先にZIPに圧縮してください。
compose-too-large = 添付ファイルは合計25 MBまでです。
compose-paste-picture-failed = 画像をペーストできませんでした。
compose-paste-file-failed = コピーしたファイルを読み込めませんでした。

# The bottom row: what is happening, and its buttons.
compose-status-sending = 送信中…
compose-status-saving = 保存中…
compose-status-saved = 下書きに保存しました
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = ローカルに保存しました
compose-status-sample = サンプルモード：何も送信されません。
# The account it would be sent from is signed out.
compose-status-signed-out = 送信するには、もう一度サインインしてください。
compose-status-drop = ここにファイルをドロップして添付します。
compose-discard-draft = 下書きを破棄
compose-send-later = あとで送信
compose-send-later-tip = Nimbraの起動中に、この{ -device }から送信されます
compose-send = 送信

# Asked when a composer with something written is closed.
compose-save-title = この下書きを保存しますか？
compose-save-detail = 下書きに保存してあとで仕上げるか、入力した内容を破棄します。
compose-discard = 破棄
compose-cancel = キャンセル
compose-save-draft = 下書きを保存

# Notices and errors
compose-draft-discarded = 下書きを破棄しました
compose-draft-saved = 下書きを保存しました
compose-desk-busy = 先にそのウインドウのメッセージを仕上げてから、こちらを戻してください。
compose-not-connected = そのアカウントはまだ接続されていません。しばらくしてからもう一度お試しください。
compose-sample-mode-drafts = サンプルモード：下書きは保存されません。
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = 下書きは保存されませんでした：{ $error }
compose-not-deleted = 下書きは削除されませんでした：{ $error }
compose-from-not-changed = 差出人は変更されませんでした：添付ファイルを読み込めませんでした（{ $error }）。
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = 「{ $subject }」に対応が必要です：{ $error }
compose-still-saving = その下書きはまだ保存中です。しばらくしてからもう一度お試しください。
compose-draft-deleted-elsewhere = この下書きは別のデバイスで削除されました。入力を続けると新しい下書きとして保存されます。
compose-draft-gone-on-send = 送信されませんでした：この下書きは別のデバイスで送信または削除されました。もう一度送信すると新しいメッセージとして送信されます。
compose-sent-elsewhere = このメッセージはすでに別のデバイスから送信されました。入力を続けると、変更は新しい下書きとして保存されます。
compose-forwarded-gone = 転送するメッセージがサーバー上にもうないため、その添付ファイルは削除されました。添付ファイルなしで送信するか、メッセージが今ある場所からもう一度転送してください。

# The editor (a web page inside the composer).
compose-editor-source-placeholder = 署名のHTMLをペーストまたは入力
compose-editor-signature-tip = 署名を選択
compose-editor-quote-remove = 引用を削除
compose-editor-signature-add = 署名を追加
compose-editor-signature-edited = 編集済み
compose-editor-quote-tip = 引用されたメッセージを表示
compose-editor-label = メッセージ
compose-editor-link-placeholder = リンクをペーストまたは入力して、{ $os ->
        [macos] return
       *[other] Enter
    }キーを押します
compose-smime-sign = 証明書で署名
compose-smime-signed = 証明書で署名済み
compose-smime-encrypt = 暗号化
compose-smime-encrypted = 受信者向けに暗号化済み
compose-smime-no-certificate = このメッセージは署名または暗号化が必要ですが、このアカウントの証明書がこの{ -device }にありません。両方をオフにするか、設定で証明書を読み込んでください。
compose-smime-missing =
    { $count ->
       *[other] { $addresses }宛てには暗号化できません。まだ証明書がありません。各アドレスから署名付きメッセージが届くと、証明書が手に入ります。
    }
compose-openpgp-sign = OpenPGP鍵で署名
compose-openpgp-signed = OpenPGP鍵で署名済み
compose-openpgp-attach-key = 自分の公開鍵を添付
compose-openpgp-key-attached = 公開鍵が添付されています
compose-openpgp-key-not-attached = 公開鍵を添付できませんでした。
compose-openpgp-no-key = このメッセージは署名または暗号化が必要ですが、このアカウントのOpenPGP鍵がこの{ -device }にありません。両方をオフにするか、設定で鍵を追加してください。
compose-openpgp-missing =
    { $count ->
       *[other] { $addresses }宛てには暗号化できません。まだOpenPGP鍵がありません。
    }
compose-openpgp-find =
    { $count ->
       *[other] 鍵を探す
    }
compose-openpgp-finding =
    { $count ->
       *[other] 鍵を探しています…
    }
compose-openpgp-none-on-domain =
    { $count ->
       *[other] 相手のドメインは鍵を公開していません。keys.openpgp.orgで検索できますが、誰の鍵を探したかがkeys.openpgp.orgに伝わります。
    }
compose-openpgp-none-on-server =
    { $count ->
       *[other] keys.openpgp.orgにも鍵がありません。相手に鍵を送ってもらうか、暗号化をオフにしてください。
    }
compose-openpgp-search-server = keys.openpgp.orgを検索
compose-openpgp-search-failed = 検索できませんでした：{ $error }
compose-openpgp-found = 鍵が見つかりました。暗号化して送信できます。
compose-format-undo = 元に戻す
compose-format-redo = やり直す
compose-format-font = フォント
compose-format-size = サイズ
compose-format-strikethrough = 取り消し線
compose-format-color = 文字色
compose-format-align = 配置
compose-format-outdent = インデントを減らす
compose-format-indent = インデントを増やす
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = 固定幅
compose-font-wide = 幅広
compose-font-narrow = 幅狭
compose-size-small = 小
compose-size-normal = 標準
compose-size-large = 大
compose-size-huge = 特大
compose-color-background = 背景色
compose-color-text = 文字色
compose-color-default = 既定の色
compose-align-left = 左揃え
compose-align-center = 中央揃え
compose-align-right = 右揃え
compose-editor-link-go = リンクを開く:
compose-editor-link-change = 変更
compose-editor-link-remove = 削除
compose-image-small = 小
compose-image-fit = 最適サイズ
compose-image-original = 元のサイズ
compose-image-full = 全幅
compose-image-beside = テキストの横
compose-image-inline = テキスト内
compose-image-alt = 代替テキスト
compose-image-alt-edit = 代替テキストを編集
compose-image-alt-placeholder = 画像が見えない人のために内容を説明してください
compose-image-remove = 削除
compose-forgot-attachment = 「{ $word }」と書かれていますが、何も添付されていません。ファイルを添付しますか？
compose-forgot-subject = このメッセージには件名がありません。
compose-add-subject = 件名を追加
compose-send-anyway = このまま送信
compose-attachment-words = 添付, 添付ファイル, 添付しました, 添付します
compose-answer-reply = 返信
compose-answer-reply-all = 全員に返信
compose-answer-forward = 転送
compose-answer-tip = 返信、全員に返信、または転送

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = メッセージ
compose-toolbar-a11y = 書式
compose-remove-recipient-a11y = { $address } を削除
compose-attachments-a11y = 添付ファイル
compose-suggestions-a11y = 候補
compose-signature-a11y = 署名
compose-quoted-a11y = 引用されたメッセージ
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }、{ $address }、{ $position } / { $count }
compose-suggestion-address-a11y = { $address }、{ $position } / { $count }

compose-editor-quote-failed = プレビューを表示できません。引用は送信されます。

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = テンプレート
compose-templates-search = テンプレートを検索
compose-templates-none = 保存済みのテンプレートはありません
compose-templates-none-yet = テンプレートはまだありません。「設定 › 作成」の「新規テンプレート」、またはメッセージの作成中に「テンプレートとして保存」で作成できます。
compose-templates-save = テンプレートとして保存…
compose-templates-manage = テンプレートを管理…
compose-templates-save-title = テンプレートとして保存
compose-templates-save-detail = 件名と本文を保存します。宛先、添付ファイル、署名、引用文は含まれません。
compose-templates-name = テンプレート名
# The name a template gets when none is typed.
compose-templates-untitled = 無題
compose-templates-replace = 置き換える
compose-templates-do-save = 保存
compose-templates-replaces = この名前のテンプレートはすでにあります。置き換えますか？
# Under the name field until a name already used is typed.
compose-templates-replace-how = 既存のテンプレートを置き換えるには、その名前を入力します。
compose-templates-saved = テンプレート「{ $name }」として保存しました
compose-templates-empty = テンプレートとして保存するには、本文に何か書いてください。
compose-templates-too-large = テンプレートには大きすぎます。画像を減らしてもう一度お試しください。
compose-templates-full = テンプレートは最大 { $n } 個までです。「設定 › 作成」で削除してください。
compose-templates-no-room = テンプレートの保存容量がいっぱいです。「設定 › 作成」で1つ削除してください。
compose-templates-taken = 同じ名前のテンプレートがすでにあります。
scam-reply-note = このメッセージは { $name } <{ $address }> から送られましたが、返信は { $reply } に送られます。これまでに書いたことのないアドレスです。
scam-reply-warned = 返信しようとしているメールは詐欺の可能性があります。返信は { $address } ではなく { $reply } に送られます。これまでに書いたことのないアドレスです。
scam-reply-instead = 代わりに { $address } に返信
