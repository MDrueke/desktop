# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = 关于 Nimbra
menu-app-check-for-updates = 检查更新…
menu-app-settings = 设置…
menu-app-hide-nimbra = 隐藏 Nimbra
menu-app-hide-others = 隐藏其他
menu-app-show-all = 全部显示
menu-app-quit-nimbra = 退出 Nimbra

menu-file = 文件
menu-file-new-message = 新邮件
menu-file-check-for-mail = 收取邮件
menu-file-print-conversation = 打印对话…
menu-file-print-this-message = 打印此邮件…
menu-file-close-window = 关闭窗口

menu-edit = 编辑
menu-edit-cut = 剪切
menu-edit-copy = 拷贝
menu-edit-paste = 粘贴
menu-edit-select-all = 全选
menu-edit-find-mail = 查找邮件
menu-edit-command-palette = 命令面板…

menu-view = 显示
menu-view-show-or-hide-sidebar = 显示或隐藏边栏
menu-view-show-or-hide-list = 显示或隐藏列表
menu-view-original-formatting-or-reader = 原始格式或阅读器
menu-view-default-text-size = 默认文字大小
menu-view-bigger-text = 放大文字
menu-view-smaller-text = 缩小文字
menu-view-actual-size = 实际大小
menu-view-zoom-in = 放大
menu-view-zoom-out = 缩小

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = 外观
menu-appearance-system = 跟随系统
menu-appearance-light = 浅色
menu-appearance-dark = 深色
menu-appearance-switch-light-and-dark = 切换浅色和深色

menu-message = 邮件
menu-message-reply = 回复
menu-message-reply-all = 全部回复
menu-message-forward = 转发
menu-message-forward-as-attachment = 作为附件转发
menu-message-mark-done = 标记为完成
menu-message-mark-read-or-unread = 标记为已读或未读
menu-message-star = 加星标
menu-message-snooze = 延后…
menu-message-move-to = 移到…
menu-message-move-to-trash = 移到废纸篓
menu-message-report-spam = 报告垃圾邮件
menu-message-undo = 撤销

# The system's Window menu: macOS adds its list of windows to it.
menu-window = 窗口
menu-window-minimize = 最小化
menu-window-close-window = 关闭窗口

menu-window-button-minimize = 最小化
menu-window-button-maximize = 最大化
menu-window-button-restore = 还原

menu-help = 帮助
menu-help-report-a-problem = 报告问题…
menu-help-keyboard-shortcuts = 键盘快捷键
menu-help-release-notes = 发布说明
menu-help-diagnostics = 诊断…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = 新邮件
menu-dock-inbox = 收件箱
menu-dock-starred = 已加星标
menu-dock-snoozed = 已延后
menu-dock-drafts = 草稿
menu-dock-sent = 已发送

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = 输入命令、邮箱或要搜索的字词
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] 文件夹或标签
        [1] 文件夹或标签
       *[other] 为 { $n } 个对话选择文件夹或标签
    }
palette-move-to = 移到…
palette-hide-images = 在阅读器视图中隐藏图片
palette-show-images = 在阅读器视图中显示图片
palette-snooze = 延后…
palette-all-inboxes = 所有收件箱
# Beside an account's row, dimmed.
palette-account = 账户
# The last row while typing; $words is what was typed.
palette-search-mail = 在邮件中搜索“{ $words }”
palette-inbox = 收件箱
palette-spam = 垃圾邮件
palette-new-folder = 新建文件夹…
palette-new-label = 新建标签…
# Group headings, shown in capitals.
palette-head-conversation = 此对话
palette-head-commands = 命令
palette-head-go-to = 前往
palette-head-mail = 邮件
palette-head-recent = 最近
palette-head-move-to = 移到
palette-head-everywhere = 所有位置
# The badge before the field in Move to.
palette-move-to-badge = 移到
palette-nowhere = 暂时没有可移到的位置。
palette-no-matches = 无匹配项
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = 移动
palette-enter-open = 打开
palette-enter-search = 搜索
palette-enter-run = 运行
palette-hint-navigate = 导航
palette-hint-commands = 命令
palette-hint-close = 关闭
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = 更改快捷键
palette-hint-remove = 移除快捷键

menu-message-view-source = 查看源文件
palette-view-source = 查看源文件
palette-copy-source = 复制源文件

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = 命令面板
palette-results-a11y = 结果
palette-count-a11y =
    { $n ->
       *[other] { $n } 个匹配项
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = 正在移到 { $account } 的“{ $folder }”…
palette-across-moved = 已移到 { $account } 的“{ $folder }”。撤销只会恢复原对话。
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
       *[other] 已复制到 { $account } 的“{ $folder }”。期间有变动，因此 { $n } 个原对话未移动。
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = 已移到 { $account } 的“{ $folder }”。原对话在废纸篓中。
palette-across-failed = 未移到 { $account }，原对话保持不变：{ $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = 其中部分邮件已在 { $account } 中。
palette-across-not-connected = { $account } 未连接。
palette-across-copy-badge = 复制到
palette-across-copy-placeholder =
    { $n ->
        [0] 选择另一个账户中的文件夹存放副本
        [1] 选择另一个账户中的文件夹存放副本
       *[other] 选择另一个账户中的文件夹存放 { $n } 个对话的副本
    }
palette-across-enter-copy = 复制
palette-across-copying = 正在复制到 { $account } 的“{ $folder }”…
palette-across-copy-done = 已复制到 { $account } 的“{ $folder }”。原对话保留在原处。
palette-across-copy-failed = 未复制到 { $account }：{ $why }
palette-across-into-placeholder = { $account } 中的文件夹
palette-across-menu-account = 到 { $account }…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = 此对话有一封未发送的草稿。请先发送或舍弃它，或者复制此对话。
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = 此对话没有可移动或复制的邮件。
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
       *[other] { $n } 个已在 { $account } 中，其余保持不变：{ $why }
    }
