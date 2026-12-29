# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = 此版本不會自動更新。
system-update-not-here-notice = 此版本不會自動更新。請從 nimbra.me 下載 Nimbra 以取得更新。
system-update-checking = 正在檢查更新項目…
# Linux: while the system installs the newer version.
system-update-installing = 正在更新…
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version } 已準備就緒。
system-update-available = 有可用的 Nimbra { $version }。
system-update-current = Nimbra 已是最新版本。
system-update-check-failed = 無法檢查更新項目。
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = 無法檢查更新項目：{ $error }。
system-update-install-failed = 無法更新。
system-update-install-failed-notice = 無法更新 Nimbra：{ $error }。
# The update's card.
system-update-card-checking = 正在檢查更新項目…
system-update-card-current = 已是最新版本
system-update-card-ready = Nimbra { $version } 已準備就緒。重新啟動即可更新。

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = 更新的版本號碼無效
system-update-error-not-ours = 更新並非來自 Nimbra 的正式版本
system-update-error-no-checksum = 更新沒有有效的檢查碼
system-update-error-not-here = 此版本不會自動更新
system-update-error-not-bundle = 不是從 Nimbra.app 執行
system-update-error-asking = 查詢最新版本時發生錯誤
system-update-error-reading = 讀取最新版本時發生錯誤
system-update-error-no-folder = 沒有資料夾
system-update-error-folder = Nimbra 無法在 { $folder } 中自動更新
system-update-error-no-home = 沒有個人專屬資料夾
system-update-error-making-folder = 建立更新資料夾時發生錯誤
system-update-error-too-large = 更新檔案太大
system-update-error-damaged = 更新已損毀（檢查碼不符）
system-update-error-not-signed = 更新未經 Nimbra 簽署
system-update-error-not-notarized = 更新未經公證
system-update-error-wrong-version = 更新不是 { $version } 版
system-update-error-quarantine = 解除更新的隔離時發生錯誤
system-update-error-system-installs = 此系統會自行安裝更新
system-update-error-downloading = 下載更新時發生錯誤
system-update-error-saving = 儲存更新時發生錯誤
system-update-error-not-deb = 只有以 .deb 安裝的 Nimbra 才能安裝更新
system-update-error-reaching-system = 連線至系統時發生錯誤
system-update-error-not-in-source = 套件來源中還沒有 Nimbra { $version }。請過幾分鐘再試一次
system-update-error-not-installed = 系統未安裝 Nimbra { $version }
system-update-error-no-packagekit = 無法使用 PackageKit（{ $error }）。請從「軟體更新工具」更新 Nimbra
system-update-error-asking-packagekit = 查詢 PackageKit 時發生錯誤
system-update-error-listening-packagekit = 接收 PackageKit 回應時發生錯誤
system-update-error-asking-packagekit-to = 要求 PackageKit 執行 { $method } 時發生錯誤
system-update-error-reading-packagekit = 讀取 PackageKit 時發生錯誤
system-update-error-unfinished = 系統未完成更新
system-update-error-packagekit-stopped = PackageKit 在更新完成前停止了
system-update-error-reaching-packagekit = 連線至 PackageKit 時發生錯誤

# A mailto: link opened from another app.
system-mailto-invalid = 此電子郵件連結無效。
system-mailto-busy = 請先完成或關閉你正在撰寫的郵件，然後再次打開連結。
system-link-not-found = Nimbra 在你的帳號中找不到這封郵件。
system-link-not-understood = Nimbra 無法開啟該連結。
system-eml-unreadable = Nimbra 無法開啟 { $name }：它不是 Nimbra 能讀取的郵件。
system-eml-too-big = { $name } 太大，無法作為郵件開啟。

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = 打開
system-notification-archive = 封存
system-notification-mark-read = 標示為已讀
system-notification-trash = 刪除
system-notification-mark-read-failed = 無法將郵件標示為已讀。
system-notification-archive-failed = 無法封存郵件。
system-notification-trash-failed = 無法刪除郵件。
system-notification-code-copied = 已拷貝驗證碼
system-notification-code-failed = 無法拷貝驗證碼。

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Nimbra 無法保存你未寄出的郵件：它無法讀取其鑰匙圈金鑰。再次結束即會結束並遺失這些郵件。
        [windows] Nimbra 無法保存你未寄出的郵件：它無法讀取其認證管理員金鑰。再次結束即會結束並遺失這些郵件。
       *[linux] Nimbra 無法保存你未寄出的郵件：它無法讀取其金鑰圈金鑰。再次結束即會結束並遺失這些郵件。
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = 「登入時打開」需從 Nimbra.app 執行才能使用。
system-login-item-needs-macos-13 = 「登入時打開」需要 macOS 13 或以上版本。
system-login-item-unavailable = 無法使用「登入時打開」。
system-login-item-refused-macos = macOS 不允許 Nimbra 在登入時打開。請檢查「系統設定 › 一般 › 登入項目」。
system-login-item-off-failed = 無法關閉「登入時打開」。
system-login-item-macos-only = 「登入時打開」目前僅適用於 macOS。
# Linux.
system-login-item-no-settings-folder = 找不到你的設定資料夾。
system-login-item-no-program = 找不到 Nimbra 的程式檔案。
system-login-item-save-failed = 無法儲存登入項目。

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Nimbra 尚未為此桌面環境安裝。
system-mail-app-failed = 無法將 Nimbra 設為預設郵件應用程式。

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = { $n } 封未讀

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj。Nimbra 是採用 GNU General Public License v3.0 或更新版本的自由軟體，完全不提供任何擔保。原始碼請見下方連結。它以 GPUI 和其他開放原始碼程式庫打造，各自採用其授權條款。
system-about-source-code = 原始碼
system-about-license = 授權條款
system-about-changelog = 更新紀錄

# A mailbox that took more than a minute to load.
system-checking-too-slow = 郵件伺服器回應時間過長。請重新載入再試一次。

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = 打開 Nimbra
tray-check = 收取郵件
tray-quit = 結束 Nimbra
tray-still-running = Nimbra 仍在執行
tray-still-running-detail = 它會收取郵件並通知你。再次打開 Nimbra 可恢復視窗，在視窗中按 { -mod }Q 可結束。
