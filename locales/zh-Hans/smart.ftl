# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = 智能邮箱
smart-new = 新建智能邮箱
smart-edit = 编辑智能邮箱…
smart-delete = 删除智能邮箱

smart-title-new = 新建智能邮箱
smart-title-edit = 编辑智能邮箱
smart-name = 名称
smart-name-hint = 智能邮箱名称
# Before and after the choice between any and all.
smart-match-before = 包含符合以下
smart-match-after = 条件的邮件：
smart-match = 需要符合多少个条件
smart-any = 任一
smart-all = 所有
smart-field = 条件检查的内容
smart-how = 匹配方式
smart-value = 值
smart-value-hint = 值
smart-choose = 选择…
# After a number of days.
smart-days = 天内
smart-condition-a11y = 条件 { $n }
smart-remove = 移除条件 { $n }
smart-add = 添加条件
smart-include-trash = 包括“废纸篓”中的邮件
smart-include-sent = 包括“已发送”中的邮件
smart-save = 存储
smart-too-long = 单次搜索的内容太多。请删除一个条件或将其缩短。

## Settings › Smart mailboxes

settings-tab-smart = 智能邮箱
settings-smart-what = 列出符合其条件的邮件，无论邮件在哪里。不会移动任何邮件。
settings-smart-none = 没有智能邮箱
settings-smart-how = 要创建智能邮箱，请选择“新建智能邮箱”，或按边栏中的 +。
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = 符合任一：{ $conditions }
settings-smart-all = 符合所有：{ $conditions }
settings-smart-delete-detail = 其中列出的邮件会留在原处。

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = 从 Apple Mail 导入
smart-import-what = 导入你在这台 Mac 的“邮件”中拥有的智能邮箱。
smart-import-choose = 导入…
# The button of the window a file is chosen in.
smart-import-prompt = 导入
smart-imported = { $n ->
   *[other] 已从 Apple Mail 导入 { $n } 个智能邮箱。
}
smart-import-none = Apple Mail 中没有此处尚未包含的智能邮箱。
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = 因包含 Nimbra 没有的条件而略过：{ $names }。
smart-import-unreadable = 该文件不包含 Apple Mail 的智能邮箱。请选取 SyncedSmartMailboxes.plist。
# While the window a file is chosen in is open.
smart-import-which = 请选取 ~/Library/Mail/V10/MailData 中的 SyncedSmartMailboxes.plist。Library 文件夹是隐藏的：按 ⇧⌘G 并输入路径。
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = 这是 iCloud 保留的副本，可能稍有滞后。若要改用“邮件”自己的文件，请选取该文件。
smart-import-file = 选取文件…

## What a condition looks at

smart-field-message = 整封邮件
smart-field-from = 发件人
smart-field-recipient = 任一收件人
smart-field-subject = 主题
smart-field-received = 接收日期
smart-field-account = 账户
smart-field-flagged = 邮件已加星标
smart-field-unflagged = 邮件未加星标
smart-field-read = 邮件已读
smart-field-unread = 邮件未读
smart-field-in-mailbox = 邮件在此邮箱中
smart-field-not-in-mailbox = 邮件不在此邮箱中
smart-field-attachments = 包含附件
smart-field-attachment-name = 任一附件名称

## How it matches

smart-how-contains = 包含
smart-how-contains-not = 不包含
smart-how-begins = 开头为
smart-how-ends = 结尾为
smart-how-is = 是
smart-how-is-not = 不是
smart-how-today = 是今天
smart-how-within = 在最近
smart-how-not-within = 不在最近
