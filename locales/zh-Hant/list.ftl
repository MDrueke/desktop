# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = 已選取全部 { $n } 個
# Some threads are picked; { $n } is how many.
list-selected = 已選取 { $n } 個
list-select-all = 全選
list-clear-selection = 清除選取
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
       *[other] 已選取前 { $count } 個對話。
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
       *[other] 已選取 { $n } 個對話
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = 標示為完成
list-move-to-inbox = 移到收件匣
list-read-or-unread = 已讀或未讀
list-star = 加上星號
list-label = 標籤
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = 收到時間
list-move-to = 移到
list-snooze = 延後
list-spam = 垃圾郵件
list-trash = 垃圾桶
list-select = 選取
list-deselect = 取消選取
list-saving-to-drafts = 正在儲存至草稿
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = 已儲存在本機，等待同步
list-scheduled-to-send = 已排程寄出
list-remind-if-no-reply = 3 天內沒有回覆時提醒我

## Pull to refresh

list-pull-to-refresh = 下拉以重新整理
list-release-to-refresh = 放開以重新整理
list-checking-for-mail = 正在收取郵件…
# Shown when a refresh has finished.
list-pull-done = 完成

## The list's header

# Filter: every thread.
list-filter-all = 全部
# Filter: unread threads only.
list-filter-unread = 未讀
list-filter-needs-reply = 待回覆
list-compose = 撰寫
list-new-message = 新郵件

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = 「{ $mailbox }」中沒有未讀郵件
list-empty-unread-line = 你讀過的郵件仍在這裡。
list-empty-search-title = 沒有結果
# { $query } is what was searched for.
list-empty-search-line = 沒有符合「{ $query }」的項目。
list-search-for = 「{ $query }」的搜尋結果
list-create-filter = 建立篩選器
list-search-count =
    { $n ->
       *[other] { $count } 個結果
    }
list-search-about =
    { $n ->
       *[other] 約 { $count } 個結果
    }
list-empty-unlisted-title = 尚未全部載入
list-empty-unlisted-line = 其餘部分無法檢查。請重新載入再試一次。
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = 「{ $mailbox }」中沒有任何項目
list-empty-snoozed-line = 在對話上按 H，即可將它暫時收起，稍後再處理。
new-senders-show-all = 顯示全部 ({ $n })
list-empty-screener-title = 沒有人在等待
list-empty-screener-line = 陌生人的郵件會在這裡等待你的答覆。
list-empty-scheduled-line = 你設定稍後寄出的郵件會在這裡等待寄出。
list-empty-reminders-line = 按 H 並選擇「沒有回覆時提醒我」，沒人回覆時就會通知你。
list-empty-line = 對話會顯示在這裡。

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] 沒有未讀對話。
       *[other] { $count } 個未讀對話
    }
list-idle-drafts-line = 你開始寫的郵件會在這裡等你寄出。
# Beside the J and K keys: they move through the list.
list-idle-move = 移動
# Beside the Return key: it opens the conversation.
list-idle-open = 開啟

## Inbox Zero

list-inbox-zero = 收件匣清空了。
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = 按下
list-undo-after = 即可還原
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = 已排程
list-mailbox-trash = 垃圾桶
list-mailbox-spam = 垃圾郵件
list-mailbox-inbox = 收件匣
list-mailbox-drafts = 草稿
list-mailbox-sent = 寄件備份
list-mailbox-done = 完成

## The list's sections

list-section-senders = 新寄件人
list-section-starred = 已加星號
list-section-rest = 其他所有郵件

## Dragging threads

list-drag-other-account = 這些對話屬於另一個帳號，而此帳號無法接收它們。
list-drag-already-in-inbox = 已在收件匣中。
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = 我

## Screen readers

list-filters-a11y = 篩選
list-row-a11y = { $sender }，{ $subject }，{ $time }
list-row-unread-a11y = 未讀
list-row-starred-a11y = 已加星號
list-row-draft = 草稿
list-row-more-people-a11y =
    { $n ->
       *[other] { $sender }及另外 { $n } 人
    }
list-row-snoozed-a11y = 延後至 { $when }
list-row-reminder-a11y = 如無人回覆，將於 { $when } 回來
list-row-messages-a11y =
    { $n ->
       *[other] { $n } 封郵件
    }
list-row-group-a11y = 群組
list-group-count-more-a11y = { $n } 個或更多
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = 返回收件匣
list-group-done-title = 要將 { $n } 個對話標示為完成嗎？
list-group-trash-title = 要將 { $n } 個對話移到垃圾桶嗎？
list-group-ask-starred = 其中 { $n } 個已加星號。
list-group-ask-older = 與此寄件人的較早對話會保留。
list-row-invite-a11y = 邀請
list-row-attachments-a11y = 附件
list-row-note-a11y = 備註：{ $note }
list-loading-a11y = 正在載入郵件
list-loading-more-a11y = 正在載入更多對話

list-duplicate-also-in = 同時位於 { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = 所有檔案
files-kind-image = 圖片
files-kind-pdf = PDF
files-kind-document = 文件
files-kind-sheet = 試算表
files-kind-slides = 簡報
files-kind-video = 影片
files-kind-audio = 音訊
files-kind-archive = ZIP 檔案
files-kind-invite = 行事曆邀請
files-kind-code = 程式碼
files-kind-other = 其他檔案
files-anyone = 任何人
files-you = 我
files-find = 尋找檔案
files-kinds-a11y = 檔案類型
files-senders-a11y = 寄件者
files-since = { $date } 以來的檔案
files-everything = 所有檔案
files-kept = 各帳號保留郵件中的檔案
files-keep-more = 保留更早的郵件
files-downloading = 較早的郵件仍在下載。
files-empty = 還沒有檔案
files-empty-line = 你傳送和收到的檔案。
files-empty-match = 沒有相符的檔案
files-show-all = 顯示所有檔案
files-save-all = 全部儲存
files-clear = 清除
files-picked = { $n ->
   *[other] 已選擇 { $n } 個檔案
}
files-saved = { $n ->
   *[other] 已將 { $n } 個檔案儲存到「{ $folder }」。
}
