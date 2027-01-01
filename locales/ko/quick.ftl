## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
       *[other] 대화 { $n }개
    }
# Everything was as the action would set it.
quick-nothing = { $name }: 변경할 내용이 없습니다.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
       *[other] { $n }개는 그대로 두었습니다: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
       *[other] { $accounts }에 “{ $folder }” 폴더가 없음
    }
quick-no-tag =
    { $count ->
       *[other] { $accounts }에 “{ $tag }” 라벨이 없음
    }
quick-not-connected =
    { $count ->
       *[other] { $accounts } 계정이 연결되어 있지 않음
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
       *[other] { $accounts } 계정의 폴더를 아직 알 수 없음, 계정을 한 번 열어 주세요
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = 임시 보관함, 스팸 또는 휴지통에 있음
# Reminders are kept with the mail on this computer.
quick-no-reminders = 이 { -device }에 보관된 메일을 열 수 없어 다시 가져올 수 없음
# Several account names.
quick-two = { $one } 및 { $two }
quick-more = { $one }, { $two } 외 { $n }개

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = 새로 만들기
quick-edit = 편집
quick-delete = 삭제
quick-delete-question = “{ $name }”을(를) 삭제할까요?
# The page's title.
quick-title-new = 새로운 빠른 동작
quick-title-edit = 빠른 동작 편집
quick-name = 이름
# An example of a name.
quick-name-placeholder = 뉴스레터
quick-key = 키
quick-key-detail = 열려 있거나 선택한 대화에 적용됩니다.
quick-key-clear = 키 제거
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } 키는 현재 { $names }에서 사용 중입니다. 저장하면 이 동작에 지정됩니다.
# The heading over the steps below.
quick-steps = 단계
quick-step-read = 읽음 또는 읽지 않음
quick-step-star = 별표
quick-step-add-tags = 라벨 추가
quick-step-remove-tags = 라벨 제거
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = 알림
quick-no-reminder = 알림 없음
quick-remind-detail = 받은 편지함에서 나갔다가 그때 다시 돌아옵니다.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = 다시 알림: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = 그런 다음
# A step's options; the first leaves the conversation as it is.
quick-as-is = 그대로 두기
quick-mark-read = 읽음으로 표시
quick-mark-unread = 읽지 않음으로 표시
quick-star-on = 별표 표시
quick-star-off = 별표 제거
quick-choose-tag = 라벨 선택…
quick-no-tags = 아직 라벨이 없음
quick-all-tags = 다른 라벨이 없음
# The ✕ on a tag in the list.
quick-tag-off = 목록에서 “{ $tag }” 빼기
quick-then-stay = 그 자리에 두기
quick-then-archive = 보관
quick-then-move = 이동
quick-folder = 폴더
quick-folder-detail = 각 대화의 계정에서 이름으로 찾습니다.
quick-choose-folder = 폴더 선택…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = 현재 어느 계정에도 없음: { $names }
quick-save = 저장
quick-needs = 이름과 하나 이상의 단계가 필요합니다.
# Its steps in a line, under its name.
quick-sum-add = { $tags } 추가
quick-sum-remove = { $tags } 제거
quick-sum-move = { $folder }(으)로 이동
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = 설정 › 단축키에서 더 보기
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = 빠른 동작 편집…

quick-step-copy = 다음에도 복사
quick-copy-detail = 대화 자체가 어디로 가든 사본을 하나 더 둡니다.
quick-no-copy = 복사 안 함
quick-sum-copy = { $folder }에 복사
quick-one-folder = { $accounts }에서는 이메일이 한 폴더에만 있을 수 있어 복사하면 이동됨
quick-step-save = 첨부 파일 저장 위치
quick-save-detail = 가장 먼저 저장하며, 실행 취소해도 파일은 남습니다.
quick-save-off = 저장 안 함
quick-save-gone = 지금 이 컴퓨터에 없음: { $folder }
quick-sum-save = 첨부 파일을 { $folder }에 저장
quick-saving = { $name }: 첨부 파일 저장 중…
quick-saved = { $folder }에 저장한 파일: { $n }. 실행 취소해도 남습니다.
quick-saved-before = 첨부 파일이 이미 { $folder }에 있습니다.
quick-no-files = 저장할 첨부 파일이 없습니다.
quick-saved-only = 그사이 목록이 바뀌어 다른 단계는 실행하지 않았습니다.
quick-no-save-folder = “{ $folder }” 폴더에 접근할 수 없음
quick-not-saved = “{ $file }”을(를) 저장하지 못함({ $error })
quick-not-read = 첨부 파일을 읽지 못함({ $error })
quick-locked = 암호화되어 여기서 열 수 없음
