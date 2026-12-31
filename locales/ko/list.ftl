# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = { $n }개 모두 선택됨
# Some threads are picked; { $n } is how many.
list-selected = { $n }개 선택됨
list-select-all = 모두 선택
list-clear-selection = 선택 해제
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
       *[other] 처음 대화 { $count }개를 선택했습니다.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
       *[other] 대화 { $n }개 선택됨
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = 완료로 표시
list-move-to-inbox = 받은 편지함으로 이동
list-read-or-unread = 읽음 또는 읽지 않음
list-star = 별표
list-label = 라벨
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = 받은 날짜
list-move-to = 이동
list-snooze = 다시 알림
list-spam = 스팸
list-trash = 휴지통
list-select = 선택
list-deselect = 선택 해제
list-saving-to-drafts = 임시 보관함에 저장하는 중
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = 로컬에 저장됨, 동기화 대기 중
list-scheduled-to-send = 발송 예약됨
list-remind-if-no-reply = 3일 안에 답장이 없으면 알림

## Pull to refresh

list-pull-to-refresh = 당겨서 새로 고침
list-release-to-refresh = 놓아서 새로 고침
list-checking-for-mail = 메일 확인 중…
# Shown when a refresh has finished.
list-pull-done = 완료

## The list's header

# Filter: every thread.
list-filter-all = 전체
# Filter: unread threads only.
list-filter-unread = 읽지 않음
list-filter-needs-reply = 답장 필요
list-compose = 작성
list-new-message = 새로운 메시지

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = { $mailbox }에 읽지 않은 메일 없음
list-empty-unread-line = 읽은 메일은 그대로 여기에 있습니다.
list-empty-search-title = 결과 없음
# { $query } is what was searched for.
list-empty-search-line = “{ $query }”와(과) 일치하는 항목이 없습니다.
list-search-for = “{ $query }” 검색 결과
list-create-filter = 필터 만들기
list-search-count =
    { $n ->
       *[other] 결과 { $count }개
    }
list-search-about =
    { $n ->
       *[other] 결과 약 { $count }개
    }
list-empty-unlisted-title = 아직 모두 표시되지 않음
list-empty-unlisted-line = 나머지를 확인할 수 없었습니다. 다시 시도하려면 새로 고치십시오.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = { $mailbox }에 항목 없음
list-empty-snoozed-line = 대화에서 H를 누르면 나중까지 치워 둘 수 있습니다.
new-senders-show-all = 모두 보기 ({ $n })
list-empty-screener-title = 기다리는 사람 없음
list-empty-screener-line = 모르는 사람이 보낸 메일은 여기에서 답을 기다립니다.
list-empty-scheduled-line = 나중에 보내기로 한 메시지는 발송될 때까지 여기에서 대기합니다.
list-empty-reminders-line = 아무도 답장하지 않을 때 알림을 받으려면 H를 누르고 ‘답장이 없으면 알림’을 선택하십시오.
list-empty-line = 대화가 여기에 표시됩니다.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] 읽지 않은 대화가 없습니다.
       *[other] 읽지 않은 대화 { $count }개
    }
list-idle-drafts-line = 작성 중인 메시지는 보낼 때까지 여기에서 대기합니다.
# Beside the J and K keys: they move through the list.
list-idle-move = 이동
# Beside the Return key: it opens the conversation.
list-idle-open = 열기

## Inbox Zero

list-inbox-zero = 받은 편지함을 모두 비웠습니다.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = 실행 취소하려면
list-undo-after = 키를 누르십시오
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = 예약됨
list-mailbox-trash = 휴지통
list-mailbox-spam = 스팸
list-mailbox-inbox = 받은 편지함
list-mailbox-drafts = 임시 보관함
list-mailbox-sent = 보낸 편지함
list-mailbox-done = 완료

## The list's sections

list-section-senders = 새 발신자
list-section-starred = 별표 표시됨
list-section-rest = 그 외 모두

## Dragging threads

list-drag-other-account = 해당 대화는 다른 계정에 속하며, 이 계정은 받을 수 없습니다.
list-drag-already-in-inbox = 이미 받은 편지함에 있습니다.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = 나

## Screen readers

list-filters-a11y = 필터
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = 읽지 않음
list-row-starred-a11y = 별표 표시됨
list-row-draft = 임시 저장
list-row-more-people-a11y =
    { $n ->
       *[other] { $sender } 외 { $n }명
    }
list-row-snoozed-a11y = { $when }까지 다시 알림
list-row-reminder-a11y = 아무도 답장하지 않으면 { $when }에 돌아옴
list-row-messages-a11y =
    { $n ->
       *[other] 메시지 { $n }개
    }
list-row-group-a11y = 그룹
list-group-count-more-a11y = { $n }개 이상
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = 받은 편지함으로 돌아가기
list-group-done-title = 대화 { $n }개를 완료로 표시하겠습니까?
list-group-trash-title = 대화 { $n }개를 휴지통으로 이동하겠습니까?
list-group-ask-starred = 그중 { $n }개에 별표가 있습니다.
list-group-ask-older = 이 보낸 사람과의 더 오래된 대화는 그대로 남습니다.
list-row-invite-a11y = 초대
list-row-attachments-a11y = 첨부 파일
list-row-note-a11y = 메모: { $note }
list-loading-a11y = 메일 불러오는 중
list-loading-more-a11y = 대화 더 불러오는 중

list-duplicate-also-in = { $accounts }에도 있음

## Files: every file attached to the mail kept on this device.

files-all = 모든 파일
files-kind-image = 이미지
files-kind-pdf = PDF
files-kind-document = 문서
files-kind-sheet = 스프레드시트
files-kind-slides = 프레젠테이션
files-kind-video = 비디오
files-kind-audio = 오디오
files-kind-archive = ZIP 파일
files-kind-invite = 캘린더 초대
files-kind-code = 코드
files-kind-other = 기타 파일
files-anyone = 모든 사람
files-you = 나
files-find = 파일 찾기
files-kinds-a11y = 파일 유형
files-senders-a11y = 보낸 사람
files-since = { $date } 이후 파일
files-everything = 모든 파일
files-kept = 각 계정에 보관된 메일의 파일
files-keep-more = 이전 메일도 보관
files-downloading = 이전 메일을 아직 다운로드하는 중입니다.
files-empty = 아직 파일이 없습니다
files-empty-line = 주고받은 파일입니다.
files-empty-match = 일치하는 파일이 없습니다
files-show-all = 모든 파일 보기
files-save-all = 모두 저장
files-clear = 선택 해제
files-picked = { $n ->
   *[other] 파일 { $n }개 선택됨
}
files-saved = { $n ->
   *[other] 파일 { $n }개를 { $folder }에 저장했습니다.
}
