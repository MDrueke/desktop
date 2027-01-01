# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = 스마트 메일함
smart-new = 새로운 스마트 메일함
smart-edit = 스마트 메일함 편집…
smart-delete = 스마트 메일함 삭제

smart-title-new = 새로운 스마트 메일함
smart-title-edit = 스마트 메일함 편집
smart-name = 이름
smart-name-hint = 스마트 메일함 이름
# Before and after the choice between any and all.
smart-match-before = 다음 조건에
smart-match-after = 일치하는 메시지 포함:
smart-match = 일치해야 하는 조건의 수
smart-any = 하나라도
smart-all = 모두
smart-field = 확인할 항목
smart-how = 일치 방식
smart-value = 값
smart-value-hint = 값
smart-choose = 선택…
# After a number of days.
smart-days = 일
smart-condition-a11y = 조건 { $n }
smart-remove = 조건 { $n } 제거
smart-add = 조건 추가
smart-include-trash = 휴지통의 메시지 포함
smart-include-sent = 보낸 편지함의 메시지 포함
smart-save = 저장
smart-too-long = 한 번에 검색하기에는 내용이 너무 많습니다. 조건을 삭제하거나 짧게 줄이세요.

## Settings › Smart mailboxes

settings-tab-smart = 스마트 메일함
settings-smart-what = 조건에 맞는 메시지를 어디에 있든 모아 보여줍니다. 아무것도 이동되지 않습니다.
settings-smart-none = 스마트 메일함 없음
settings-smart-how = 만들려면 새로운 스마트 메일함을 선택하거나 사이드바에서 +를 누르세요.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = 하나라도 일치: { $conditions }
settings-smart-all = 모두 일치: { $conditions }
settings-smart-delete-detail = 여기에 표시된 메시지는 원래 위치에 그대로 남습니다.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Apple Mail에서 가져오기
smart-import-what = 이 Mac의 Mail에 있는 스마트 메일함을 가져옵니다.
smart-import-choose = 가져오기…
# The button of the window a file is chosen in.
smart-import-prompt = 가져오기
smart-imported = { $n ->
   *[other] Apple Mail에서 스마트 메일함 { $n }개를 가져왔습니다.
}
smart-import-none = Apple Mail에 아직 여기에 없는 스마트 메일함이 없습니다.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Nimbra에 없는 조건 때문에 제외됨: { $names }.
smart-import-unreadable = 이 파일에는 Apple Mail의 스마트 메일함이 없습니다. SyncedSmartMailboxes.plist 파일을 선택하세요.
# While the window a file is chosen in is open.
smart-import-which = ~/Library/Mail/V10/MailData에 있는 SyncedSmartMailboxes.plist 파일을 선택하세요. Library 폴더는 숨겨져 있습니다. ⇧⌘G를 누르고 경로를 입력하세요.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = iCloud가 보관하는 사본이며 조금 뒤처져 있을 수 있습니다. 대신 Mail 자체의 파일을 사용하려면 해당 파일을 선택하세요.
smart-import-file = 파일 선택…

## What a condition looks at

smart-field-message = 전체 메시지
smart-field-from = 보낸 사람
smart-field-recipient = 받는 사람 중 한 명
smart-field-subject = 제목
smart-field-received = 받은 날짜
smart-field-account = 계정
smart-field-flagged = 별표 표시된 메시지
smart-field-unflagged = 별표 없는 메시지
smart-field-read = 읽은 메시지
smart-field-unread = 읽지 않은 메시지
smart-field-in-mailbox = 다음 메일함에 있음
smart-field-not-in-mailbox = 다음 메일함에 없음
smart-field-attachments = 첨부 파일 있음
smart-field-attachment-name = 첨부 파일 이름

## How it matches

smart-how-contains = 다음을 포함
smart-how-contains-not = 다음을 포함하지 않음
smart-how-begins = 다음으로 시작
smart-how-ends = 다음으로 끝남
smart-how-is = 다음과 같음
smart-how-is-not = 다음과 다름
smart-how-today = 오늘
smart-how-within = 다음 기간 이내
smart-how-not-within = 다음 기간 이내가 아님
