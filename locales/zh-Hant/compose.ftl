# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = 新郵件
compose-reply = 回覆
compose-pill-draft = 草稿

# Fields
compose-from = 寄件人
compose-from-tip = 從其他地址寄出
compose-add-account = 加入帳號
compose-to = 收件人
compose-cc = 副本
compose-bcc = 密件副本
compose-subject = 主旨
compose-body-placeholder = 撰寫你的郵件…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = 副本 密件副本
compose-add-cc-bcc = 加入副本和密件副本
compose-hide-cc-bcc = 隱藏副本和密件副本
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = 顯示地址欄位
compose-hide-addresses = 隱藏地址欄位
compose-moving-attachments = 正在移動附件…

# The formatting toolbar (tooltips).
compose-format-bold = 粗體
compose-format-italic = 斜體
compose-format-underline = 底線
compose-format-link = 連結
compose-format-bullets = 項目符號列表
compose-format-numbers = 編號列表
compose-format-quote = 引文
compose-format-clear = 清除格式

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = 彈出
compose-dock = 放回對話下方
compose-open-window = 在獨立視窗中打開
compose-close = 關閉
compose-back-into-window = 放回視窗中

# Attachments
compose-attach = 附加
compose-attach-files = 附加檔案
compose-preview-file = 預覽
compose-remove-file = 移除
compose-files-fold = 顯示一行
compose-files-unfold = 顯示所有附件
compose-no-folders = 無法附加資料夾。請先將其壓縮。
compose-too-large = 附件總計上限為 25 MB。
compose-paste-picture-failed = 無法貼上該圖片。
compose-paste-file-failed = 無法讀取拷貝的檔案。

# The bottom row: what is happening, and its buttons.
compose-status-sending = 正在寄出…
compose-status-saving = 正在儲存…
compose-status-saved = 已儲存至草稿
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = 已儲存在本機
compose-status-sample = 範例模式：不會寄出任何郵件。
# The account it would be sent from is signed out.
compose-status-signed-out = 請重新登入後再寄出。
compose-status-drop = 將檔案拖放到此處以附加。
compose-discard-draft = 捨棄草稿
compose-send-later = 稍後寄出
compose-send-later-tip = 在 Nimbra 執行時從這部{ -device }寄出
compose-send = 寄出

# Asked when a composer with something written is closed.
compose-save-title = 要儲存此草稿嗎？
compose-save-detail = 將它保留在草稿中以便稍後完成，或捨棄你撰寫的內容。
compose-discard = 捨棄
compose-cancel = 取消
compose-save-draft = 儲存草稿

# Notices and errors
compose-draft-discarded = 已捨棄草稿
compose-draft-saved = 已儲存草稿
compose-desk-busy = 請先完成該視窗中的郵件，再將這封放回。
compose-not-connected = 該帳號尚未連線。請稍後再試一次。
compose-sample-mode-drafts = 範例模式：不會儲存草稿。
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = 草稿未儲存：{ $error }
compose-not-deleted = 草稿未刪除：{ $error }
compose-from-not-changed = 寄件人未變更：無法讀取附件（{ $error }）。
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = 「{ $subject }」需要處理：{ $error }
compose-still-saving = 該草稿仍在儲存中。請稍後再試一次。
compose-draft-deleted-elsewhere = 此草稿已在其他裝置上刪除。繼續撰寫即可將它儲存為新草稿。
compose-draft-gone-on-send = 未寄出：此草稿已在其他裝置上寄出或刪除。再次寄出即可將它作為新郵件寄出。
compose-sent-elsewhere = 此郵件已從其他裝置寄出。繼續撰寫即可將你的變更儲存為新草稿。
compose-forwarded-gone = 所轉寄的郵件已不在伺服器上，因此其附件已被移除。你可以不帶附件寄出，或從該郵件目前所在的位置重新轉寄。

# The editor (a web page inside the composer).
compose-editor-source-placeholder = 貼上或撰寫簽名的 HTML
compose-editor-signature-tip = 選擇簽名
compose-editor-quote-remove = 移除引文
compose-editor-signature-add = 加入簽名
compose-editor-signature-edited = 已編輯
compose-editor-quote-tip = 顯示引用的郵件
compose-editor-label = 郵件
compose-editor-link-placeholder = 貼上或輸入連結，然後按下 Return 鍵
compose-smime-sign = 用你的憑證簽署
compose-smime-signed = 已用你的憑證簽署
compose-smime-encrypt = 加密
compose-smime-encrypted = 已為收件人加密
compose-smime-no-certificate = 這封郵件要求簽署或加密，但此帳號在這部{ -device }上沒有憑證。請關閉這兩項，或在設定中輸入憑證。
compose-smime-missing =
    { $count ->
       *[other] 無法為 { $addresses } 加密：尚無對應的憑證。收到來自每個地址的簽署郵件後，即可取得憑證。
    }
compose-openpgp-sign = 用你的 OpenPGP 金鑰簽署
compose-openpgp-signed = 已用你的 OpenPGP 金鑰簽署
compose-openpgp-attach-key = 附加我的公開金鑰
compose-openpgp-key-attached = 已附加你的公開金鑰
compose-openpgp-key-not-attached = 無法附加你的公開金鑰。
compose-openpgp-no-key = 這封郵件要求簽署或加密，但此帳號在這部{ -device }上沒有 OpenPGP 金鑰。請關閉這兩項，或在設定中加入金鑰。
compose-openpgp-missing =
    { $count ->
       *[other] 無法為 { $addresses } 加密：尚無對應的 OpenPGP 金鑰。
    }
compose-openpgp-find =
    { $count ->
       *[other] 尋找金鑰
    }
compose-openpgp-finding =
    { $count ->
       *[other] 正在尋找金鑰…
    }
compose-openpgp-none-on-domain =
    { $count ->
       *[other] 對方的網域沒有公布金鑰。你可以搜尋 keys.openpgp.org，但它會因此得知你在找誰的金鑰。
    }
compose-openpgp-none-on-server =
    { $count ->
       *[other] keys.openpgp.org 上也沒有對應的金鑰。請對方把金鑰寄給你，或關閉加密。
    }
compose-openpgp-search-server = 搜尋 keys.openpgp.org
compose-openpgp-search-failed = 搜尋失敗：{ $error }
compose-openpgp-found = 已找到金鑰。現在可以加密寄出了。
compose-format-undo = 復原
compose-format-redo = 重做
compose-format-font = 字型
compose-format-size = 大小
compose-format-strikethrough = 刪除線
compose-format-color = 文字顏色
compose-format-align = 對齊
compose-format-outdent = 減少縮排
compose-format-indent = 增加縮排
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = 等寬
compose-font-wide = 寬體
compose-font-narrow = 窄體
compose-size-small = 小
compose-size-normal = 正常
compose-size-large = 大
compose-size-huge = 特大
compose-color-background = 背景顏色
compose-color-text = 文字顏色
compose-color-default = 預設顏色
compose-align-left = 靠左對齊
compose-align-center = 置中
compose-align-right = 靠右對齊
compose-editor-link-go = 前往連結：
compose-editor-link-change = 變更
compose-editor-link-remove = 移除
compose-image-small = 小
compose-image-fit = 最佳大小
compose-image-original = 原始大小
compose-image-full = 全寬
compose-image-beside = 文字旁邊
compose-image-inline = 文字中
compose-image-alt = 替代文字
compose-image-alt-edit = 編輯替代文字
compose-image-alt-placeholder = 為看不到圖片的人描述這張圖片
compose-image-remove = 移除
compose-forgot-attachment = 你寫了「{ $word }」，但沒有附件。要附加檔案嗎？
compose-forgot-subject = 這封郵件沒有主旨。
compose-add-subject = 加入主旨
compose-send-anyway = 仍要傳送
compose-attachment-words = 附件, 附上, 請見附件, 已附上
compose-answer-reply = 回覆
compose-answer-reply-all = 全部回覆
compose-answer-forward = 轉寄
compose-answer-tip = 回覆、全部回覆或轉寄

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = 郵件
compose-toolbar-a11y = 格式
compose-remove-recipient-a11y = 移除 { $address }
compose-attachments-a11y = 附件
compose-suggestions-a11y = 建議
compose-signature-a11y = 簽名
compose-quoted-a11y = 引用的郵件
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }，{ $address }，{ $position } / { $count }
compose-suggestion-address-a11y = { $address }，{ $position } / { $count }

compose-editor-quote-failed = 無法預覽。引文仍會傳送。

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = 範本
compose-templates-search = 搜尋範本
compose-templates-none = 沒有已儲存的範本
compose-templates-none-yet = 還沒有範本。請在「設定 › 撰寫」中用「新增範本」建立，或在寫郵件時選擇「儲存為範本」。
compose-templates-save = 儲存為範本…
compose-templates-manage = 管理範本…
compose-templates-save-title = 儲存為範本
compose-templates-save-detail = 儲存主旨和內文。不包含收件者、附件、簽名和引用的文字。
compose-templates-name = 範本名稱
# The name a template gets when none is typed.
compose-templates-untitled = 未命名
compose-templates-replace = 取代
compose-templates-do-save = 儲存
compose-templates-replaces = 已有同名範本。要取代嗎？
# Under the name field until a name already used is typed.
compose-templates-replace-how = 要取代現有範本，請輸入它的名稱。
compose-templates-saved = 已儲存為範本「{ $name }」
compose-templates-empty = 請先在內文中寫點內容，再儲存為範本。
compose-templates-too-large = 內容太大，無法儲存為範本。請刪除一張圖片後再試一次。
compose-templates-full = 最多可有 { $n } 個範本。請在「設定 › 撰寫」中刪除一個。
compose-templates-no-room = 範本已沒有可用空間。請在「設定 › 撰寫」中刪除一個。
compose-templates-taken = 已有同名的範本。
scam-reply-note = 此郵件由 { $name } <{ $address }> 寄出，但回覆會傳送到 { $reply }，你從未寫信到這個地址。
scam-reply-warned = 你正在回覆的郵件可能是詐騙。你的回覆不會傳送到 { $address }，而會傳送到 { $reply }，你從未寫信到這個地址。
scam-reply-instead = 改為回覆 { $address }
