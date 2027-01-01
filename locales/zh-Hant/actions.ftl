# A row's right-click menu in the message list.

actions-menu-mark-read = 標示為已讀
actions-menu-mark-unread = 標示為未讀
actions-menu-star = 加上星號
actions-menu-unstar = 移除星號
actions-menu-mark-done = 標示為完成
actions-menu-move-to-inbox = 移到收件匣
actions-menu-move-to-trash = 移到垃圾桶
actions-menu-delete-forever = 永久刪除
actions-menu-report-spam = 回報垃圾郵件
actions-menu-open-in-gmail = 在 Gmail 中打開
actions-menu-find-from = 來自 { $address } 的郵件
actions-menu-find-with = 與 { $address } 的所有郵件
actions-menu-find-subject = 此主旨的郵件

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = 首次載入 { $service }…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = 首次載入郵件…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
       *[other] { $n } 個對話
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = 重新啟動
actions-menu-update = 更新
actions-menu-updating = 正在更新至 Nimbra { $version }…
actions-menu-checking = 正在檢查 Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = 關閉
actions-notice-in-palette-a11y = { $action } 也在指令面板中（{ $key }）。
actions-menu-undo = 還原
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = 已寄出

# The composer's From menu.
actions-menu-edit-addresses = 編輯地址…

# The label picker.
actions-menu-search = 搜尋
actions-menu-no-matches = 沒有相符項目
actions-menu-labels-need-account = 標籤需要已連線的帳號。
actions-menu-one-account = 請選擇同一個帳號中的對話。
actions-menu-no-labels = 你還沒有任何標籤。
actions-menu-no-tags = 你還沒有任何標記。
actions-menu-create-new = 新增…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = 收件匣
actions-menu-spam = 垃圾郵件
actions-menu-nowhere = 目前沒有可移動到的位置。

actions-menu-copy = 拷貝
actions-menu-open-link = 打開連結
actions-menu-copy-link = 拷貝連結
actions-menu-save-image = 將圖片儲存為…
actions-menu-copy-image = 拷貝圖片
actions-menu-open-image = 打開圖片
actions-menu-copy-nimbra-link = 拷貝 Nimbra 連結
actions-link-copied = 已拷貝連結
actions-address-copied = 已拷貝地址

# The composer's signature menu.
actions-menu-no-signature = 無簽名
actions-menu-edit-signatures = 編輯簽名…
actions-menu-reset-signature = 恢復已儲存的簽名
# A signature saved without a name.
actions-menu-untitled-signature = 未命名

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = 編輯…
actions-menu-new-folder-inside = 在其中新增資料夾…
actions-menu-delete-folder = 刪除資料夾…
actions-menu-new-label-inside = 在其中新增標籤…
actions-menu-delete-label = 刪除標籤…
actions-menu-delete-tag = 刪除標記…
actions-menu-move-up = 上移
actions-menu-move-down = 下移
actions-menu-mute-notifications = 將通知設為靜音
actions-menu-unmute-notifications = 取消通知靜音

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = 在側邊欄中顯示
actions-menu-show-mailbox = 顯示{ $name }
actions-menu-show-all-hidden = 全部顯示
actions-menu-sidebar-settings = 側邊欄設定…
actions-menu-hide-from-sidebar = 從側邊欄隱藏
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] 重置收件匣類別順序
        [labels] 重置標籤順序
        [folders] 重置資料夾順序
       *[other] 重置信箱順序
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] 清空垃圾郵件…
       *[trash] 清空垃圾桶…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = 閱讀器檢視
actions-menu-original = 原始檢視
actions-menu-forward-attachment = 以附件形式轉寄
actions-menu-print-conversation = 列印對話
actions-menu-print = 列印
actions-menu-save-all-attachments = 儲存所有附件
actions-menu-avatar-color = 頭像顏色
actions-menu-always-show-in = 一律顯示於…
actions-menu-category-automatic = 自動
actions-menu-category-put = { $name } 將一律顯示於{ $category }
actions-menu-category-put-automatic = { $name } 已恢復自動分類
actions-menu-filter-like-this = 篩選類似郵件
actions-menu-block-name = 封鎖{ $name }
actions-menu-unblock-name = 解除封鎖{ $name }
actions-menu-delete-message = 刪除此郵件
actions-menu-restore-message = 復原此郵件
actions-menu-mark-unread-from-here = 從此處標示為未讀
actions-menu-translate = 翻譯
actions-menu-remind-if-no-reply = 無回覆時提醒我

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = 正在清空{ $name }…
actions-empty-already = { $name }原本就是空的。
actions-emptied =
    { $n ->
       *[other] 已從{ $name }永久刪除 { $n } 封郵件。
    }
# Shown with the error that stopped it.
actions-empty-failed = { $name }未清空
# { $email } is another account's address.
actions-empty-other-account = 若要清空 { $email } 的{ $name }，請打開該帳號並在那裡清空一次。

# Trash or Spam, as the sidebar names it.
actions-bin-spam = 垃圾郵件
actions-bin-trash = 垃圾桶

# Deleting permanently.
actions-deleted-forever =
    { $n ->
       *[other] 已永久刪除 { $n } 個對話。
    }
# { $email } is another account's address.
actions-delete-other-account = 若要從 { $email } 永久刪除，請打開該帳號並在那裡刪除一次。

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = 已捨棄 { $n } 個
actions-removed-many-trash = 已將 { $n } 個移到垃圾桶
actions-removed-many-inbox = 已將 { $n } 個移到收件匣
actions-removed-many-spam = 已將 { $n } 個回報為垃圾郵件
actions-removed-many-restored = 已復原 { $n } 個
actions-removed-many-done = 已將 { $n } 個標示為完成

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = 已捨棄草稿
actions-removed-trash = 已移到垃圾桶
actions-removed-inbox = 已移到收件匣
actions-removed-spam = 已回報為垃圾郵件
actions-removed-restored = 已復原
actions-removed-done = 已標示為完成

# The times offered when snoozing.
actions-snooze-later-today = 今天稍晚
actions-snooze-in-three-hours = 三小時後
actions-snooze-tomorrow-morning = 明天早上
actions-snooze-this-weekend = 本週末
actions-snooze-next-week = 下週
actions-snooze-no-reply-three-days = 3 天內沒有回覆時提醒我
actions-snooze-no-reply-week = 一週內沒有回覆時提醒我

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = 如果沒有人回覆，我會在 { $when } 把它帶回來
actions-snoozed-until = 已延後至 { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }。
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] 「{ $subject }」無法變更，已放回清單：{ $error }
       *[no] 「{ $subject }」無法變更：{ $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = 尚未收到回覆
actions-woke-back = 延後時間已到
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }：{ $subject }

actions-account-offline = 此帳號目前未連線。
actions-not-in-mailbox = 此對話已不在目前打開的信箱中。

# Marking done what may be done already.
actions-marked-done = 已標示為完成。
actions-done-already =
    { $n ->
        [1] 此對話已經完成。
       *[other] 這些對話已經完成。
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = 無
actions-swipe-done = 完成
actions-swipe-snooze = 延後
actions-swipe-trash = 垃圾桶
actions-swipe-read = 已讀
actions-swipe-star = 星號

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = 收件匣
actions-swipe-button-inbox-tip = 移到收件匣
actions-swipe-button-done = 完成
actions-swipe-button-done-tip = 標示為完成
actions-swipe-button-snooze = 延後
actions-swipe-button-snooze-tip = 延後
actions-swipe-button-delete = 刪除
actions-swipe-button-delete-tip = 永久刪除
actions-swipe-button-trash = 垃圾桶
actions-swipe-button-trash-tip = 移到垃圾桶
actions-swipe-button-read = 已讀
actions-swipe-button-read-tip = 標示為已讀
actions-swipe-button-unread = 未讀
actions-swipe-button-unread-tip = 標示為未讀
actions-swipe-button-star = 星號
actions-swipe-button-star-tip = 加上星號
actions-swipe-button-unstar = 取消星號
actions-swipe-button-unstar-tip = 移除星號
actions-message-deleted = 郵件已移到垃圾桶
actions-menu-send-now = 立即傳送

actions-menu-view-source = 檢視原始檔
actions-menu-appearance = 外觀

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = 對話動作
actions-menu-mailbox-a11y = 信箱動作
actions-menu-account-a11y = 帳號動作
actions-menu-label-a11y = 標籤動作
actions-menu-image-a11y = 圖片動作
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = 上個月
actions-snooze-next-month-a11y = 下個月
