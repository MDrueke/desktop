# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = 顯示或隱藏側邊欄
sidebar-back = 返回
sidebar-forward = 前進
sidebar-check-mail = 收取郵件

## Offline

sidebar-offline = 離線
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting = 離線 · { $n } 項動作等待中
sidebar-offline-detail = 變更會先保存，連線恢復後再送出
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } 回應緩慢
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting = { $n } 項動作等待中
sidebar-waiting-detail = 變更會先保存，伺服器回應後再送出

## Search field

sidebar-search = 搜尋郵件
sidebar-clear-search = 清除搜尋
sidebar-tree-a11y = 信箱

## Section titles, drawn in capitals

sidebar-section-split = 收件匣類別
sidebar-section-accounts = 帳號
sidebar-section-mailbox = 信箱
sidebar-section-labels = 標籤
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = 資料夾
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = 標記
sidebar-section-shared = 共用

## Rows

sidebar-all-inboxes = 所有收件匣
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n } 個已隱藏
sidebar-hide-again = 再次隱藏
sidebar-new-label = 新增標籤
sidebar-new-folder = 新增資料夾
sidebar-new-tag = 新增標記
sidebar-account-folders-a11y = { $account }，資料夾
sidebar-account-labels-a11y = { $account }，標籤
sidebar-new-folder-in = 在 { $account } 中新增資料夾
sidebar-new-label-in = 在 { $account } 中新增標籤
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = 顯示其中的標籤
sidebar-show-folders-inside = 顯示其中的資料夾
sidebar-hide-labels-inside = 隱藏其中的標籤
sidebar-hide-folders-inside = 隱藏其中的資料夾

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = 團隊
sidebar-demo-calendar = 行事曆
sidebar-demo-newsletters = 電子報
sidebar-demo-other = 其他
sidebar-demo-product = 產品
sidebar-demo-design = 設計
sidebar-demo-finance = 財務
sidebar-demo-travel = 旅遊
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = 工作 · 3 個帳號

## Updates, above Settings

# The update card's button.
sidebar-update-restart = 重新啟動
sidebar-update-install = 更新
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } 已準備就緒
sidebar-update-available = 有可用的 Nimbra { $version }
sidebar-update-restart-detail = 重新啟動 Nimbra 以更新
sidebar-update-install-detail = 安裝更新
# $version is the version just installed.
sidebar-just-updated = Nimbra 剛更新至 { $version }
sidebar-read-changelog = 閱讀更新紀錄
sidebar-open-release-notes = 打開版本說明
sidebar-dismiss = 關閉

## The Settings row at the bottom

sidebar-settings = 設定
sidebar-add-account = 加入帳號
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
       *[other] { $n } 個帳號
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = 正在下載郵件
sidebar-counting = 正在計算郵件
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent }%
sidebar-downloading-tip = 正在將郵件儲存到這部電腦，不需伺服器也能開啟和搜尋
sidebar-downloaded = 郵件已下載
