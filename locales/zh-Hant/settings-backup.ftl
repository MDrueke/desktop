# Settings › General › Backup

settings-backup = 備份
settings-backup-title = 備份設定
# Shown under the buttons until one is used.
settings-backup-detail = 偏好設定、帳號、簽名、範本、篩選器、地址、備註、標籤顏色、顏色規則、智慧型信箱、快速鍵、快速動作和滑動動作，全部存成一個檔案。顏色規則和智慧型信箱包含你填寫的地址和字詞。不包含密碼、登入資訊和郵件。檔案未加密。
settings-backup-export = 輸出…

# The settings as a file someone edits by hand.
settings-file-title = 設定檔案
settings-file-detail = JSON 格式的偏好設定和快速鍵，可供編輯，或與你的其他設定檔放在一起。在檔案中所做的更改會在你返回 Nimbra 時生效。不包含帳號。
settings-file-open = 打開檔案
settings-file-not-an-object = 其中沒有設定
settings-file-not-read = 無法讀取設定檔案，未做任何更改：{ $error }
settings-file-not-made = 無法建立設定檔案：{ $error }
settings-file-not-saved = 無法儲存設定檔案，因此其中沒有你在設定中所做的更改：{ $error }
settings-backup-import = 輸入…
# The button of the system's Open dialog.
settings-backup-import-prompt = 輸入
# { $error } is the system's reason, in English.
settings-backup-not-made = 無法建立備份：{ $error }
# { $name } is the file's name.
settings-backup-saved = 已儲存為「{ $name }」。請將它存放在安全的地方。
settings-backup-saved-without-filters = 無法讀取 { $accounts } 的篩選器，因此檔案中不包含它們。
settings-backup-not-saved = 無法儲存「{ $name }」：{ $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = 無法打開：{ $error }
settings-backup-not-read = 無法讀取：{ $error }
# After importing. { $name } is the file's name.
settings-backup-imported = 已從「{ $name }」輸入。
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = 請在側邊欄中登入 { $accounts }。
settings-backup-imported-templates-skipped = 有 { $n } 個範本無法加入。
settings-backup-imported-filters-skipped = 有 { $n } 個篩選器無法加入。
settings-backup-imported-filters-failed = 無法加入 { $accounts } 的篩選器。
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
       *[other] 已從「{ $name }」輸入。請加入 { $accounts }，然後再次輸入以取回其簽名。
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by ", ".
settings-backup-list = { $rest } 和 { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = 、

## The dialog before importing

settings-backup-replace-title = 要取代你的設定嗎？
settings-backup-replace = 取代
# { $name } is the file's name.
settings-backup-replace-detail = 你的偏好設定、顏色規則、智慧型信箱、快速鍵、快速動作和滑動動作會變成「{ $name }」中的設定。
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = 你的偏好設定、顏色規則、智慧型信箱、快速鍵、快速動作和滑動動作會變成「{ $name }」中的設定，{ $accounts } 的簽名、地址和標籤顏色也一樣。
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
       *[other] { $accounts } 不在這部{ -device }上：請加入，然後再次輸入以取回其簽名。
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = 也會加入 { $accounts }（未登入）：輸入完成後請登入。
settings-backup-replace-spaces = 其中的 { $n } 個空間將取代你現有的空間。
settings-backup-replace-templates = 它會在你現有的範本之外再加入 { $n } 個。
settings-backup-replace-filters = 它會在你現有的篩選器之外再加入 { $n } 個。
settings-backup-replace-filters-trash = 其中 { $n } 個會將郵件移至垃圾桶。
