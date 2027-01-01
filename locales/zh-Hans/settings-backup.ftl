# Settings › General › Backup

settings-backup = 备份
settings-backup-title = 备份设置
# Shown under the buttons until one is used.
settings-backup-detail = 偏好设置、账户、签名、模板、过滤器、地址、备注、标签颜色、颜色规则、智能邮箱、快捷键、快速操作和轻扫操作，都在一个文件中。颜色规则和智能邮箱包含你填写的地址和字词。不包含密码、登录信息和邮件。该文件未加密。
settings-backup-export = 导出…

# The settings as a file someone edits by hand.
settings-file-title = 设置文件
settings-file-detail = JSON 格式的偏好设置和快捷键，可供编辑，或与你的其他配置文件放在一起。在文件中所做的更改会在你返回 Nimbra 时生效。不包含账户。
settings-file-open = 打开文件
settings-file-not-an-object = 其中没有设置
settings-file-not-read = 无法读取设置文件，未做任何更改：{ $error }
settings-file-not-made = 无法创建设置文件：{ $error }
settings-file-not-saved = 无法存储设置文件，因此其中没有你在设置中所做的更改：{ $error }
settings-backup-import = 导入…
# The button of the system's Open dialog.
settings-backup-import-prompt = 导入
# { $error } is the system's reason, in English.
settings-backup-not-made = 无法创建备份：{ $error }
# { $name } is the file's name.
settings-backup-saved = 已存储为“{ $name }”。请将其保存在安全的地方。
settings-backup-saved-without-filters = 无法读取 { $accounts } 的过滤器，因此文件中不包含它们。
settings-backup-not-saved = 无法存储“{ $name }”：{ $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = 无法打开该文件：{ $error }
settings-backup-not-read = 无法读取该文件：{ $error }
# After importing. { $name } is the file's name.
settings-backup-imported = 已从“{ $name }”导入。
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = 请在侧边栏中登录 { $accounts }。
settings-backup-imported-templates-skipped = 有 { $n } 个模板无法添加。
settings-backup-imported-filters-skipped = 有 { $n } 个过滤器无法添加。
settings-backup-imported-filters-failed = 无法添加 { $accounts } 的过滤器。
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
       *[other] 已从“{ $name }”导入。请添加 { $accounts }，然后再次导入以恢复其签名。
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by ", ".
settings-backup-list = { $rest } 和 { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = 、

## The dialog before importing

settings-backup-replace-title = 要替换你的设置吗？
settings-backup-replace = 替换
# { $name } is the file's name.
settings-backup-replace-detail = 你的偏好设置、颜色规则、智能邮箱、快捷键、快速操作和轻扫操作将替换为“{ $name }”中的内容。
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = 你的偏好设置、颜色规则、智能邮箱、快捷键、快速操作和轻扫操作将替换为“{ $name }”中的内容，{ $accounts } 的签名、地址和标签颜色也是如此。
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
       *[other] { $accounts } 不在这台{ -device }上：请添加，然后再次导入以恢复其签名。
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = 它还会添加 { $accounts }（未登录）：导入完成后请登录。
settings-backup-replace-spaces = 其中的 { $n } 个空间将替换你现有的空间。
settings-backup-replace-templates = 它会在你现有的模板之外再添加 { $n } 个。
settings-backup-replace-filters = 它会在你现有的过滤器之外再添加 { $n } 个。
settings-backup-replace-filters-trash = 其中 { $n } 个会将邮件移到废纸篓。
