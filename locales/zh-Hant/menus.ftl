# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = 關於 Nimbra
menu-app-check-for-updates = 檢查更新項目…
menu-app-settings = 設定…
menu-app-hide-nimbra = 隱藏 Nimbra
menu-app-hide-others = 隱藏其他
menu-app-show-all = 顯示全部
menu-app-quit-nimbra = 結束 Nimbra

menu-file = 檔案
menu-file-new-message = 新增郵件
menu-file-check-for-mail = 收取郵件
menu-file-print-conversation = 列印對話…
menu-file-print-this-message = 列印此郵件…
menu-file-close-window = 關閉視窗

menu-edit = 編輯
menu-edit-cut = 剪下
menu-edit-copy = 拷貝
menu-edit-paste = 貼上
menu-edit-select-all = 全選
menu-edit-find-mail = 尋找郵件
menu-edit-command-palette = 指令面板…

menu-view = 顯示方式
menu-view-show-or-hide-sidebar = 顯示或隱藏側邊欄
menu-view-show-or-hide-list = 顯示或隱藏列表
menu-view-original-formatting-or-reader = 原始格式或閱讀器
menu-view-default-text-size = 預設文字大小
menu-view-bigger-text = 放大文字
menu-view-smaller-text = 縮小文字
menu-view-actual-size = 實際大小
menu-view-zoom-in = 放大
menu-view-zoom-out = 縮小

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = 外觀
menu-appearance-system = 系統
menu-appearance-light = 淺色
menu-appearance-dark = 深色
menu-appearance-switch-light-and-dark = 切換淺色和深色

menu-message = 郵件
menu-message-reply = 回覆
menu-message-reply-all = 全部回覆
menu-message-forward = 轉寄
menu-message-forward-as-attachment = 以附件形式轉寄
menu-message-mark-done = 標示為完成
menu-message-mark-read-or-unread = 標示為已讀或未讀
menu-message-star = 加上星號
menu-message-snooze = 延後…
menu-message-move-to = 移到…
menu-message-move-to-trash = 移到垃圾桶
menu-message-report-spam = 回報垃圾郵件
menu-message-undo = 還原

# The system's Window menu: macOS adds its list of windows to it.
menu-window = 視窗
menu-window-minimize = 縮到最小
menu-window-close-window = 關閉視窗

menu-window-button-minimize = 最小化
menu-window-button-maximize = 最大化
menu-window-button-restore = 還原

menu-help = 輔助說明
menu-help-report-a-problem = 回報問題…
menu-help-keyboard-shortcuts = 鍵盤快速鍵
menu-help-release-notes = 版本說明
menu-help-diagnostics = 診斷…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = 新增郵件
menu-dock-inbox = 收件匣
menu-dock-starred = 已加星號
menu-dock-snoozed = 已延後
menu-dock-drafts = 草稿
menu-dock-sent = 寄件備份

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = 輸入指令、信箱或要搜尋的字詞
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] 資料夾或標籤
        [1] 資料夾或標籤
       *[other] 要放 { $n } 個對話的資料夾或標籤
    }
palette-move-to = 移到…
palette-hide-images = 在閱讀器檢視中隱藏圖片
palette-show-images = 在閱讀器檢視中顯示圖片
palette-snooze = 延後…
palette-all-inboxes = 所有收件匣
# Beside an account's row, dimmed.
palette-account = 帳號
# The last row while typing; $words is what was typed.
palette-search-mail = 在郵件中搜尋「{ $words }」
palette-inbox = 收件匣
palette-spam = 垃圾郵件
palette-new-folder = 新增資料夾…
palette-new-label = 新增標籤…
# Group headings, shown in capitals.
palette-head-conversation = 此對話
palette-head-commands = 指令
palette-head-go-to = 前往
palette-head-mail = 郵件
palette-head-recent = 最近使用
palette-head-move-to = 移到
palette-head-everywhere = 所有位置
# The badge before the field in Move to.
palette-move-to-badge = 移到
palette-nowhere = 目前沒有可移動到的位置。
palette-no-matches = 沒有相符項目
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = 移動
palette-enter-open = 打開
palette-enter-search = 搜尋
palette-enter-run = 執行
palette-hint-navigate = 瀏覽
palette-hint-commands = 指令
palette-hint-close = 關閉
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = 更改快速鍵
palette-hint-remove = 移除快速鍵

menu-message-view-source = 檢視原始檔
palette-view-source = 檢視原始檔
palette-copy-source = 複製原始檔

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = 指令面板
palette-results-a11y = 結果
palette-count-a11y =
    { $n ->
       *[other] { $n } 個相符項目
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = 正在移到 { $account } 的「{ $folder }」…
palette-across-moved = 已移到 { $account } 的「{ $folder }」。還原只會復原原本的對話。
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
       *[other] 已複製到 { $account } 的「{ $folder }」。期間有變動，因此 { $n } 個原本的對話未移動。
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = 已移到 { $account } 的「{ $folder }」。原本的對話在垃圾桶中。
palette-across-failed = 未移到 { $account }，原本的對話維持不變：{ $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = 其中部分郵件已在 { $account } 中。
palette-across-not-connected = { $account } 未連線。
palette-across-copy-badge = 複製到
palette-across-copy-placeholder =
    { $n ->
        [0] 選擇另一個帳號中的資料夾存放副本
        [1] 選擇另一個帳號中的資料夾存放副本
       *[other] 選擇另一個帳號中的資料夾存放 { $n } 個對話的副本
    }
palette-across-enter-copy = 複製
palette-across-copying = 正在複製到 { $account } 的「{ $folder }」…
palette-across-copy-done = 已複製到 { $account } 的「{ $folder }」。原本的對話留在原處。
palette-across-copy-failed = 未複製到 { $account }：{ $why }
palette-across-into-placeholder = { $account } 中的資料夾
palette-across-menu-account = 到 { $account }…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = 此對話有一封未傳送的草稿。請先傳送或捨棄它，或者複製此對話。
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = 此對話沒有可移動或複製的郵件。
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
       *[other] { $n } 個已在 { $account } 中，其餘維持不變：{ $why }
    }
