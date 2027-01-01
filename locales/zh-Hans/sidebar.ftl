# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = 显示或隐藏边栏
sidebar-back = 后退
sidebar-forward = 前进
sidebar-check-mail = 收取邮件

## Offline

sidebar-offline = 离线
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting = 离线 · { $n } 项操作等待中
sidebar-offline-detail = 更改会被保留，并在连接恢复后发送
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } 响应缓慢
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting = { $n } 项操作等待中
sidebar-waiting-detail = 更改会被保留，并在服务器响应后发送

## Search field

sidebar-search = 搜索邮件
sidebar-clear-search = 清除搜索
sidebar-tree-a11y = 邮箱

## Section titles, drawn in capitals

sidebar-section-split = 收件箱类别
sidebar-section-accounts = 账户
sidebar-section-mailbox = 邮箱
sidebar-section-labels = 标签
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = 文件夹
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = 标记
sidebar-section-shared = 共享

## Rows

sidebar-all-inboxes = 所有收件箱
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n } 个已隐藏
sidebar-hide-again = 再次隐藏
sidebar-new-label = 新建标签
sidebar-new-folder = 新建文件夹
sidebar-new-tag = 新建标记
sidebar-account-folders-a11y = { $account }，文件夹
sidebar-account-labels-a11y = { $account }，标签
sidebar-new-folder-in = 在 { $account } 中新建文件夹
sidebar-new-label-in = 在 { $account } 中新建标签
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = 显示其中的标签
sidebar-show-folders-inside = 显示其中的文件夹
sidebar-hide-labels-inside = 隐藏其中的标签
sidebar-hide-folders-inside = 隐藏其中的文件夹

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = 团队
sidebar-demo-calendar = 日历
sidebar-demo-newsletters = 简讯
sidebar-demo-other = 其他
sidebar-demo-product = 产品
sidebar-demo-design = 设计
sidebar-demo-finance = 财务
sidebar-demo-travel = 旅行
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = 工作 · 3 个账户

## Updates, above Settings

# The update card's button.
sidebar-update-restart = 重新启动
sidebar-update-install = 更新
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } 已就绪
sidebar-update-available = Nimbra { $version } 现已推出
sidebar-update-restart-detail = 重新启动 Nimbra 以完成更新
sidebar-update-install-detail = 安装更新
# $version is the version just installed.
sidebar-just-updated = Nimbra 已更新到 { $version }
sidebar-read-changelog = 阅读更新日志
sidebar-open-release-notes = 打开发布说明
sidebar-dismiss = 关闭

## The Settings row at the bottom

sidebar-settings = 设置
sidebar-add-account = 添加账户
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
       *[other] { $n } 个账户
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = 正在下载邮件
sidebar-counting = 正在统计邮件
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent }%
sidebar-downloading-tip = 正在将邮件保存到这台电脑，以便无需服务器也能打开和搜索
sidebar-downloaded = 邮件已下载
