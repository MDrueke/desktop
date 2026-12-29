# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = 最近
search-tips = 搜索技巧
search-people = 联系人
search-conversations = 对话
search-places = 文件夹和标签

# Empties the list of recent searches.
search-clear-recent = 全部清除
search-forget-recent = 从最近中移除

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = 来自某人
search-tip-subject = 主题中包含
search-tip-in = 在文件夹或标签中
search-tip-attachment = 带有附件
search-tip-note = 有备注
search-tip-unread = 仅限未读
search-tip-after = 某日期及之后：2026、2026-03-15、2026年3月
search-tip-combine = 排除某个词，或匹配其中之一
search-tip-combine-words = -字词  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = “{ $query }”的所有结果
# Tooltip on a person found.
search-person-tip = 与其往来的所有邮件

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = “{ $query }”没有结果

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = 查看“{ $query }”的 1 个结果
search-see-count =
    { $n ->
       *[other] 查看“{ $query }”的全部 { $count } 个结果
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
       *[other] 查看“{ $query }”的全部约 { $count } 个结果
    }
search-see-all = 查看“{ $query }”的所有结果

search-nothing-yet = 这里还没有内容。按回车键查看所有结果。
# The accounts searched: all of them, or one (an address).
search-all-accounts = 所有账户
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = 搜索所有邮件
search-searching = 正在搜索邮件
search-clear = 清除

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = 导航
search-hint-open = 打开
search-hint-account = 账户
search-hint-close = 关闭
search-trash-and-spam = 废纸篓和垃圾邮件
search-trash-and-spam-tip = 也搜索废纸篓和垃圾邮件

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = 搜索邮件
search-results-a11y = 结果
search-count-a11y =
    { $n ->
       *[other] 找到 { $n } 个对话
    }
