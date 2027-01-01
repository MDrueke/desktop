# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = 完成
reading-delete = 刪除
reading-mark-done = 標示為完成
reading-snooze = 延後
reading-star = 加上星號
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = 已讀
reading-word-unread = 未讀
reading-word-move = 移動
reading-remove-star = 移除星號
reading-labels = 標籤
reading-tags = 標記
reading-move-to = 移到
reading-move-to-trash = 移到垃圾桶
# In Drafts, the trash button deletes the draft.
reading-discard-draft = 捨棄草稿
reading-more-actions = 更多動作
reading-back-to-list = 返回列表
reading-toggle-list = 顯示或隱藏郵件列表
reading-edit-draft = 編輯草稿
reading-edit-draft-tip = 在編輯器中打開此草稿
reading-previous-thread = 上一個對話
reading-next-thread = 下一個對話

# The bar that finds words in the open conversation.
reading-find-placeholder = 在此對話中尋找
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } / { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } / { $total }+
reading-find-none = 沒有相符項目
reading-find-previous = 上一個相符項目
reading-find-next = 下一個相符項目
reading-find-close = 關閉
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = 顯示摺疊文字中的相符項目

## A message's header

reading-reply-to-message = 回覆此郵件
reading-reply-all-to-message = 全部回覆此郵件
reading-forward-message = 轉寄此郵件
reading-text-size = 文字大小
reading-message-actions = 此郵件的更多動作
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = 至 { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = 寄給 { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = 寄給 { $first }、{ $second } 及其他 { $n } 人
reading-to-you = 寄給你
reading-to-undisclosed = 寄給未公開的收件人
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = 我
# The sender, when it is one of the user's own addresses without a name.
reading-me = 我

## The details card under a message's header

reading-field-from = 寄件人
reading-field-to = 收件人
reading-field-cc = 副本
reading-field-reply-to = 回覆給
reading-field-date = 日期
# The header as text, copied by "Copy all": one line each.
reading-copied-from = 寄件人：{ $value }
reading-copied-to = 收件人：{ $value }
reading-copied-cc = 副本：{ $value }
reading-copied-reply-to = 回覆給：{ $value }
reading-copied-date = 日期：{ $value }
# A pill beside the user's own address.
reading-you = 你
reading-copied = 已拷貝
reading-copy-all = 全部拷貝
reading-copy-address = 拷貝地址
reading-copy-date = 拷貝日期
reading-code = 驗證碼
reading-copy-code = 拷貝驗證碼

## Attachments

reading-quick-look = 快速查看
reading-show-in-folder = 在資料夾中顯示
reading-add-to-calendar = 加入行事曆
reading-event-all-day = 全天
reading-event-range = { $start } – { $end }
reading-event-cancelled = 已取消
reading-event-join = 加入
reading-event-copy-phone = 複製號碼
reading-saved = 已儲存
reading-save-ask = 儲存…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = 已儲存至「{ $folder }」
reading-save-to = 儲存至「{ $folder }」
reading-save-all = 全部儲存
reading-save-picked = 儲存 { $n } 個
reading-files-dragged = { $n ->
   *[other] { $n } 個檔案
}
reading-save-all-to = 全部儲存至「{ $folder }」
reading-drag-not-ready = { $name } 仍在下載。請稍後再拖曳出來。
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = 檔案
reading-attachments-need-account = 附件需要已連線的帳號。
reading-preview-failed = 無法預覽檔案：{ $error }
reading-save-failed = 無法儲存附件：{ $error }
reading-ask-save-failed = 無法詢問儲存位置：{ $error }
reading-download-failed = 無法取得附件：{ $error }
reading-image-failed = 無法取得圖片：{ $error }
reading-open-not-what-it-says = 此附件的內容與其名稱不符，因此未開啟。
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = 找不到「{ $folder }」，因此已儲存至「下載項目」。

## The thread

reading-remove-label = 移除標籤
reading-remove-tag = 移除標記
reading-in-trash-own-server = 在垃圾桶中。你的郵件伺服器可能會在一段時間後將其刪除。
reading-in-trash-gmail = 在垃圾桶中。Gmail 會在 30 天後將其永久刪除。
reading-restore = 復原
reading-in-spam = 此郵件在垃圾郵件中。請小心其中的連結和附件。
reading-not-spam = 不是垃圾郵件
reading-unsubscribe = 取消訂閱
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = 在你的瀏覽器中打開 { $host } 以取消訂閱
reading-unsubscribe-opens-page = 在你的瀏覽器中打開郵件清單的頁面以取消訂閱
reading-unsubscribe-prepares = 為你準備一封取消訂閱的郵件以便寄出
reading-unsubscribe-invalid = 此郵件清單的取消訂閱地址無效。
reading-unsubscribe-busy = 請先完成或關閉你正在撰寫的內容，然後再按一次「取消訂閱」。
reading-unsubscribe-asks = 請求 { $host } 為你取消訂閱，無需打開其頁面
reading-unsubscribed = 已取消訂閱
reading-unsubscribe-sent = 已請求 { $host } 為你取消訂閱。
reading-unsubscribe-refused = { $host } 未接受請求。再按一次「取消訂閱」即可打開其頁面。
reading-expand-all = 全部展開
reading-collapse-all = 全部收合
# The button on a reply's quoted history.
reading-quoted-show = 顯示省略的內容
reading-quoted-hide = 隱藏展開的內容
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
       *[other] { $n } 封郵件不在垃圾桶中
    }
reading-aside-not-in-spam =
    { $n ->
       *[other] { $n } 封郵件不在垃圾郵件中
    }
reading-aside-deleted =
    { $n ->
       *[other] { $n } 封已刪除的郵件
    }
reading-aside-in-spam =
    { $n ->
       *[other] { $n } 封郵件在垃圾郵件中
    }
reading-aside-in-trash-or-spam =
    { $n ->
       *[other] { $n } 封郵件在垃圾桶或垃圾郵件中
    }
reading-aside-show = 顯示
reading-message-deleted = 已刪除
reading-message-in-spam = 在垃圾郵件中
reading-message-draft = 草稿
reading-aside-hide = 隱藏
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
       *[other] { $n } 封隱藏的郵件
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = 來自 { $names }
reading-senders-two = { $a } 和 { $b }
reading-senders-three = { $a }、{ $b } 和 { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
       *[other] { $a }、{ $b } 及其他 { $n } 人
    }

## A message's body

reading-long-message = 此郵件很長，因此未顯示其餘部分。
reading-show-whole-message = 顯示整封郵件
reading-images-hidden = 已隱藏遠端圖片以保護你的隱私。
reading-load-images = 載入圖片
reading-images-off = 閱讀器檢視中的圖片已隱藏。
reading-show-images = 顯示圖片
reading-images-shown = 閱讀器檢視中的圖片已顯示。
reading-hide-images = 隱藏圖片
reading-images-always-from = 一律載入 { $sender }
reading-images-unverified = Nimbra 無法驗證此寄件者。
reading-images-failed = 此郵件未通過其寄件者的驗證，因此其圖片不會自動載入。
# An image that is not shown, with its description.
reading-image-alt = 圖片：{ $alt }
reading-no-content = 沒有內容
reading-load-failed = 無法載入此郵件。
reading-message-gone = 此郵件已不在伺服器上。
reading-show-failed = 無法顯示此郵件。
reading-try-again = 再試一次
# The AI summary over a thread, and how many messages it sums up.
reading-brief = 摘要
reading-brief-from =
    { $n ->
       *[other] 根據 { $n } 封郵件
    }

## Notices

reading-no-html = 此郵件沒有可顯示的 HTML 版本。
reading-original-unavailable = 此系統無法使用原始檢視。
reading-still-loading = 郵件仍在載入中。請稍後再試一次。

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = { $date } 從 Nimbra 列印
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
       *[other] 對話 · { $n } 封郵件
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = 第 { $place } 封郵件，共 { $n } 封
reading-print-message = 郵件
reading-print-no-subject = （無主旨）
# Who a printed message went to; { $names } is a list of names.
reading-print-to = 寄給 { $names }
reading-print-cc = 副本 { $names }
reading-print-opened-pdf = 此桌面沒有列印對話框，已改以 PDF 開啟。請從那裡列印。
reading-print-failed = 無法準備要列印的頁面。請稍後再試一次。

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = 此郵件太大，無法在此顯示。

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = 已簽署
reading-smime-signed-encrypted = 已簽署並加密
reading-smime-unverified = 簽章未驗證
reading-smime-mismatch = 簽署者不符
reading-smime-invalid = 簽章無效
reading-smime-encrypted = 已加密
reading-smime-locked = 無法解密
reading-smime-trusted-detail = 簽章有效，且其憑證受信任。郵件自簽署後未經變更。
reading-smime-unverified-detail = 簽章有效，但其憑證來自這部{ -device }不信任的發行機構。
reading-smime-mismatch-detail = 簽章有效，但其憑證屬於另一個地址，而非寄件人的地址。
reading-smime-invalid-detail = 郵件在簽署後遭到變更，或簽章已損毀。
reading-smime-encrypted-detail = 這封郵件是為你加密的，並已在這部{ -device }上解密。
reading-smime-locked-detail = 這封郵件是為不在這部{ -device }上的憑證加密的。請在設定中輸入該憑證以閱讀郵件。
reading-openpgp-unverified = 已簽署，金鑰未驗證
reading-openpgp-trusted-detail = 簽章有效，且你已驗證這把 OpenPGP 金鑰。郵件自簽署後未經變更。
reading-openpgp-unverified-detail = 簽章有效。若要確認金鑰屬於寄件人，請與對方核對其指紋，然後在設定中將它標示為已驗證。
reading-openpgp-mismatch-detail = 簽章有效，但其 OpenPGP 金鑰屬於另一個地址，而非寄件人的地址。
reading-openpgp-locked-detail = 這封郵件以 OpenPGP 加密。請在設定中加入你的 OpenPGP 金鑰以閱讀郵件。
reading-openpgp-changed = { $address } 的 OpenPGP 金鑰已變更。在信任它之前，請向對方確認新指紋確實屬於對方。
reading-openpgp-changed-before = 之前：{ $fingerprint }
reading-openpgp-changed-now = 現在：{ $fingerprint }
reading-openpgp-attached-key = 這封郵件附有一把 OpenPGP 金鑰。加入後，即可寄加密郵件給其擁有者。
reading-openpgp-add-key = 加入金鑰
reading-openpgp-key-added = 已加入 { $address } 的 OpenPGP 金鑰。
reading-openpgp-key-not-added = 無法加入該金鑰。

reading-view-eml = 檢視原始檔
reading-source-title = 郵件原始檔
reading-source-tab-full = 完整郵件
reading-source-tab-headers = 郵件標頭
reading-source-copy-eml = 複製原始檔
reading-source-copy-headers = 複製郵件標頭
reading-source-save-eml = 儲存原始檔
reading-source-loading = 正在載入原始檔…
reading-source-unavailable = 此郵件沒有可用的原始檔。
reading-source-failed = 無法載入原始檔：{ $error }
reading-source-truncated = 為保持流暢，僅顯示前 256 KB。請使用「複製原始檔」或「儲存原始檔」取得完整郵件。
reading-source-too-large = 此郵件大於 10 MB，未複製到剪貼簿。請改用「儲存原始檔」。
reading-source-copied = 已複製原始檔
reading-source-saved = 已儲存 { $name }
notes-add = 新增備註
notes-edit = 編輯備註
notes-placeholder = 寫一則備註給自己…
notes-save = 儲存備註
notes-delete = 刪除備註
notes-deleted = 已刪除備註


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = 稍後回覆
reply-later-remove = 從「稍後回覆」移除
reply-later-added = { $n ->
    [1] 已加入「稍後回覆」
   *[other] 已將 { $n } 則加入「稍後回覆」
}
reply-later-removed = { $n ->
    [1] 已從「稍後回覆」移除
   *[other] 已將 { $n } 則從「稍後回覆」移除
}
# Over the pile's list.
reply-later-count = { $n ->
   *[other] { $n } 則待回覆
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = 依序回覆
reply-later-skip = 略過
reply-later-stop = 停止
reply-later-all-answered = 已全部回覆
reply-later-empty-title = 沒有待回覆的對話
reply-later-empty-line = 你放入「稍後回覆」的對話會在這裡等候。

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = 來自 { $sender } 的郵件，{ $when }
reading-message-draft-a11y = { $sender } 的草稿，{ $when }
reading-attachments-a11y = 附件
reading-more-files = 另外 { $n } 個
reading-more-files-a11y =
    { $n ->
       *[other] 顯示另外 { $n } 個附件
    }
reading-labels-a11y = 標籤

reading-also-in = 同時位於 { $accounts }

screener-ask = { $name } 第一次寫信給你。要接受其郵件嗎？
screener-yes = 接受
screener-no = 封鎖
screener-yes-tip = 接受：其郵件今後會進入收件匣
screener-no-tip = 封鎖：其郵件今後會進入「已封鎖」
screener-let-in = { $name } 現在可以寫信給你了
screener-offline = 你已離線。封鎖寄件人需要網路連線。
screener-not-saved = 無法更改此設定。
scam-careful = 請小心這封郵件。
scam-title = 此郵件可能是詐騙
scam-title-company = 此郵件可能並非來自 { $company }
scam-look-alike = 此郵件來自 { $domain }，看起來像 { $like }，但並不是同一個網站。
scam-name-in-domain = 此郵件來自 { $domain }，使用了 { $like } 的名稱，但並不是同一個網站。
scam-other-ending = 此郵件來自 { $domain }，而不是 { $like }。
scam-claims-company = 寄件者名稱是「{ $name }」，但郵件來自 { $domain }。
scam-personal-mailbox = 寄件者名稱是「{ $name }」，但郵件來自個人信箱 { $address }。
scam-unreadable-sender = 寄件者名稱是「{ $name }」，但其地址無法讀取。
scam-hosted-page = 有連結指向 { $opens }，任何人都可以在該服務上建立網頁。
scam-link-mismatch = 有連結顯示為 { $shown }，但實際打開 { $opens }。
scam-link-look-alike = 有連結顯示為 { $shown }，但實際打開 { $opens }，後者只是看起來像同一個網站。
scam-opens-look-alike = 有連結打開 { $opens }，該網站被做成類似 { $like } 的樣子。
scam-number-link = 有連結打開純數字地址 { $opens }。
scam-known-name = { $name } 通常使用 { $usual } 寄信，而不是 { $address }。
scam-failed-checks = 此郵件聲稱來自 { $domain }，但未通過可證明這一點的檢查。
scam-address-in-name = 寄件者名稱中顯示了不屬於其本人的電子郵件地址：{ $name }。
scam-risky-file = 檔案 { $name } 可能會損害你的電腦。
scam-replies-elsewhere = 回覆會傳送到另一個地址 { $address }。
scam-first-from-domain = 你通常不會收到來自 { $domain } 的郵件。
scam-nameless = 此郵件來自 { $domain }，但其中的連結指向 { $opens }，而內文對兩者都沒有提及。
scam-hidden-text = 此郵件隱藏了大量文字，這是繞過垃圾郵件過濾器的伎倆。
scam-impossible-address = 寄件者地址 { $address } 不可能是真實地址。
scam-odd-letters = 「{ $text }」中隱藏了看不見或形似的字元。
scam-your-name = 寄件者名稱顯示為你的名字 { $name }，但郵件來自別處。
scam-mailbox-notice = 此郵件與你的信箱有關，但沒有跡象顯示它由你的郵件服務供應商寄出。
scam-greets-by-address = 此郵件用你的電子郵件地址而不是名字稱呼你。
scam-only-picture = 此郵件只有一張圖片，無法證明是誰寄的。
scam-to-spam = 移到垃圾郵件
scam-trust = 信任此寄件者
scam-link-title = 此連結會前往別處
scam-link-detail = 文字顯示為 { $shown }，但連結打開的是 { $opens }。
scam-link-stay = 不打開
scam-link-open = 仍然打開

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = 與 { $name } 的往來記錄
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = 全部顯示
reading-person-none = 沒有其他對話
reading-person-about = 關於寄件人
reading-person-count =
    { $n ->
       *[other] 另外 { $n } 個對話
    }
reading-person-count-over = 另外超過 { $n } 個對話
reading-person-show-in = 一律顯示於
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }：{ $text }
