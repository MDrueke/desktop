# A row's right-click menu in the message list.

actions-menu-mark-read = 읽음으로 표시
actions-menu-mark-unread = 읽지 않음으로 표시
actions-menu-star = 별표 표시
actions-menu-unstar = 별표 제거
actions-menu-mark-done = 완료로 표시
actions-menu-move-to-inbox = 받은 편지함으로 이동
actions-menu-move-to-trash = 휴지통으로 이동
actions-menu-delete-forever = 영구적으로 삭제
actions-menu-report-spam = 스팸 신고
actions-menu-open-in-gmail = Gmail에서 열기
actions-menu-find-from = { $address }에게서 받은 메일
actions-menu-find-with = { $address }와(과) 주고받은 모든 메일
actions-menu-find-subject = 이 제목의 메일

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = { $service } 처음 불러오는 중…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = 메일 처음 불러오는 중…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
       *[other] 대화 { $n }개
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = 재시작
actions-menu-update = 업데이트
actions-menu-updating = Nimbra { $version }(으)로 업데이트하는 중…
actions-menu-checking = Nimbra { $version } 확인 중…

# Notices and the Undo pill.
actions-menu-dismiss = 닫기
actions-notice-in-palette-a11y = { $action }은(는) 명령 팔레트({ $key })에도 있습니다.
actions-menu-undo = 실행 취소
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = 보냄

# The composer's From menu.
actions-menu-edit-addresses = 주소 편집…

# The label picker.
actions-menu-search = 검색
actions-menu-no-matches = 일치 항목 없음
actions-menu-labels-need-account = 라벨을 사용하려면 연결된 계정이 필요합니다.
actions-menu-one-account = 한 계정의 대화만 선택하십시오.
actions-menu-no-labels = 아직 라벨이 없습니다.
actions-menu-no-tags = 아직 태그가 없습니다.
actions-menu-create-new = 새로 만들기…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = 받은 편지함
actions-menu-spam = 스팸
actions-menu-nowhere = 아직 이동할 곳이 없습니다.

actions-menu-copy = 복사
actions-menu-open-link = 링크 열기
actions-menu-copy-link = 링크 복사
actions-menu-save-image = 이미지를 다른 이름으로 저장…
actions-menu-copy-image = 이미지 복사
actions-menu-open-image = 이미지 열기
actions-menu-copy-nimbra-link = Nimbra 링크 복사
actions-link-copied = 링크를 복사했습니다
actions-address-copied = 주소를 복사했습니다

# The composer's signature menu.
actions-menu-no-signature = 서명 없음
actions-menu-edit-signatures = 서명 편집…
actions-menu-reset-signature = 저장된 서명으로 되돌리기
# A signature saved without a name.
actions-menu-untitled-signature = 제목 없음

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = 편집…
actions-menu-new-folder-inside = 하위 폴더 만들기…
actions-menu-delete-folder = 폴더 삭제…
actions-menu-new-label-inside = 하위 라벨 만들기…
actions-menu-delete-label = 라벨 삭제…
actions-menu-delete-tag = 태그 삭제…
actions-menu-move-up = 위로 이동
actions-menu-move-down = 아래로 이동
actions-menu-mute-notifications = 알림 끄기
actions-menu-unmute-notifications = 알림 켜기

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = 사이드바에 표시
actions-menu-show-mailbox = { $name } 표시
actions-menu-show-all-hidden = 모두 표시
actions-menu-sidebar-settings = 사이드바 설정…
actions-menu-hide-from-sidebar = 사이드바에서 가리기
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] 받은 편지함 카테고리 순서 재설정
        [labels] 라벨 순서 재설정
        [folders] 폴더 순서 재설정
       *[other] 편지함 순서 재설정
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] 스팸 비우기…
       *[trash] 휴지통 비우기…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = 읽기 도우미
actions-menu-original = 원본 보기
actions-menu-forward-attachment = 첨부 파일로 전달
actions-menu-print-conversation = 대화 프린트
actions-menu-print = 프린트
actions-menu-save-all-attachments = 첨부 파일 모두 저장
actions-menu-avatar-color = 아바타 색상
actions-menu-always-show-in = 항상 표시할 위치…
actions-menu-category-automatic = 자동
actions-menu-category-put = { $name }: 항상 { $category }에 표시됩니다
actions-menu-category-put-automatic = { $name }: 다시 자동으로 분류됩니다
actions-menu-filter-like-this = 이와 같은 메시지 필터링
actions-menu-block-name = { $name } 차단
actions-menu-unblock-name = { $name } 차단 해제
actions-menu-delete-message = 이 메시지 삭제
actions-menu-restore-message = 이 메시지 복원
actions-menu-mark-unread-from-here = 여기부터 읽지 않음으로 표시
actions-menu-translate = 번역
actions-menu-remind-if-no-reply = 답장이 없으면 알림

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = { $name } 비우는 중…
actions-empty-already = { $name }은(는) 이미 비어 있습니다.
actions-emptied =
    { $n ->
       *[other] { $name }에서 메시지 { $n }개를 영구적으로 삭제했습니다.
    }
# Shown with the error that stopped it.
actions-empty-failed = { $name }을(를) 비우지 못했습니다
# { $email } is another account's address.
actions-empty-other-account = { $email }의 { $name }을(를) 비우려면 해당 계정을 열고 그곳에서 한 번 비우십시오.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = 스팸
actions-bin-trash = 휴지통

# Deleting permanently.
actions-deleted-forever =
    { $n ->
       *[other] 대화 { $n }개를 영구적으로 삭제했습니다.
    }
# { $email } is another account's address.
actions-delete-other-account = { $email }에서 영구적으로 삭제하려면 해당 계정을 열고 그곳에서 한 번 삭제하십시오.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = { $n }개 폐기됨
actions-removed-many-trash = { $n }개 휴지통으로 이동됨
actions-removed-many-inbox = { $n }개 받은 편지함으로 이동됨
actions-removed-many-spam = { $n }개 스팸으로 신고됨
actions-removed-many-restored = { $n }개 복원됨
actions-removed-many-done = { $n }개 완료로 표시됨

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = 임시 저장 메일 폐기됨
actions-removed-trash = 휴지통으로 이동됨
actions-removed-inbox = 받은 편지함으로 이동됨
actions-removed-spam = 스팸으로 신고됨
actions-removed-restored = 복원됨
actions-removed-done = 완료로 표시됨

# The times offered when snoozing.
actions-snooze-later-today = 오늘 나중에
actions-snooze-in-three-hours = 3시간 후
actions-snooze-tomorrow-morning = 내일 아침
actions-snooze-this-weekend = 이번 주말
actions-snooze-next-week = 다음 주
actions-snooze-no-reply-three-days = 3일 안에 답장이 없으면 알림
actions-snooze-no-reply-week = 일주일 안에 답장이 없으면 알림

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = 아무도 답장하지 않으면 { $when }에 다시 알려 드립니다
actions-snoozed-until = { $when }까지 다시 알림 설정됨
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] “{ $subject }” 메시지를 변경하지 못해 목록으로 되돌렸습니다: { $error }
       *[no] “{ $subject }” 메시지를 변경하지 못했습니다: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = 아직 답장 없음
actions-woke-back = 다시 돌아온 대화
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = 이 계정은 현재 연결되어 있지 않습니다.
actions-not-in-mailbox = 이 대화는 더 이상 열려 있는 편지함에 없습니다.

# Marking done what may be done already.
actions-marked-done = 완료로 표시했습니다.
actions-done-already =
    { $n ->
       *[other] 이미 완료된 대화입니다.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = 없음
actions-swipe-done = 완료
actions-swipe-snooze = 다시 알림
actions-swipe-trash = 휴지통
actions-swipe-read = 읽음
actions-swipe-star = 별표

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = 받은 편지함
actions-swipe-button-inbox-tip = 받은 편지함으로 이동
actions-swipe-button-done = 완료
actions-swipe-button-done-tip = 완료로 표시
actions-swipe-button-snooze = 다시 알림
actions-swipe-button-snooze-tip = 다시 알림
actions-swipe-button-delete = 삭제
actions-swipe-button-delete-tip = 영구적으로 삭제
actions-swipe-button-trash = 휴지통
actions-swipe-button-trash-tip = 휴지통으로 이동
actions-swipe-button-read = 읽음
actions-swipe-button-read-tip = 읽음으로 표시
actions-swipe-button-unread = 읽지 않음
actions-swipe-button-unread-tip = 읽지 않음으로 표시
actions-swipe-button-star = 별표
actions-swipe-button-star-tip = 별표 표시
actions-swipe-button-unstar = 별표 해제
actions-swipe-button-unstar-tip = 별표 제거
actions-message-deleted = 메시지를 휴지통으로 이동함
actions-menu-send-now = 지금 보내기

actions-menu-view-source = 원본 보기
actions-menu-appearance = 화면 모드

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = 대화 동작
actions-menu-mailbox-a11y = 메일함 동작
actions-menu-account-a11y = 계정 동작
actions-menu-label-a11y = 라벨 동작
actions-menu-image-a11y = 이미지 동작
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = 이전 달
actions-snooze-next-month-a11y = 다음 달
