# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = 最近の検索
search-tips = 検索のヒント
search-people = 人
search-conversations = 会話
search-places = フォルダとラベル

# Empties the list of recent searches.
search-clear-recent = すべて消去
search-forget-recent = 最近の検索から削除

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = 特定の人から
search-tip-subject = 件名に含む
search-tip-in = フォルダまたはラベル内
search-tip-attachment = 添付ファイルあり
search-tip-note = メモあり
search-tip-unread = 未読のみ
search-tip-after = 指定日以降: 2026、2026-03-15、2026年3月
search-tip-combine = 単語を除外、またはいずれかを検索
search-tip-combine-words = -単語  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = 「{ $query }」のすべての結果
# Tooltip on a person found.
search-person-tip = この人とやり取りしたすべてのメール

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = 「{ $query }」の結果なし

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = 「{ $query }」の結果1件を表示
search-see-count =
    { $n ->
       *[other] 「{ $query }」の結果{ $count }件をすべて表示
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
       *[other] 「{ $query }」の結果約{ $count }件をすべて表示
    }
search-see-all = 「{ $query }」のすべての結果を表示

search-nothing-yet = まだ何もありません。{ $os ->
        [macos] return
       *[other] Enter
    }キーを押すと、すべての結果を表示します。
# The accounts searched: all of them, or one (an address).
search-all-accounts = すべてのアカウント
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = すべてのメールを検索
search-searching = メールを検索中
search-clear = 消去

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = 選択
search-hint-open = 開く
search-hint-account = アカウント
search-hint-close = 閉じる
search-trash-and-spam = ゴミ箱と迷惑メール
search-trash-and-spam-tip = ゴミ箱と迷惑メールも検索

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = メールを検索
search-results-a11y = 結果
search-count-a11y =
    { $n ->
       *[other] { $n }件の会話が見つかりました
    }
