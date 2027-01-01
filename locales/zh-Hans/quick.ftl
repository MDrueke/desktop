## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }：{ $n ->
       *[other] { $n } 个对话
    }
# Everything was as the action would set it.
quick-nothing = { $name }：无需更改。
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
       *[other] { $n } 个对话保持原样：{ $why }。
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
       *[other] { $accounts }没有文件夹“{ $folder }”
    }
quick-no-tag =
    { $count ->
       *[other] { $accounts }没有标签“{ $tag }”
    }
quick-not-connected =
    { $count ->
       *[other] { $accounts }未连接
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
       *[other] 尚未获取{ $accounts }的文件夹，请先打开一次该账户
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = 位于草稿、垃圾邮件或废纸篓中
# Reminders are kept with the mail on this computer.
quick-no-reminders = 无法打开这台{ -device }上保存的邮件，因此没有办法让它们回来
# Several account names.
quick-two = { $one }和{ $two }
quick-more = { $one }、{ $two }和另外 { $n } 个

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = 新建
quick-edit = 编辑
quick-delete = 删除
quick-delete-question = 删除“{ $name }”？
# The page's title.
quick-title-new = 新建快速操作
quick-title-edit = 编辑快速操作
quick-name = 名称
# An example of a name.
quick-name-placeholder = 新闻邮件
quick-key = 按键
quick-key-detail = 作用于打开的对话或所选对话。
quick-key-clear = 移除按键
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } 目前用于{ $names }。存储后将改用于此操作。
# The heading over the steps below.
quick-steps = 步骤
quick-step-read = 已读或未读
quick-step-star = 星标
quick-step-add-tags = 添加标签
quick-step-remove-tags = 移除标签
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = 提醒我
quick-no-reminder = 不提醒
quick-remind-detail = 对话会离开收件箱，到时再回来。
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = 延后：{ $when }
# Where the conversation goes, after the other steps.
quick-step-then = 然后
# A step's options; the first leaves the conversation as it is.
quick-as-is = 保持不变
quick-mark-read = 标记为已读
quick-mark-unread = 标记为未读
quick-star-on = 加星标
quick-star-off = 移除星标
quick-choose-tag = 选取标签…
quick-no-tags = 还没有标签
quick-all-tags = 没有其他标签
# The ✕ on a tag in the list.
quick-tag-off = 从列表中去掉“{ $tag }”
quick-then-stay = 留在原处
quick-then-archive = 归档
quick-then-move = 移动
quick-folder = 文件夹
quick-folder-detail = 在每个对话所属的账户中按名称查找。
quick-choose-folder = 选取文件夹…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = 目前没有账户包含：{ $names }
quick-save = 存储
quick-needs = 需要一个名称和至少一个步骤。
# Its steps in a line, under its name.
quick-sum-add = 添加{ $tags }
quick-sum-remove = 移除{ $tags }
quick-sum-move = 移到{ $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = 更多内容见设置 › 快捷键
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = 编辑快速操作…

quick-step-copy = 同时复制到
quick-copy-detail = 无论会话本身移到哪里，都另存一份副本。
quick-no-copy = 不复制
quick-sum-copy = 复制到 { $folder }
quick-one-folder = 在 { $accounts } 中，一封邮件只能在一个文件夹里，复制会变成移动
quick-step-save = 将附件存储到
quick-save-detail = 最先执行；撤销后文件仍会保留。
quick-save-off = 不存储
quick-save-gone = 目前不在这台电脑上：{ $folder }
quick-sum-save = 将附件存储到 { $folder }
quick-saving = { $name }：正在存储附件…
quick-saved = 已存储到 { $folder } 的文件：{ $n }。撤销后仍会保留。
quick-saved-before = 附件已在 { $folder } 中。
quick-no-files = 没有可存储的附件。
quick-saved-only = 列表在此期间已更改，因此未执行其他步骤。
quick-no-save-folder = 无法访问文件夹“{ $folder }”
quick-not-saved = 无法存储“{ $file }”（{ $error }）
quick-not-read = 无法读取附件（{ $error }）
quick-locked = 已加密，无法在此打开
