# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = 新增空間
# Before there are Spaces: the switcher's one item, standing for every account (its tooltip,
# then what screen readers say), and the one row of its right-click menu.
spaces-home = 首頁
spaces-home-a11y = 首頁，所有帳號
spaces-hide-switcher = 隱藏空間切換器
# The name of the Space the other accounts are in when the first Space is made.
spaces-first-name = 個人
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = 空間 { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] 沒有帳號
       *[other] { $n } 個帳號
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = 工作
spaces-sample-side = 副業專案
palette-deliver-sample = 投遞範例郵件

## New Space and Edit Space

spaces-new-title = 新增空間
spaces-edit-title = 編輯空間
spaces-name-placeholder = 名稱
spaces-icon = 圖像
spaces-color = 顏色
spaces-accounts = 帳號
spaces-accounts-note = 勾選的帳號會從所在空間移到這裡。
spaces-create = 建立
spaces-save = 儲存

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = 打造屬於你的{ $name }。
spaces-empty-list = 此空間中還沒有帳號。
spaces-empty-sidebar = 還沒有帳號
spaces-empty-line = 空間有自己的收件匣、搜尋和寄件者選單，與你的其他空間分開。加入一個帳號，或將帳號移到這裡。
spaces-empty-add = 加入帳號
spaces-empty-move-heading = 或將帳號移到這裡
spaces-empty-move = 移到這裡
spaces-empty-move-a11y = 將 { $address } 移到{ $space }
spaces-empty-show-all = 顯示全部 { $n } 個
spaces-empty-keys = 使用 { $first } 至 { $last } 切換空間

## A Space's right-click menu

spaces-menu-rename = 重新命名…
spaces-menu-icon = 圖像
spaces-menu-color = 顏色
spaces-menu-mute = 將通知設為靜音
spaces-menu-unmute = 取消通知靜音
spaces-menu-badge-hide = 從標記中隱藏
spaces-menu-badge-show = 在標記中顯示
spaces-menu-delete = 刪除空間…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
       *[other] { $name }，{ $n } 封未讀
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
       *[other] { $name }，{ $n } 封未讀，已靜音
    }
# The handle a row is dragged by.
spaces-reorder = 重新排序
spaces-color-none = 無顏色
spaces-color-red = 紅色
spaces-color-orange = 橙色
spaces-color-yellow = 黃色
spaces-color-green = 綠色
spaces-color-mint = 薄荷綠
spaces-color-teal = 藍綠色
spaces-color-blue = 藍色
spaces-color-purple = 紫色
spaces-color-pink = 粉紅色
spaces-color-gray = 灰色
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = 字母
spaces-icon-house = 房子
spaces-icon-briefcase = 公事包
spaces-icon-user = 人
spaces-icon-users = 多人
spaces-icon-heart = 愛心
spaces-icon-star = 星星
spaces-icon-rocket = 火箭
spaces-icon-code = 程式碼
spaces-icon-book-open = 書
spaces-icon-sparkles = 閃光
spaces-icon-layers = 圖層
spaces-icon-zap = 閃電
spaces-icon-mail = 郵件
spaces-icon-palette = 調色盤

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = 要刪除「{ $name }」嗎？
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = 其帳號會移到「{ $first }」。不會刪除任何郵件。
spaces-delete-confirm = 刪除空間

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = 前往空間「{ $name }」
shortcuts-action-next-space = 下一個空間
shortcuts-action-prev-space = 上一個空間
shortcuts-fixed-go-space = 前往空間

## Settings › Spaces

settings-tab-spaces = 空間
# Before there are Spaces: what they are, under the page's title.
settings-spaces-lede = 將工作與生活分開：空間會將你的帳號分組，側邊欄一次只顯示一個。
settings-spaces-point-inbox = 獨立的收件匣
settings-spaces-point-inbox-detail = 側邊欄、所有收件匣、搜尋和寄件者選單只會顯示該空間的帳號。
settings-spaces-point-switch = 快速切換
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-point-switch-detail = 在側邊欄底部、使用 { $first } 至 { $last }，或以兩指滑動。
settings-spaces-point-mute = 靜音時保持安靜
settings-spaces-point-mute-detail = 已靜音的空間不會傳送通知，也不會顯示標記，只會顯示一個灰點。
# Beside New Space.
settings-spaces-new-note = 建立時選擇它的帳號。其餘帳號維持不變。
# With Spaces: beside the switcher at the top of the page. { $first } and { $last } as above.
settings-spaces-intro-short = 每個空間都有自己的收件匣、搜尋和寄件者選單。在側邊欄底部、使用 { $first } 至 { $last } 或以兩指滑動切換。
settings-spaces-switcher = 顯示空間切換器
settings-spaces-switcher-detail = 即使還沒建立空間，也會顯示在側邊欄底部。
# The same setting while there are Spaces: then the switcher always shows.
settings-spaces-switcher-detail-on = 有一個或更多空間時一律顯示。關閉時，沒有空間就會隱藏。
settings-spaces-count =
    { $n ->
        [0] 沒有帳號
       *[other] { $n } 個帳號
    }
settings-spaces-muted = 已靜音
settings-spaces-off-badge = 不計入標記
settings-spaces-empty = 將帳號拖到這裡。

## An account's page in Settings › Accounts

settings-account-space = 空間
settings-account-space-detail = 只有打開此空間時才會顯示其郵件。
