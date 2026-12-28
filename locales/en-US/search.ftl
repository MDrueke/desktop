# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = RECENT
search-tips = SEARCH TIPS
search-people = PEOPLE
search-conversations = CONVERSATIONS
search-places = FOLDERS AND LABELS

# Empties the list of recent searches.
search-clear-recent = Clear all
search-forget-recent = Remove from recent

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = From someone
search-tip-subject = In the subject
search-tip-in = In a folder or label
search-tip-attachment = With attachments
search-tip-note = With a note
search-tip-unread = Unread only
search-tip-after = On or after a date: 2026, 2026-03-15, March 2026
search-tip-combine = Leave a word out, or find either
# What to type for the tip above: any word after the "-". OR stays as it is.
search-tip-combine-words = -word  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = All results for “{ $query }”
# Tooltip on a person found.
search-person-tip = All mail exchanged with them

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = No results for “{ $query }”

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = See the 1 result for “{ $query }”
search-see-count =
    { $n ->
        [one] See all { $count } result for “{ $query }”
       *[other] See all { $count } results for “{ $query }”
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] See all about { $count } result for “{ $query }”
       *[other] See all about { $count } results for “{ $query }”
    }
search-see-all = See all results for “{ $query }”

search-nothing-yet = Nothing here yet. Press Return to see all results.
# The accounts searched: all of them, or one (an address).
search-all-accounts = All accounts
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Search all mail
search-searching = Searching mail
search-clear = Clear

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Navigate
search-hint-open = Open
search-hint-account = Account
search-hint-close = Close
search-trash-and-spam = Trash and Spam
search-trash-and-spam-tip = Search Trash and Spam too

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Search mail
search-results-a11y = Results
search-count-a11y =
    { $n ->
        [one] { $n } conversation found
       *[other] { $n } conversations found
    }
