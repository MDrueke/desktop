# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = 已选择全部 { $n } 个
# Some threads are picked; { $n } is how many.
list-selected = 已选择 { $n } 个
list-select-all = 全选
list-clear-selection = 清除选择
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
       *[other] 已选择前 { $count } 个对话。
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
       *[other] 已选择 { $n } 个对话
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = 标记为完成
list-move-to-inbox = 移到收件箱
list-read-or-unread = 已读或未读
list-star = 加星标
list-label = 标签
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = 接收时间
list-move-to = 移到
list-snooze = 延后
list-spam = 垃圾邮件
list-trash = 废纸篓
list-select = 选择
list-deselect = 取消选择
list-saving-to-drafts = 正在存储到草稿
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = 已存储在本地，等待同步
list-scheduled-to-send = 已安排发送
list-remind-if-no-reply = 如果 3 天内无回复则提醒我

## Pull to refresh

list-pull-to-refresh = 下拉以刷新
list-release-to-refresh = 松开以刷新
list-checking-for-mail = 正在收取邮件…
# Shown when a refresh has finished.
list-pull-done = 完成

## The list's header

# Filter: every thread.
list-filter-all = 全部
# Filter: unread threads only.
list-filter-unread = 未读
list-filter-needs-reply = 待回复
list-compose = 撰写
list-new-message = 新邮件

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = { $mailbox }中没有未读邮件
list-empty-unread-line = 已读的邮件仍在这里。
list-empty-search-title = 无结果
# { $query } is what was searched for.
list-empty-search-line = 没有与“{ $query }”匹配的内容。
list-search-for = “{ $query }”的搜索结果
list-create-filter = 创建过滤器
list-search-count =
    { $n ->
       *[other] { $count } 个结果
    }
list-search-about =
    { $n ->
       *[other] 约 { $count } 个结果
    }
list-empty-unlisted-title = 尚未全部显示
list-empty-unlisted-line = 其余部分无法检查。请重新载入以重试。
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = { $mailbox }中没有内容
list-empty-snoozed-line = 在对话上按 H 可将其暂时搁置，稍后再处理。
new-senders-show-all = 显示全部 ({ $n })
list-empty-screener-title = 没有人在等待
list-empty-screener-line = 陌生人的邮件会在这里等待你的答复。
list-empty-scheduled-line = 你选择“稍后发送”的邮件会在这里等待发送。
list-empty-reminders-line = 按 H 并选择“如果无回复则提醒我”，无人回复时你会收到提醒。
list-empty-line = 对话会显示在这里。

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] 没有未读对话。
       *[other] { $count } 个未读对话
    }
list-idle-drafts-line = 你开始写的邮件会在这里等你发送。
# Beside the J and K keys: they move through the list.
list-idle-move = 移动
# Beside the Return key: it opens the conversation.
list-idle-open = 打开

## Inbox Zero

list-inbox-zero = 收件箱已清空。
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = 按
list-undo-after = 撤销
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = 已安排
list-mailbox-trash = 废纸篓
list-mailbox-spam = 垃圾邮件
list-mailbox-inbox = 收件箱
list-mailbox-drafts = 草稿
list-mailbox-sent = 已发送
list-mailbox-done = 已完成

## The list's sections

list-section-senders = 新发件人
list-section-starred = 已加星标
list-section-rest = 其他所有

## Dragging threads

list-drag-other-account = 这些对话属于另一个账户，而此账户无法接收它们。
list-drag-already-in-inbox = 已在收件箱中。
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = 我

## Screen readers

list-filters-a11y = 筛选
list-row-a11y = { $sender }，{ $subject }，{ $time }
list-row-unread-a11y = 未读
list-row-starred-a11y = 已加星标
list-row-draft = 草稿
list-row-more-people-a11y =
    { $n ->
       *[other] { $sender }及另外 { $n } 人
    }
list-row-snoozed-a11y = 延后至 { $when }
list-row-reminder-a11y = 如无人回复，将于 { $when } 回来
list-row-messages-a11y =
    { $n ->
       *[other] { $n } 封邮件
    }
list-row-group-a11y = 分组
list-group-count-more-a11y = { $n } 个或更多
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = 返回收件箱
list-group-done-title = 要将 { $n } 个对话标记为完成吗？
list-group-trash-title = 要将 { $n } 个对话移到废纸篓吗？
list-group-ask-starred = 其中 { $n } 个已加星标。
list-group-ask-older = 与此发件人的更早对话会保留。
list-row-invite-a11y = 邀请
list-row-attachments-a11y = 附件
list-row-note-a11y = 备注：{ $note }
list-loading-a11y = 正在载入邮件
list-loading-more-a11y = 正在载入更多对话

list-duplicate-also-in = 同时位于 { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = 所有文件
files-kind-image = 图片
files-kind-pdf = PDF
files-kind-document = 文稿
files-kind-sheet = 电子表格
files-kind-slides = 演示文稿
files-kind-video = 视频
files-kind-audio = 音频
files-kind-archive = ZIP 文件
files-kind-invite = 日历邀请
files-kind-code = 代码
files-kind-other = 其他文件
files-anyone = 任何人
files-you = 我
files-find = 查找文件
files-kinds-a11y = 文件类型
files-senders-a11y = 发件人
files-since = { $date } 以来的文件
files-everything = 所有文件
files-kept = 各账户保留邮件中的文件
files-keep-more = 保留更早的邮件
files-downloading = 较早的邮件仍在下载。
files-empty = 还没有文件
files-empty-line = 你发送和收到的文件。
files-empty-match = 没有匹配的文件
files-show-all = 显示所有文件
files-save-all = 全部存储
files-clear = 清除
files-picked = { $n ->
   *[other] 已选择 { $n } 个文件
}
files-saved = { $n ->
   *[other] 已将 { $n } 个文件存储到“{ $folder }”。
}
