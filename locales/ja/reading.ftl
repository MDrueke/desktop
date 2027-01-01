# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = 完了
reading-delete = 削除
reading-mark-done = 完了にする
reading-snooze = スヌーズ
reading-star = スターを付ける
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = 既読
reading-word-unread = 未読
reading-word-move = 移動
reading-remove-star = スターを外す
reading-labels = ラベル
reading-tags = タグ
reading-move-to = 移動
reading-move-to-trash = ゴミ箱に入れる
# In Drafts, the trash button deletes the draft.
reading-discard-draft = 下書きを破棄
reading-more-actions = その他のアクション
reading-back-to-list = リストに戻る
reading-toggle-list = メッセージリストを表示/非表示
reading-edit-draft = 下書きを編集
reading-edit-draft-tip = この下書きをエディタで開く
reading-previous-thread = 前の会話
reading-next-thread = 次の会話

# The bar that finds words in the open conversation.
reading-find-placeholder = この会話内を検索
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } / { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } / { $total }+
reading-find-none = 一致する項目はありません
reading-find-previous = 前の一致
reading-find-next = 次の一致
reading-find-close = 閉じる
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = 折りたたまれたテキスト内の一致を表示

## A message's header

reading-reply-to-message = このメッセージに返信
reading-reply-all-to-message = このメッセージに全員返信
reading-forward-message = このメッセージを転送
reading-text-size = 文字サイズ
reading-message-actions = このメッセージのその他のアクション
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = { $when }まで
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = 宛先：{ $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = 宛先：{ $first }、{ $second }、ほか{ $n }人
reading-to-you = 宛先：自分
reading-to-undisclosed = 宛先：非公開の受信者
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = 自分
# The sender, when it is one of the user's own addresses without a name.
reading-me = 自分

## The details card under a message's header

reading-field-from = 差出人
reading-field-to = 宛先
reading-field-cc = Cc
reading-field-reply-to = 返信先
reading-field-date = 日付
# The header as text, copied by "Copy all": one line each.
reading-copied-from = 差出人：{ $value }
reading-copied-to = 宛先：{ $value }
reading-copied-cc = Cc：{ $value }
reading-copied-reply-to = 返信先：{ $value }
reading-copied-date = 日付：{ $value }
# A pill beside the user's own address.
reading-you = 自分
reading-copied = コピーしました
reading-copy-all = すべてコピー
reading-copy-address = アドレスをコピー
reading-copy-date = 日付をコピー
reading-code = 確認コード
reading-copy-code = コードをコピー

## Attachments

reading-quick-look = クイックルック
reading-show-in-folder = フォルダで表示
reading-add-to-calendar = カレンダーに追加
reading-event-all-day = 終日
reading-event-range = { $start } – { $end }
reading-event-cancelled = キャンセル済み
reading-event-join = 参加
reading-event-copy-phone = 番号をコピー
reading-saved = 保存済み
reading-save-ask = 保存…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = { $folder }に保存しました
reading-save-to = { $folder }に保存
reading-save-all = すべて保存
reading-save-picked = { $n }個を保存
reading-files-dragged = { $n ->
   *[other] { $n }個のファイル
}
reading-save-all-to = すべてを「{ $folder }」に保存
reading-drag-not-ready = { $name } はまだダウンロード中です。少ししてからもう一度ドラッグしてください。
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = ファイル
reading-attachments-need-account = 添付ファイルを扱うには、接続済みのアカウントが必要です。
reading-preview-failed = ファイルをプレビューできませんでした：{ $error }
reading-save-failed = 添付ファイルを保存できませんでした：{ $error }
reading-ask-save-failed = 保存先を確認できませんでした：{ $error }
reading-download-failed = 添付ファイルを取得できませんでした：{ $error }
reading-image-failed = 画像を取得できませんでした：{ $error }
reading-open-not-what-it-says = この添付ファイルは名前と中身が一致しないため、開きませんでした。
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder }が見つからないため、ダウンロードに保存しました。

## The thread

reading-remove-label = ラベルを外す
reading-remove-tag = タグを外す
reading-in-trash-own-server = ゴミ箱にあります。一定期間後にメールサーバーが削除する場合があります。
reading-in-trash-gmail = ゴミ箱にあります。30日後にGmailが完全に削除します。
reading-restore = 復元
reading-in-spam = このメッセージは迷惑メールにあります。リンクや添付ファイルに注意してください。
reading-not-spam = 迷惑メールではない
reading-unsubscribe = 登録解除
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = 登録解除のためにブラウザで{ $host }を開きます
reading-unsubscribe-opens-page = 登録解除のためにブラウザでリストのページを開きます
reading-unsubscribe-prepares = 送信用の登録解除メールを用意します
reading-unsubscribe-invalid = このリストの登録解除アドレスは無効です。
reading-unsubscribe-busy = 作成中のメッセージを完了するか閉じてから、もう一度「登録解除」をクリックしてください。
reading-unsubscribe-asks = ページを開かずに{ $host }へ登録解除を依頼します
reading-unsubscribed = 登録解除済み
reading-unsubscribe-sent = { $host }に登録解除を依頼しました。
reading-unsubscribe-refused = { $host }はリクエストを受け付けませんでした。もう一度「登録解除」をクリックするとページが開きます。
reading-expand-all = すべて展開
reading-collapse-all = すべて折りたたむ
# The button on a reply's quoted history.
reading-quoted-show = 省略された内容を表示
reading-quoted-hide = 展開した内容を隠す
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
       *[other] ゴミ箱以外のメッセージ{ $n }件
    }
reading-aside-not-in-spam =
    { $n ->
       *[other] 迷惑メール以外のメッセージ{ $n }件
    }
reading-aside-deleted =
    { $n ->
       *[other] 削除済みのメッセージ{ $n }件
    }
reading-aside-in-spam =
    { $n ->
       *[other] 迷惑メール内のメッセージ{ $n }件
    }
reading-aside-in-trash-or-spam =
    { $n ->
       *[other] ゴミ箱または迷惑メール内のメッセージ{ $n }件
    }
reading-aside-show = 表示
reading-message-deleted = 削除済み
reading-message-in-spam = 迷惑メール内
reading-message-draft = 下書き
reading-aside-hide = 隠す
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
       *[other] 非表示のメッセージ{ $n }件
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = 差出人：{ $names }
reading-senders-two = { $a }、{ $b }
reading-senders-three = { $a }、{ $b }、{ $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
       *[other] { $a }、{ $b }、ほか{ $n }人
    }

## A message's body

reading-long-message = このメッセージは長いため、残りは表示されていません。
reading-show-whole-message = メッセージ全体を表示
reading-images-hidden = プライバシー保護のため、リモート画像は非表示になっています。
reading-load-images = 画像を読み込む
reading-images-off = リーダー表示では画像が非表示になっています。
reading-show-images = 画像を表示
reading-images-shown = リーダー表示で画像を表示しています。
reading-hide-images = 画像を非表示
reading-images-always-from = { $sender } は常に読み込む
reading-images-unverified = Nimbra はこの送信者を確認できませんでした。
reading-images-failed = このメールは送信者の確認に合格しなかったため、画像は自動では読み込まれません。
# An image that is not shown, with its description.
reading-image-alt = 画像：{ $alt }
reading-no-content = 内容なし
reading-load-failed = このメッセージを読み込めませんでした。
reading-message-gone = このメッセージはサーバー上にもうありません。
reading-show-failed = このメッセージを表示できませんでした。
reading-try-again = もう一度試す
# The AI summary over a thread, and how many messages it sums up.
reading-brief = 要約
reading-brief-from =
    { $n ->
       *[other] { $n }件のメッセージから
    }

## Notices

reading-no-html = このメッセージには表示できるHTML版がありません。
reading-original-unavailable = このシステムではオリジナル表示を利用できません。
reading-still-loading = メッセージをまだ読み込み中です。しばらくしてからもう一度お試しください。

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = { $date }にNimbraからプリント
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
       *[other] 会話 · { $n }件のメッセージ
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = メッセージ { $place }/{ $n }
reading-print-message = メッセージ
reading-print-no-subject = （件名なし）
# Who a printed message went to; { $names } is a list of names.
reading-print-to = 宛先：{ $names }
reading-print-cc = Cc：{ $names }
reading-print-opened-pdf = このデスクトップには印刷ダイアログがないため、PDF として開きました。そこから印刷してください。
reading-print-failed = 印刷の準備ができませんでした。しばらくしてからもう一度お試しください。

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = このメッセージは大きすぎるため、ここには表示できません。

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = 署名済み
reading-smime-signed-encrypted = 署名・暗号化済み
reading-smime-unverified = 署名未検証
reading-smime-mismatch = 署名者が不一致
reading-smime-invalid = 署名が無効
reading-smime-encrypted = 暗号化済み
reading-smime-locked = 復号できません
reading-smime-trusted-detail = 署名は有効で、証明書は信頼されています。メッセージは署名後に変更されていません。
reading-smime-unverified-detail = 署名は有効ですが、証明書の発行元はこの{ -device }で信頼されていません。
reading-smime-mismatch-detail = 署名は有効ですが、証明書は差出人とは別のアドレスのものです。
reading-smime-invalid-detail = メッセージが署名後に変更されたか、署名が破損しています。
reading-smime-encrypted-detail = このメッセージはあなた宛てに暗号化され、この{ -device }で復号されました。
reading-smime-locked-detail = このメッセージは、この{ -device }にない証明書宛てに暗号化されています。読むには、設定で証明書を読み込んでください。
reading-openpgp-unverified = 署名済み、鍵は未検証
reading-openpgp-trusted-detail = 署名は有効で、このOpenPGP鍵はあなたが検証済みです。メッセージは署名後に変更されていません。
reading-openpgp-unverified-detail = 署名は有効です。鍵が差出人のものか確かめるには、フィンガープリントを差出人と照合してから、設定で検証済みにしてください。
reading-openpgp-mismatch-detail = 署名は有効ですが、OpenPGP鍵は差出人とは別のアドレスのものです。
reading-openpgp-locked-detail = このメッセージはOpenPGPで暗号化されています。読むには、設定でOpenPGP鍵を追加してください。
reading-openpgp-changed = { $address }のOpenPGP鍵が変更されました。信頼する前に、新しいフィンガープリントが本人のものか相手に確認してください。
reading-openpgp-changed-before = 変更前: { $fingerprint }
reading-openpgp-changed-now = 現在: { $fingerprint }
reading-openpgp-attached-key = このメッセージにはOpenPGP鍵が添付されています。追加すると、その持ち主に暗号化したメールを送れます。
reading-openpgp-add-key = 鍵を追加
reading-openpgp-key-added = { $address }のOpenPGP鍵を追加しました。
reading-openpgp-key-not-added = その鍵を追加できませんでした。

reading-view-eml = ソースを表示
reading-source-title = メッセージのソース
reading-source-tab-full = メッセージ全体
reading-source-tab-headers = ヘッダー
reading-source-copy-eml = ソースをコピー
reading-source-copy-headers = ヘッダーをコピー
reading-source-save-eml = ソースを保存
reading-source-loading = ソースを読み込んでいます…
reading-source-unavailable = このメッセージのソースは利用できません。
reading-source-failed = ソースを読み込めませんでした: { $error }
reading-source-truncated = 表示を軽快に保つため、最初の 256 KB のみ表示しています。全体には「ソースをコピー」または「ソースを保存」を使ってください。
reading-source-too-large = このメッセージは 10 MB を超えるため、クリップボードにコピーしませんでした。「ソースを保存」を使ってください。
reading-source-copied = ソースをコピーしました
reading-source-saved = { $name } を保存しました
notes-add = メモを追加
notes-edit = メモを編集
notes-placeholder = 自分用のメモを書く…
notes-save = メモを保存
notes-delete = メモを削除
notes-deleted = メモを削除しました


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = あとで返信
reply-later-remove = 「あとで返信」から外す
reply-later-added = { $n ->
    [1] 「あとで返信」に追加しました
   *[other] { $n }件を「あとで返信」に追加しました
}
reply-later-removed = { $n ->
    [1] 「あとで返信」から外しました
   *[other] { $n }件を「あとで返信」から外しました
}
# Over the pile's list.
reply-later-count = { $n ->
   *[other] 未返信 { $n }件
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = まとめて返信
reply-later-skip = スキップ
reply-later-stop = 終了
reply-later-all-answered = すべて返信しました
reply-later-empty-title = 返信待ちはありません
reply-later-empty-line = 「あとで返信」に入れた会話がここに並びます。

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = { $sender } からのメッセージ、{ $when }
reading-message-draft-a11y = { $sender } の下書き、{ $when }
reading-attachments-a11y = 添付ファイル
reading-more-files = 他{ $n }件
reading-more-files-a11y =
    { $n ->
       *[other] 添付ファイルをあと{ $n }件表示
    }
reading-labels-a11y = ラベル

reading-also-in = { $accounts } にもあります

screener-ask = { $name }から初めてのメールです。今後のメールを受け入れますか？
screener-yes = 受け入れる
screener-no = ブロック
screener-yes-tip = 受け入れる：今後のメールは受信ボックスに届きます
screener-no-tip = ブロック：今後のメールは「ブロック中」に入ります
screener-let-in = { $name }からのメールが受信ボックスに届くようになりました
screener-offline = オフラインです。送信者をブロックするには、接続が必要です。
screener-not-saved = この設定を変更できませんでした。
scam-careful = このメールには注意してください。
scam-title = このメッセージは詐欺の可能性があります
scam-title-company = { $company } からのメールではない可能性があります
scam-look-alike = このメッセージは { $domain } から届きました。{ $like } に似ていますが、別のサイトです。
scam-name-in-domain = このメッセージは { $domain } から届きました。{ $like } の名前を使っていますが、別のサイトです。
scam-other-ending = このメッセージは { $like } ではなく { $domain } から届きました。
scam-claims-company = 差出人名は「{ $name }」ですが、メッセージは { $domain } から届きました。
scam-personal-mailbox = 差出人名は「{ $name }」ですが、メッセージは個人のメールアドレス { $address } から届きました。
scam-unreadable-sender = 差出人名は「{ $name }」ですが、アドレスを読み取れません。
scam-hosted-page = リンク先の { $opens } は、誰でもページを作れるサービスです。
scam-link-mismatch = { $shown } と表示されたリンクが、実際には { $opens } を開きます。
scam-link-look-alike = { $shown } と表示されたリンクが、実際には { $opens } を開きます。同じサイトに見えるだけです。
scam-opens-look-alike = { $like } に似せて作られた { $opens } を開くリンクがあります。
scam-number-link = 数字だけのアドレス { $opens } を開くリンクがあります。
scam-known-name = { $name } からのメールは通常 { $usual } から届きますが、これは { $address } からです。
scam-failed-checks = { $domain } からのメッセージとされていますが、それを証明する確認に失敗しました。
scam-address-in-name = 差出人名に、本人のものではないメールアドレスが表示されています：{ $name }
scam-risky-file = ファイル { $name } はコンピュータに害を与える可能性があります。
scam-replies-elsewhere = 返信は別のアドレス { $address } に送られます。
scam-first-from-domain = { $domain } からメールが届くことは普段ありません。
scam-nameless = メッセージは { $domain } から届きましたが、リンク先は { $opens } で、本文にはどちらの名前もありません。
scam-hidden-text = このメッセージには大量のテキストが隠されています。迷惑メールフィルタをすり抜ける手口です。
scam-impossible-address = 差出人のアドレス { $address } は実在しえないものです。
scam-odd-letters = 「{ $text }」に、見えない文字や紛らわしい文字が隠されています。
scam-your-name = 差出人名はあなたの名前 { $name } ですが、メッセージは別の場所から届きました。
scam-mailbox-notice = あなたのメールボックスに関するメッセージですが、メールプロバイダが送ったことを示すものがありません。
scam-greets-by-address = あなたの名前ではなく、メールアドレスで呼びかけています。
scam-only-picture = このメッセージは画像だけで、誰が送ったかを証明するものがありません。
scam-to-spam = 迷惑メールに移動
scam-trust = この差出人を信頼
scam-link-title = このリンクは別の場所を開きます
scam-link-detail = { $shown } と表示されていますが、リンクは { $opens } を開きます。
scam-link-stay = 開かない
scam-link-open = それでも開く

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = { $name } とのやり取り
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = すべて表示
reading-person-none = ほかの会話はありません
reading-person-about = 差出人について
reading-person-count =
    { $n ->
       *[other] ほかの会話 { $n } 件
    }
reading-person-count-over = ほかの会話 { $n } 件以上
reading-person-show-in = 常に表示する場所
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }：{ $text }
