# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = 最近搜尋
search-tips = 搜尋技巧
search-people = 聯絡人
search-conversations = 對話
search-places = 資料夾和標籤

# Empties the list of recent searches.
search-clear-recent = 全部清除
search-forget-recent = 從最近搜尋中移除

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = 來自某人
search-tip-subject = 主旨中包含
search-tip-in = 在資料夾或標籤中
search-tip-attachment = 含有附件
search-tip-note = 有備註
search-tip-unread = 僅限未讀
search-tip-after = 某日期及之後：2026、2026-03-15、2026年3月
search-tip-combine = 排除某個字詞，或符合其中之一
search-tip-combine-words = -字詞  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = 「{ $query }」的所有結果
# Tooltip on a person found.
search-person-tip = 與此人往來的所有郵件

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = 「{ $query }」沒有結果

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = 查看「{ $query }」的 1 個結果
search-see-count =
    { $n ->
       *[other] 查看「{ $query }」的全部 { $count } 個結果
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
       *[other] 查看「{ $query }」的全部約 { $count } 個結果
    }
search-see-all = 查看「{ $query }」的所有結果

search-nothing-yet = 這裡還沒有任何內容。按下 Return 鍵即可查看所有結果。
# The accounts searched: all of them, or one (an address).
search-all-accounts = 所有帳號
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = 搜尋所有郵件
search-searching = 正在搜尋郵件
search-clear = 清除

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = 瀏覽
search-hint-open = 打開
search-hint-account = 帳號
search-hint-close = 關閉
search-trash-and-spam = 垃圾桶和垃圾郵件
search-trash-and-spam-tip = 也搜尋垃圾桶和垃圾郵件

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = 搜尋郵件
search-results-a11y = 結果
search-count-a11y =
    { $n ->
       *[other] 找到 { $n } 個對話
    }
