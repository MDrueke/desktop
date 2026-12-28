# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = 최근 검색
search-tips = 검색 팁
search-people = 사람
search-conversations = 대화
search-places = 폴더 및 라벨

# Empties the list of recent searches.
search-clear-recent = 모두 지우기
search-forget-recent = 최근 검색에서 제거

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = 특정인이 보낸 메일
search-tip-subject = 제목에 포함
search-tip-in = 폴더 또는 라벨 안
search-tip-attachment = 첨부 파일 있음
search-tip-note = 메모 있음
search-tip-unread = 읽지 않은 메일만
search-tip-after = 특정 날짜 이후: 2026, 2026-03-15, 2026년 3월
search-tip-combine = 단어 제외 또는 둘 중 하나 찾기
search-tip-combine-words = -단어  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = “{ $query }”에 대한 모든 결과
# Tooltip on a person found.
search-person-tip = 이 사람과 주고받은 모든 메일

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = “{ $query }”에 대한 결과 없음

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = “{ $query }”에 대한 결과 1개 보기
search-see-count =
    { $n ->
       *[other] “{ $query }”에 대한 결과 { $count }개 모두 보기
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
       *[other] “{ $query }”에 대한 결과 약 { $count }개 모두 보기
    }
search-see-all = “{ $query }”에 대한 모든 결과 보기

search-nothing-yet = 아직 아무것도 없습니다. 모든 결과를 보려면 Return 키를 누르십시오.
# The accounts searched: all of them, or one (an address).
search-all-accounts = 모든 계정
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = 모든 메일 검색
search-searching = 메일 검색 중
search-clear = 지우기

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = 탐색
search-hint-open = 열기
search-hint-account = 계정
search-hint-close = 닫기
search-trash-and-spam = 휴지통 및 스팸
search-trash-and-spam-tip = 휴지통과 스팸도 검색

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = 메일 검색
search-results-a11y = 결과
search-count-a11y =
    { $n ->
       *[other] 대화 { $n }개를 찾음
    }
