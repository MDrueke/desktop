# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = 檢視
app-cancel = 取消
app-settings-window = 設定

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra 無法從{ -secrets }讀取你的登入資訊。沒有刪除任何資料，你仍保持登入。請再試一次，如果{ $os ->
        [linux] 你的桌面環境
       *[other] {" "}{ -os }{" "}
    }詢問，請允許存取。
app-keychain-waiting = { $os ->
        [linux] 你的桌面環境
       *[other] { -os }{" "}
    }可能正在要求你輸入密碼或授予權限，視窗也許在其他視窗後方。一收到回應，Nimbra 就會繼續。
app-store-unavailable = Nimbra 無法打開保存在這部{ -device }上的資料。沒有刪除任何資料。請允許存取{ $os ->
        [macos] 鑰匙圈
        [windows] 認證管理員
       *[linux] 金鑰圈
    }，然後重新打開 Nimbra。
app-keyring-unavailable = Nimbra 無法儲存或讀取你的登入資訊：金鑰圈沒有啟動。請安裝或啟動提供 Secret Service 的金鑰圈，例如 GNOME Keyring、KWallet 或 KeePassXC，然後再試一次。

## Mailbox names, as titles.

app-view-all-inboxes = 所有收件匣
app-view-inbox = 收件匣
app-view-primary = 聯絡人
app-view-updates = 通知
app-view-promotions = 電子報
app-view-social = 社交網路
app-view-other = 其他
app-view-starred = 已加星號
app-view-snoozed = 已延後
app-view-reminders = 提醒
app-view-screener = Gatekeeper
app-view-scheduled = 已排程
app-view-files = 檔案
app-view-drafts = 草稿
app-view-sent = 寄件備份
app-view-done = 完成
app-view-all-mail = 所有郵件
app-view-archive = 封存
app-view-important = 重要郵件
app-view-spam = 垃圾郵件
app-view-trash = 垃圾桶
# Settings › Appearance › Mailbox names: what Apple Mail (junk) and Outlook (the others) call
# Spam, Sent and Trash. Use the words those apps have in your language.
app-view-junk = 垃圾郵件
app-view-junk-email = 垃圾郵件
app-view-sent-items = 寄件備份
app-view-deleted-items = 刪除的郵件
app-view-search = 搜尋
# A label whose name is not known yet.
app-view-label = 標籤
app-view-blocked = 已封鎖

## Search fields.

app-search-placeholder = 搜尋郵件
app-finder-placeholder = 搜尋郵件、聯絡人和主旨
app-palette-placeholder = 輸入指令、信箱或要搜尋的字詞
app-label-name = 標籤名稱

## Notices.

app-list-changed = 列表在此期間有所變動，因此未執行任何動作。
# { $whose } is the account’s address.
app-other-sign-in-expired = { $whose } 的登入已過期。切換至該帳號以重新連線。
app-another-sign-in-expired = 另一個帳號的登入已過期。切換至該帳號以重新連線。
app-portable-unguarded = Nimbra 無法將它在此磁碟機上的資料夾設為僅限你使用。使用這台電腦的其他人可以開啟和變更它們。
app-microsoft-expired = 你的 Microsoft 登入已過期。請重新登入以繼續。
app-password-refused = 伺服器不再接受此帳號的密碼。請重新登入以繼續。
app-token-refused = 伺服器不再接受此帳號的 API 權杖。請重新登入以繼續。
app-google-expired = 你的 Google 登入已過期。請重新連線以繼續。

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [1] 要永久刪除嗎？
       *[other] 要永久刪除 { $n } 個對話嗎？
    }
app-delete-forever-body = 它們會從伺服器上永久刪除。此動作無法還原。
app-delete-forever = 永久刪除
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = 要允許 { $name } 嗎？
app-allow-assistant-body = { $name } 想要使用 Nimbra 的助理工具。它只能存取你在「設定 › MCP 助理」中開啟的帳號，而且在寄出任何郵件之前，Nimbra 都會先詢問你。它讀取的郵件會傳送給該助理的供應商。
app-allow-assistant = 允許
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = 要代替 { $name } 寄出嗎？
app-assistant-send-body = { $name } 用 { $account } 寫了這封郵件。你可以直接寄出，也可以先編輯。寄出後的幾秒內仍可還原。
app-assistant-send = 寄出
app-assistant-edit = 編輯
app-assistant-send-new = 新
app-assistant-send-from = 寄件人
app-assistant-send-to = 收件人
app-assistant-send-cc = 副本
app-assistant-send-bcc = 密件副本
app-assistant-send-subject = 主旨
app-assistant-send-files = 檔案
app-assistant-delete-title = 刪除這份草稿？
app-assistant-send-unknown = 你從未寫信給 { $people }。
app-assistant-send-in = { $n } 秒後寄出
app-assistant-sending = 正在代替 { $name } 寄出…
app-assistant-unsent = 尚未寄出。草稿仍在「草稿」中。
# Edit was pressed on an assistant's message while another one is being written in Nimbra.
app-assistant-edit-busy = 請先完成或關閉 Nimbra 中打開的內容，再編輯這封郵件。
# Edit was pressed on it, but its draft had been changed meanwhile: the composer shows that one.
app-assistant-edit-changed = 此草稿在此期間已更改。這裡顯示的是目前版本，不包含你在對話中所做的更改。
# In the command palette, while an assistant's question waits in its own window: goes to it.
app-assistant-answer = 回答助理的問題
# How many people a message goes to, over a list too long to show whole. { $n } is 4 or more.
app-assistant-send-people =
    { $n ->
       *[other] { $n } 位收件人
    }
app-assistant-filter-title = 允許 { $name } 加入篩選器嗎？
app-assistant-filter-body = { $name } 想為 { $account } 加入這個篩選器。從現在起，它會整理那裡的新郵件。你可以在「設定 › 篩選器」中更改。
app-assistant-filter-delete-title = 允許 { $name } 刪除篩選器嗎？
app-assistant-filter-delete-body = { $name } 想從 { $account } 刪除這個篩選器。已整理的郵件會留在原處。
# An assistant asks to set up a smart mailbox or change a setting, which is shown below.
# { $name } is the assistant.
app-assistant-smart-title = 允許 { $name } 加入智慧型信箱嗎？
app-assistant-smart-body = { $name } 想將這個智慧型信箱加入側邊欄。它只會列出郵件，不會移動任何內容。
app-assistant-smart-add = 加入智慧型信箱
app-assistant-smart-change-title = 允許 { $name } 變更智慧型信箱嗎？
# { $mailbox } is the name it has now.
app-assistant-smart-change-body = { $name } 想將「{ $mailbox }」變更為以下內容。
app-assistant-smart-delete-title = 允許 { $name } 刪除智慧型信箱嗎？
app-assistant-smart-delete-body = { $name } 想刪除這個智慧型信箱。其中列出的郵件會留在原處。
# Before what else a smart mailbox lists: "Include messages from Trash".
app-assistant-smart-also = 此外
app-assistant-change = 變更
app-assistant-setting-title = 允許 { $name } 變更設定嗎？
app-assistant-setting-body = { $name } 想變更這項設定。你可以在「設定」中改回來。
app-assistant-setting = 設定
app-assistant-setting-now = 目前
# Before the value the setting would have.
app-assistant-setting-then = 變更為
app-assistant-setting-on = 開啟
app-assistant-setting-off = 關閉
app-assistant-suggest-title = 允許 { $name } 對這份草稿提出修改建議嗎？
app-assistant-suggest-body = { $name } 想對 { $account } 中的「{ $subject }」提出修改建議。你可以在郵件中接受或拒絕。在你結束 Nimbra 之前，它可以讀取你在這份草稿中輸入的內容，並再次提出建議。
app-assistant-settings-title = { $n ->
        [1] 允許 { $name } 變更設定嗎？
       *[other] 允許 { $name } 變更 { $n } 項設定嗎？
    }
app-assistant-settings-body = { $n ->
        [1] { $name } 想變更這項設定。你可以在「設定」中改回來。
       *[other] { $name } 想一起變更這些設定。你可以在「設定」中改回來。
    }
# A setting's value now, then the one an assistant would give it: "Off → On".
app-assistant-settings-change = { $from } → { $to }
# In place of a value: there is none, such as an action with no keys.
app-assistant-settings-none = 無
# A keyboard shortcut an assistant would change. $action is what it does ("Archive").
app-assistant-settings-shortcut = 快速鍵：{ $action }
app-assistant-settings-hide-sidebar = 隱藏側邊欄
app-assistant-settings-hidden-mailboxes = 已隱藏的信箱
app-full-access-title = 還需要一項權限
app-full-access-body = 永久刪除需要 Google 的完整郵件存取權，Nimbra 在需要之前不會要求此權限。Google 會在你的瀏覽器中打開以進行授權；在你允許之前，不會刪除任何郵件。
app-full-access-continue = 在瀏覽器中繼續
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] 要清空垃圾郵件嗎？
       *[trash] 要清空垃圾桶嗎？
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [1] 「垃圾郵件」中的所有內容都會從伺服器上永久刪除。此動作無法還原。
           *[other] 全部 { $n } 個帳號中「垃圾郵件」的所有內容，都會從伺服器上永久刪除。此動作無法還原。
        }
       *[trash] { $n ->
            [1] 「垃圾桶」中的所有內容都會從伺服器上永久刪除。此動作無法還原。
           *[other] 全部 { $n } 個帳號中「垃圾桶」的所有內容，都會從伺服器上永久刪除。此動作無法還原。
        }
    }
app-empty-bin = { $bin ->
        [spam] 清空垃圾郵件
       *[trash] 清空垃圾桶
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = 要刪除「{ $name }」嗎？
app-delete-folder-body = 這是此帳號伺服器上的資料夾：它會連同其中的郵件一起刪除。
app-delete-label-body = 此標籤會從 Gmail 移除。原本套用此標籤的郵件會保留在原處。
# A label of a JMAP account (Fastmail): its server, not Gmail. “Done” is app-view-done.
app-delete-jmap-label-body = 此標籤會從你的郵件伺服器移除。只在此標籤下的郵件會移到「完成」，其餘郵件會保留在原處。
app-delete-proton-label-body = 此標籤會從 Proton Mail 移除。原本套用此標籤的郵件會保留在原處。
app-delete-proton-folder-body = 此資料夾會從 Proton Mail 移除。其中的郵件會保留在「所有郵件」中。
# A tag of an IMAP account (a keyword on its messages).
app-delete-tag-body = 此標記會從你郵件伺服器上的郵件移除。郵件會保留在原處。
app-delete-folder = 刪除資料夾
app-delete-label = 刪除標籤
app-delete-tag = 刪除標記
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [1] 它會從此帳號移除：
       *[other] 有 { $n } 個帳號使用此標籤。請選擇要從哪些帳號移除：
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = 重新登入
app-status-sign-in = 登入
app-status-microsoft-ended = Microsoft 已結束此帳號的登入。Nimbra 會在你的瀏覽器中打開 Microsoft 以重新登入。
app-status-waiting-microsoft = 正在等待 Microsoft
app-status-waiting-google = 正在等待 Google
app-status-finish-in-browser = 請在瀏覽器中完成登入，然後回到這裡。
app-status-google-app-password = Google 不再接受此帳號的應用程式密碼。請使用新的應用程式密碼重新登入。
app-status-jmap-password = 伺服器不再接受此帳號的密碼。請重新登入，或使用伺服器提供的應用程式密碼或 API 金鑰。
app-status-jmap-token = 伺服器不再接受此帳號的 API 權杖。請使用新的權杖重新登入。
app-status-own-servers = 郵件伺服器不再接受此帳號的密碼。請重新登入；如果帳號使用兩步驟登入，請使用應用程式密碼。
app-status-connect = 連接你的收件匣
app-status-first-gmail = 使用你 Google 帳戶的應用程式密碼加入 Gmail，或加入任何其他地址。你的郵件會加密保存在這部{ -device }上。
app-status-add-gmail = 加入 Gmail
app-status-google = Nimbra 會在你的瀏覽器中打開 Google 以登入。它可以讀取和封存你的郵件，並寄出你撰寫的內容。永久刪除郵件前，會先向 Google 請求你的許可。
app-status-connect-gmail = 連接 Gmail
app-status-failed = 發生問題
app-status-try-again = 再試一次
app-status-waiting-secrets = { $os ->
        [macos] 正在等待鑰匙圈
        [windows] 正在等待認證管理員
       *[linux] 正在等待金鑰圈
    }
app-status-fetching = 正在取得你的收件匣
app-status-few-seconds = 這需要幾秒鐘。
app-welcome-private = Nimbra 透過你的服務供應商登入。你的郵件會加密保存在這部{ -device }上。
app-status-other-address = 使用其他地址
app-google-before = 之前用 Google 登入過？
app-use-google-sign-in = 使用 Google 登入
app-google-stuck = 卡在 Google 的頁面？
app-use-app-password = 使用應用程式密碼

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = 通知運作正常。
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
       *[other] 還有 { $n } 封新郵件
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = 尚未收到回覆
app-mailbox-back-from-snooze = 延後時間已到
# An account whose server has stopped answering, or several ("Work, Home +1"); { $time }
# is when it last answered: "9:41 PM", with the date when not today.
app-mailbox-last-updated = { $account }：上次更新 { $time }
# The same, when it has not answered since Nimbra started.
app-mailbox-not-checked = { $account }：無法檢查新郵件
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = 草稿未刪除：{ $error }
app-mailbox-account-offline = 該帳號目前離線。恢復連線後就會套用變更。

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = 請加入一個用來寄信的帳號，或改為拷貝報告。
app-diagnostics-composing = 請先完成或關閉你正在撰寫的郵件，然後再試一次。
app-diagnostics-not-opened = 無法打開郵件。請改為拷貝報告。
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    發生了什麼事？你當時在做什麼？{"\u000A"}{"\u000A"}{"\u000A"}已附上診斷報告。報告中不包含任何郵件、地址或密碼。

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = 根據這部 Mac 上的聯絡人建議地址、在搜尋中找到聯絡人並顯示他們的照片。不會傳送任何資料。
app-contacts-restricted = 這部 Mac 無法使用 Apple「聯絡人」。
app-contacts-denied = Nimbra 未獲允許讀取你的聯絡人。你可以在「系統設定」中允許。
app-contacts-not-asked = Nimbra 需要你的許可才能讀取你的聯絡人。
app-contacts-waiting = 正在等待 macOS 向你請求存取權。
app-contacts-not-read = 無法讀取你的聯絡人。
app-contacts-reading = 正在讀取你的聯絡人。
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] 這部 Mac 上沒有含電子郵件地址的聯絡人。
       *[other] { $count } 位聯絡人有電子郵件地址。
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = 已保存{ $date }以來的郵件
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
       *[other] 正在計算郵件：目前 { $count } 個對話
    }
# With conversations off, after the conversations: their messages one by one, listed
# before they download. { $n } is the count, for the plural; { $count } is the same
# count as shown ("12,350").
app-kept-listing-messages = { $n ->
       *[other] 正在列出郵件：目前 { $count } 封
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
       *[other] 正在下載郵件：還剩 { $count } 個對話
    }
app-kept-paused-offline = 您已離線
app-kept-paused-signed-out = 已登出。請重新登入以繼續
app-kept-paused-slow-down = 伺服器要求放慢速度
app-kept-paused-no-answer = 伺服器沒有回應
app-kept-paused-daily-limit = 已達每日下載上限
app-kept-paused-retry = { $why }。將於 { $time } 重試
app-kept-paused-retry-day = { $why }。將於 { $when } 重試

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = { $os ->
        [macos] 下載項目
       *[other] 下載
    }

## The loading screen, while the first load waits for the server.

app-loading-slow = 郵件伺服器需要一些時間回應：大型信箱首次載入可能需要幾分鐘。Nimbra 會自動持續嘗試，你不需要做任何事。
app-loading-rate-limited = 郵件服務要求 Nimbra 暫時放慢速度。它會自動持續嘗試，你不需要做任何事。

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit), under app-cooldown-title. { $account } is its
# address.
app-cooldown-card = 已達到郵件服務的限制：{ $account }
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = { $time } 後重試
# The same, once the wait is over and it is being checked.
app-cooldown-now = 正在重試…
# The card's title, and the notification when that starts.
app-cooldown-title = 同步已暫停
app-cooldown-body = { $account } 已達到其郵件服務的限制。Nimbra 會在 { $time } 後自動重試。

## For screen readers: the main window's panes.

# The list of conversations beside the sidebar.
app-list-a11y = 對話
app-file-window-failed = 無法開啟檔案視窗：{ $error }
