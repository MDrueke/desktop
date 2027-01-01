## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }：{ $n ->
       *[other] { $n } 個對話
    }
# Everything was as the action would set it.
quick-nothing = { $name }：無需變更。
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
       *[other] { $n } 個對話維持原樣：{ $why }。
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
       *[other] { $accounts }沒有資料夾「{ $folder }」
    }
quick-no-tag =
    { $count ->
       *[other] { $accounts }沒有標籤「{ $tag }」
    }
quick-not-connected =
    { $count ->
       *[other] { $accounts }未連線
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
       *[other] 尚未取得{ $accounts }的資料夾，請先打開一次該帳號
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = 位於草稿、垃圾郵件或垃圾桶中
# Reminders are kept with the mail on this computer.
quick-no-reminders = 無法打開這部{ -device }上保存的郵件，因此沒有辦法讓它們回來
# Several account names.
quick-two = { $one }和{ $two }
quick-more = { $one }、{ $two }和另外 { $n } 個

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = 新增
quick-edit = 編輯
quick-delete = 刪除
quick-delete-question = 要刪除「{ $name }」嗎？
# The page's title.
quick-title-new = 新增快速動作
quick-title-edit = 編輯快速動作
quick-name = 名稱
# An example of a name.
quick-name-placeholder = 電子報
quick-key = 按鍵
quick-key-detail = 作用於打開的對話或所選對話。
quick-key-clear = 移除按鍵
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } 目前用於{ $names }。儲存後會改用於此動作。
# The heading over the steps below.
quick-steps = 步驟
quick-step-read = 已讀或未讀
quick-step-star = 星號
quick-step-add-tags = 加入標籤
quick-step-remove-tags = 移除標籤
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = 提醒我
quick-no-reminder = 不提醒
quick-remind-detail = 對話會離開收件匣，到時再回來。
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = 延後：{ $when }
# Where the conversation goes, after the other steps.
quick-step-then = 然後
# A step's options; the first leaves the conversation as it is.
quick-as-is = 維持不變
quick-mark-read = 標示為已讀
quick-mark-unread = 標示為未讀
quick-star-on = 加上星號
quick-star-off = 移除星號
quick-choose-tag = 選擇標籤…
quick-no-tags = 還沒有標籤
quick-all-tags = 沒有其他標籤
# The ✕ on a tag in the list.
quick-tag-off = 從列表中移除「{ $tag }」
quick-then-stay = 留在原處
quick-then-archive = 封存
quick-then-move = 移動
quick-folder = 資料夾
quick-folder-detail = 在每個對話所屬的帳號中依名稱尋找。
quick-choose-folder = 選擇資料夾…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = 目前沒有帳號包含：{ $names }
quick-save = 儲存
quick-needs = 需要一個名稱和至少一個步驟。
# Its steps in a line, under its name.
quick-sum-add = 加入{ $tags }
quick-sum-remove = 移除{ $tags }
quick-sum-move = 移到{ $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = 更多內容請見設定 › 快速鍵
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = 編輯快速動作…

quick-step-copy = 同時複製到
quick-copy-detail = 無論對話本身移到哪裡，都另存一份副本。
quick-no-copy = 不複製
quick-sum-copy = 複製到 { $folder }
quick-one-folder = 在 { $accounts } 中，一封郵件只能在一個檔案夾裡，複製會變成移動
quick-step-save = 將附件儲存到
quick-save-detail = 最先執行；還原後檔案仍會保留。
quick-save-off = 不儲存
quick-save-gone = 目前不在這部電腦上：{ $folder }
quick-sum-save = 將附件儲存到 { $folder }
quick-saving = { $name }：正在儲存附件…
quick-saved = 已儲存到 { $folder } 的檔案：{ $n }。還原後仍會保留。
quick-saved-before = 附件已在 { $folder } 中。
quick-no-files = 沒有可儲存的附件。
quick-saved-only = 列表在此期間已更改，因此未執行其他步驟。
quick-no-save-folder = 無法取用檔案夾「{ $folder }」
quick-not-saved = 無法儲存「{ $file }」（{ $error }）
quick-not-read = 無法讀取附件（{ $error }）
quick-locked = 已加密，無法在此開啟
