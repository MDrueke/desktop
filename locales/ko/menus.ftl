# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Nimbra에 관하여
menu-app-check-for-updates = 업데이트 확인…
menu-app-settings = 설정…
menu-app-hide-nimbra = Nimbra 가리기
menu-app-hide-others = 기타 가리기
menu-app-show-all = 모두 보기
menu-app-quit-nimbra = Nimbra 종료

menu-file = 파일
menu-file-new-message = 새로운 메시지
menu-file-check-for-mail = 새로운 메일 확인
menu-file-print-conversation = 대화 프린트…
menu-file-print-this-message = 이 메시지 프린트…
menu-file-close-window = 윈도우 닫기

menu-edit = 편집
menu-edit-cut = 오려두기
menu-edit-copy = 복사하기
menu-edit-paste = 붙여넣기
menu-edit-select-all = 전체 선택
menu-edit-find-mail = 메일 찾기
menu-edit-command-palette = 명령 팔레트…

menu-view = 보기
menu-view-show-or-hide-sidebar = 사이드바 보기/가리기
menu-view-show-or-hide-list = 목록 보기/가리기
menu-view-original-formatting-or-reader = 원본 서식 또는 읽기 도우미
menu-view-default-text-size = 기본 텍스트 크기
menu-view-bigger-text = 텍스트 크게
menu-view-smaller-text = 텍스트 작게
menu-view-actual-size = 실제 크기
menu-view-zoom-in = 확대
menu-view-zoom-out = 축소

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = 화면 모드
menu-appearance-system = 시스템
menu-appearance-light = 라이트
menu-appearance-dark = 다크
menu-appearance-switch-light-and-dark = 라이트/다크 전환

menu-message = 메시지
menu-message-reply = 답장
menu-message-reply-all = 전체 답장
menu-message-forward = 전달
menu-message-forward-as-attachment = 첨부 파일로 전달
menu-message-mark-done = 완료로 표시
menu-message-mark-read-or-unread = 읽음 또는 읽지 않음으로 표시
menu-message-star = 별표 표시
menu-message-snooze = 다시 알림…
menu-message-move-to = 이동…
menu-message-move-to-trash = 휴지통으로 이동
menu-message-report-spam = 스팸 신고
menu-message-undo = 실행 취소

# The system's Window menu: macOS adds its list of windows to it.
menu-window = 윈도우
menu-window-minimize = 최소화
menu-window-close-window = 윈도우 닫기

menu-window-button-minimize = 최소화
menu-window-button-maximize = 최대화
menu-window-button-restore = 복원

menu-help = 도움말
menu-help-report-a-problem = 문제 보고…
menu-help-keyboard-shortcuts = 키보드 단축키
menu-help-release-notes = 릴리스 노트
menu-help-diagnostics = 진단…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = 새로운 메시지
menu-dock-inbox = 받은 편지함
menu-dock-starred = 별표 표시됨
menu-dock-snoozed = 다시 알림 설정됨
menu-dock-drafts = 임시 보관함
menu-dock-sent = 보낸 편지함

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = 명령, 편지함 또는 검색어 입력
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] 폴더 또는 라벨
        [1] 폴더 또는 라벨
       *[other] 대화 { $n }개를 이동할 폴더 또는 라벨
    }
palette-move-to = 이동…
palette-hide-images = 읽기 도우미에서 이미지 숨기기
palette-show-images = 읽기 도우미에서 이미지 보기
palette-snooze = 다시 알림…
palette-all-inboxes = 모든 받은 편지함
# Beside an account's row, dimmed.
palette-account = 계정
# The last row while typing; $words is what was typed.
palette-search-mail = 메일에서 “{ $words }” 검색
palette-inbox = 받은 편지함
palette-spam = 스팸
palette-new-folder = 새로운 폴더…
palette-new-label = 새로운 라벨…
# Group headings, shown in capitals.
palette-head-conversation = 이 대화
palette-head-commands = 명령
palette-head-go-to = 이동
palette-head-mail = 메일
palette-head-recent = 최근 항목
palette-head-move-to = 이동할 위치
palette-head-everywhere = 모든 위치
# The badge before the field in Move to.
palette-move-to-badge = 이동
palette-nowhere = 아직 이동할 곳이 없습니다.
palette-no-matches = 일치 항목 없음
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = 이동
palette-enter-open = 열기
palette-enter-search = 검색
palette-enter-run = 실행
palette-hint-navigate = 탐색
palette-hint-commands = 명령
palette-hint-close = 닫기
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = 단축키 변경
palette-hint-remove = 단축키 제거

menu-message-view-source = 원본 보기
palette-view-source = 원본 보기
palette-copy-source = 원본 복사

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = 명령 팔레트
palette-results-a11y = 결과
palette-count-a11y =
    { $n ->
       *[other] 일치 항목 { $n }개
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = { $account }의 { $folder }(으)로 이동 중…
palette-across-moved = { $account }의 { $folder }(으)로 이동했습니다. 실행 취소하면 원본만 돌아옵니다.
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
       *[other] { $account }의 { $folder }(으)로 복사했습니다. 그사이 변경된 내용이 있어 대화 { $n }개의 원본은 이동하지 않았습니다.
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = { $account }의 { $folder }(으)로 이동했습니다. 원본은 휴지통에 있습니다.
palette-across-failed = { $account }(으)로 이동하지 못했습니다. 원본은 그대로입니다: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = 일부 메일은 이미 { $account }에 있습니다.
palette-across-not-connected = { $account }이(가) 연결되어 있지 않습니다.
palette-across-copy-badge = 복사
palette-across-copy-placeholder =
    { $n ->
        [0] 사본을 넣을 다른 계정의 폴더
        [1] 사본을 넣을 다른 계정의 폴더
       *[other] 대화 { $n }개의 사본을 넣을 다른 계정의 폴더
    }
palette-across-enter-copy = 복사
palette-across-copying = { $account }의 { $folder }(으)로 복사 중…
palette-across-copy-done = { $account }의 { $folder }(으)로 복사했습니다. 원본은 그대로 있습니다.
palette-across-copy-failed = { $account }(으)로 복사하지 못했습니다: { $why }
palette-across-into-placeholder = { $account }의 폴더
palette-across-menu-account = { $account }(으)로…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = 이 대화에는 보내지 않은 임시 저장 메일이 있습니다. 먼저 보내거나 삭제하거나, 대화를 복사하세요.
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = 이 대화에는 이동하거나 복사할 메일이 없습니다.
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
       *[other] { $n }개는 { $account }에 있고 나머지는 그대로입니다: { $why }
    }
