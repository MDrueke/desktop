# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = 智慧型信箱
smart-new = 新增智慧型信箱
smart-edit = 編輯智慧型信箱…
smart-delete = 刪除智慧型信箱

smart-title-new = 新增智慧型信箱
smart-title-edit = 編輯智慧型信箱
smart-name = 名稱
smart-name-hint = 智慧型信箱名稱
# Before and after the choice between any and all.
smart-match-before = 包含符合以下
smart-match-after = 條件的郵件：
smart-match = 需要符合多少個條件
smart-any = 任一
smart-all = 所有
smart-field = 條件檢查的項目
smart-how = 比對方式
smart-value = 值
smart-value-hint = 值
smart-choose = 選擇…
# After a number of days.
smart-days = 天內
smart-condition-a11y = 條件 { $n }
smart-remove = 移除條件 { $n }
smart-add = 加入條件
smart-include-trash = 包含「垃圾桶」中的郵件
smart-include-sent = 包含「寄件備份」中的郵件
smart-save = 儲存
smart-too-long = 單次搜尋的內容太多。請移除一個條件或將其縮短。

## Settings › Smart mailboxes

settings-tab-smart = 智慧型信箱
settings-smart-what = 列出符合其條件的郵件，無論郵件在哪裡。不會移動任何郵件。
settings-smart-none = 沒有智慧型信箱
settings-smart-how = 若要建立智慧型信箱，請選擇「新增智慧型信箱」，或按側邊欄中的 +。
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = 符合任一：{ $conditions }
settings-smart-all = 符合所有：{ $conditions }
settings-smart-delete-detail = 其中列出的郵件會留在原處。

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = 從 Apple Mail 輸入
smart-import-what = 帶入你在這部 Mac 的「郵件」中擁有的智慧型信箱。
smart-import-choose = 輸入…
# The button of the window a file is chosen in.
smart-import-prompt = 輸入
smart-imported = { $n ->
   *[other] 已從 Apple Mail 輸入 { $n } 個智慧型信箱。
}
smart-import-none = Apple Mail 中沒有此處尚未包含的智慧型信箱。
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = 因包含 Nimbra 沒有的條件而略過：{ $names }。
smart-import-unreadable = 該檔案不包含 Apple Mail 的智慧型信箱。請選擇 SyncedSmartMailboxes.plist。
# While the window a file is chosen in is open.
smart-import-which = 請選擇 ~/Library/Mail/V10/MailData 中的 SyncedSmartMailboxes.plist。Library 檔案夾是隱藏的：按 ⇧⌘G 並輸入路徑。
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = 這是 iCloud 保留的副本，可能稍微落後。若要改用「郵件」自己的檔案，請選擇該檔案。
smart-import-file = 選擇檔案…

## What a condition looks at

smart-field-message = 整封郵件
smart-field-from = 寄件人
smart-field-recipient = 任一收件人
smart-field-subject = 主旨
smart-field-received = 接收日期
smart-field-account = 帳號
smart-field-flagged = 郵件已加星號
smart-field-unflagged = 郵件未加星號
smart-field-read = 郵件已讀
smart-field-unread = 郵件未讀
smart-field-in-mailbox = 郵件在此信箱中
smart-field-not-in-mailbox = 郵件不在此信箱中
smart-field-attachments = 包含附件
smart-field-attachment-name = 任一附件名稱

## How it matches

smart-how-contains = 包含
smart-how-contains-not = 不包含
smart-how-begins = 開頭為
smart-how-ends = 結尾為
smart-how-is = 是
smart-how-is-not = 不是
smart-how-today = 是今天
smart-how-within = 在最近
smart-how-not-within = 不在最近
