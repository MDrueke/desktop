# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = 此版本不会自动更新。
system-update-not-here-notice = 此版本不会自动更新。请从 nimbra.me 下载 Nimbra 以获取更新。
system-update-checking = 正在检查更新…
# Linux: while the system installs the newer version.
system-update-installing = 正在更新…
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version } 已就绪。
system-update-available = Nimbra { $version } 现已推出。
system-update-current = Nimbra 已是最新版本。
system-update-check-failed = 无法检查更新。
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = 无法检查更新：{ $error }。
system-update-install-failed = 无法更新。
system-update-install-failed-notice = 无法更新 Nimbra：{ $error }。
# The update's card.
system-update-card-checking = 正在检查更新…
system-update-card-current = 已是最新版本
system-update-card-ready = Nimbra { $version } 已就绪。重新启动以完成更新。

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = 更新的版本号无效
system-update-error-not-ours = 该更新并非来自 Nimbra 的发布版本
system-update-error-no-checksum = 该更新没有有效的校验和
system-update-error-not-here = 此版本不会自动更新
system-update-error-not-bundle = 未从 Nimbra.app 运行
system-update-error-asking = 查询最新版本时出错
system-update-error-reading = 读取最新版本时出错
system-update-error-no-folder = 没有文件夹
system-update-error-folder = Nimbra 无法在 { $folder } 中自行更新
system-update-error-no-home = 没有个人文件夹
system-update-error-making-folder = 创建更新文件夹时出错
system-update-error-too-large = 更新文件太大
system-update-error-damaged = 更新文件已损坏（校验和不匹配）
system-update-error-not-signed = 该更新未经 Nimbra 签名
system-update-error-not-notarized = 该更新未经公证
system-update-error-wrong-version = 该更新不是 { $version } 版本
system-update-error-quarantine = 解除更新文件的隔离时出错
system-update-error-system-installs = 此系统会自行安装更新
system-update-error-downloading = 下载更新时出错
system-update-error-saving = 存储更新时出错
system-update-error-not-deb = 只有通过 .deb 安装的 Nimbra 才能安装更新
system-update-error-reaching-system = 连接系统时出错
system-update-error-not-in-source = 软件包源中尚无 Nimbra { $version }。请几分钟后再试
system-update-error-not-installed = 系统未安装 Nimbra { $version }
system-update-error-no-packagekit = PackageKit 不可用（{ $error }）。请通过“软件更新器”更新 Nimbra
system-update-error-asking-packagekit = 向 PackageKit 发出请求时出错
system-update-error-listening-packagekit = 监听 PackageKit 时出错
system-update-error-asking-packagekit-to = 请求 PackageKit 执行 { $method } 时出错
system-update-error-reading-packagekit = 读取 PackageKit 时出错
system-update-error-unfinished = 系统未完成更新
system-update-error-packagekit-stopped = PackageKit 在更新完成前停止
system-update-error-reaching-packagekit = 连接 PackageKit 时出错

# A mailto: link opened from another app.
system-mailto-invalid = 此电子邮件链接无效。
system-mailto-busy = 请完成或关闭你正在撰写的邮件，然后再次打开该链接。
system-link-not-found = Nimbra 在你的账户中找不到这封邮件。
system-link-not-understood = Nimbra 无法打开该链接。
system-eml-unreadable = Nimbra 无法打开 { $name }：它不是 Nimbra 能读取的邮件。
system-eml-too-big = { $name } 太大，无法作为邮件打开。

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = 打开
system-notification-archive = 归档
system-notification-mark-read = 标记为已读
system-notification-trash = 删除
system-notification-mark-read-failed = 无法将邮件标记为已读。
system-notification-archive-failed = 无法归档邮件。
system-notification-trash-failed = 无法删除邮件。
system-notification-code-copied = 已拷贝验证码
system-notification-code-failed = 无法拷贝验证码。

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Nimbra 无法保留你未发送的邮件：它无法读取钥匙串中的密钥。再次退出将会退出并丢失这些邮件。
        [windows] Nimbra 无法保留你未发送的邮件：它无法读取凭据管理器中的密钥。再次退出将会退出并丢失这些邮件。
       *[linux] Nimbra 无法保留你未发送的邮件：它无法读取密钥环中的密钥。再次退出将会退出并丢失这些邮件。
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = “登录时打开”需要从 Nimbra.app 运行。
system-login-item-needs-macos-13 = “登录时打开”需要 macOS 13 或更高版本。
system-login-item-unavailable = “登录时打开”不可用。
system-login-item-refused-macos = macOS 不允许 Nimbra 在登录时打开。请检查“系统设置 › 通用 › 登录项”。
system-login-item-off-failed = 无法关闭“登录时打开”。
system-login-item-macos-only = “登录时打开”目前仅在 macOS 上可用。
# Linux.
system-login-item-no-settings-folder = 找不到你的设置文件夹。
system-login-item-no-program = 找不到 Nimbra 的程序文件。
system-login-item-save-failed = 无法存储登录项。

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Nimbra 未针对此桌面安装。
system-mail-app-failed = 无法将 Nimbra 设为默认邮件应用。

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = { $n } 封未读

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj。Nimbra 是采用 GNU General Public License v3.0 或更高版本的自由软件，不提供任何担保。其源代码位于下方链接。它基于 GPUI 及其他开源库构建，各库遵循各自的许可证。
system-about-source-code = 源代码
system-about-license = 许可证
system-about-changelog = 更新日志

# A mailbox that took more than a minute to load.
system-checking-too-slow = 邮件服务器响应时间过长。请重新载入以重试。

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = 打开 Nimbra
tray-check = 收取邮件
tray-quit = 退出 Nimbra
tray-still-running = Nimbra 仍在运行
tray-still-running-detail = 它会收取邮件并通知你。再次打开 Nimbra 可恢复窗口，在窗口中按 { -mod }Q 可退出。
