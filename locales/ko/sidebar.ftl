# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = 사이드바 보기 또는 가리기
sidebar-back = 뒤로
sidebar-forward = 앞으로
sidebar-check-mail = 메일 확인

## Offline

sidebar-offline = 오프라인
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting = 오프라인 · 작업 { $n }개 대기 중
sidebar-offline-detail = 변경 사항은 보관되었다가 연결되면 전송됩니다
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } 응답이 느립니다
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting = 작업 { $n }개 대기 중
sidebar-waiting-detail = 변경 사항은 보관되었다가 서버가 응답하면 전송됩니다

## Search field

sidebar-search = 메일 검색
sidebar-clear-search = 검색 지우기
sidebar-tree-a11y = 편지함

## Section titles, drawn in capitals

sidebar-section-split = 받은 편지함 카테고리
sidebar-section-accounts = 계정
sidebar-section-mailbox = 편지함
sidebar-section-labels = 라벨
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = 폴더
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = 태그
sidebar-section-shared = 공유

## Rows

sidebar-all-inboxes = 모든 받은 편지함
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n }개 숨겨짐
sidebar-hide-again = 다시 숨기기
sidebar-new-label = 새로운 라벨
sidebar-new-folder = 새로운 폴더
sidebar-new-tag = 새로운 태그
sidebar-account-folders-a11y = { $account }, 폴더
sidebar-account-labels-a11y = { $account }, 라벨
sidebar-new-folder-in = { $account }에 새로운 폴더
sidebar-new-label-in = { $account }에 새로운 라벨
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = 하위 라벨 보기
sidebar-show-folders-inside = 하위 폴더 보기
sidebar-hide-labels-inside = 하위 라벨 가리기
sidebar-hide-folders-inside = 하위 폴더 가리기

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = 팀
sidebar-demo-calendar = 캘린더
sidebar-demo-newsletters = 뉴스레터
sidebar-demo-other = 기타
sidebar-demo-product = 제품
sidebar-demo-design = 디자인
sidebar-demo-finance = 재무
sidebar-demo-travel = 여행
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = 업무 · 계정 3개

## Updates, above Settings

# The update card's button.
sidebar-update-restart = 재시작
sidebar-update-install = 업데이트
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } 준비됨
sidebar-update-available = Nimbra { $version } 사용 가능
sidebar-update-restart-detail = 업데이트하려면 Nimbra 재시작
sidebar-update-install-detail = 업데이트 설치
# $version is the version just installed.
sidebar-just-updated = Nimbra { $version }(으)로 업데이트됨
sidebar-read-changelog = 변경 사항 읽기
sidebar-open-release-notes = 릴리스 노트 열기
sidebar-dismiss = 닫기

## The Settings row at the bottom

sidebar-settings = 설정
sidebar-add-account = 계정 추가
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
       *[other] 계정 { $n }개
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = 메일 다운로드 중
sidebar-counting = 메일 세는 중
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent }%
sidebar-downloading-tip = 서버 없이도 열고 검색할 수 있도록 메일을 이 컴퓨터에 저장하는 중
sidebar-downloaded = 메일 다운로드 완료
