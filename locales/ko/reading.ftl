# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = 완료
reading-delete = 삭제
reading-mark-done = 완료로 표시
reading-snooze = 다시 알림
reading-star = 별표 표시
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = 읽음
reading-word-unread = 읽지 않음
reading-word-move = 이동
reading-remove-star = 별표 제거
reading-labels = 라벨
reading-tags = 태그
reading-move-to = 이동
reading-move-to-trash = 휴지통으로 이동
# In Drafts, the trash button deletes the draft.
reading-discard-draft = 임시 저장 메일 폐기
reading-more-actions = 기타 동작
reading-back-to-list = 목록으로 돌아가기
reading-toggle-list = 메시지 목록 보기 또는 가리기
reading-edit-draft = 임시 저장 메일 편집
reading-edit-draft-tip = 이 임시 저장 메일을 편집기에서 열기
reading-previous-thread = 이전 대화
reading-next-thread = 다음 대화

# The bar that finds words in the open conversation.
reading-find-placeholder = 이 대화에서 찾기
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } / { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } / { $total }+
reading-find-none = 일치 항목 없음
reading-find-previous = 이전 일치 항목
reading-find-next = 다음 일치 항목
reading-find-close = 닫기
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = 접힌 텍스트의 일치 항목 보기

## A message's header

reading-reply-to-message = 이 메시지에 답장
reading-reply-all-to-message = 이 메시지에 전체 답장
reading-forward-message = 이 메시지 전달
reading-text-size = 텍스트 크기
reading-message-actions = 이 메시지에 대한 기타 동작
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = { $when }까지
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = 받는 사람: { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = 받는 사람: { $first }, { $second } 외 { $n }명
reading-to-you = 받는 사람: 나
reading-to-undisclosed = 받는 사람: 숨은 수신자
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = 나
# The sender, when it is one of the user's own addresses without a name.
reading-me = 나

## The details card under a message's header

reading-field-from = 보낸 사람
reading-field-to = 받는 사람
reading-field-cc = 참조
reading-field-reply-to = 회신 주소
reading-field-date = 날짜
# The header as text, copied by "Copy all": one line each.
reading-copied-from = 보낸 사람: { $value }
reading-copied-to = 받는 사람: { $value }
reading-copied-cc = 참조: { $value }
reading-copied-reply-to = 회신 주소: { $value }
reading-copied-date = 날짜: { $value }
# A pill beside the user's own address.
reading-you = 나
reading-copied = 복사됨
reading-copy-all = 모두 복사
reading-copy-address = 주소 복사
reading-copy-date = 날짜 복사
reading-code = 인증 코드
reading-copy-code = 코드 복사

## Attachments

reading-quick-look = 훑어보기
reading-show-in-folder = 폴더에서 보기
reading-add-to-calendar = 캘린더에 추가
reading-event-all-day = 종일
reading-event-range = { $start } – { $end }
reading-event-cancelled = 취소됨
reading-event-join = 참여
reading-event-copy-phone = 번호 복사
reading-saved = 저장됨
reading-save-ask = 저장…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = { $folder }에 저장됨
reading-save-to = { $folder }에 저장
reading-save-all = 모두 저장
reading-save-picked = { $n }개 저장
reading-files-dragged = { $n ->
   *[other] 파일 { $n }개
}
reading-save-all-to = { $folder }에 모두 저장
reading-drag-not-ready = { $name }을(를) 아직 다운로드하는 중입니다. 잠시 후 다시 끌어 놓으세요.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = 파일
reading-attachments-need-account = 첨부 파일을 사용하려면 연결된 계정이 필요합니다.
reading-preview-failed = 파일을 미리 볼 수 없습니다: { $error }
reading-save-failed = 첨부 파일을 저장할 수 없습니다: { $error }
reading-ask-save-failed = 저장 위치를 물어볼 수 없습니다: { $error }
reading-download-failed = 첨부 파일을 가져올 수 없습니다: { $error }
reading-image-failed = 이미지를 가져올 수 없습니다: { $error }
reading-open-not-what-it-says = 이 첨부 파일은 이름과 실제 내용이 달라 열지 않았습니다.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } 폴더가 없어 다운로드 폴더에 저장했습니다.

## The thread

reading-remove-label = 라벨 제거
reading-remove-tag = 태그 제거
reading-in-trash-own-server = 휴지통에 있습니다. 메일 서버에서 일정 시간이 지나면 삭제할 수 있습니다.
reading-in-trash-gmail = 휴지통에 있습니다. Gmail은 30일이 지나면 영구적으로 삭제합니다.
reading-restore = 복원
reading-in-spam = 이 메시지는 스팸에 있습니다. 링크와 첨부 파일에 주의하십시오.
reading-not-spam = 스팸 아님
reading-unsubscribe = 구독 취소
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = 구독을 취소하려면 브라우저에서 { $host } 열기
reading-unsubscribe-opens-page = 구독을 취소하려면 브라우저에서 메일링 리스트 페이지 열기
reading-unsubscribe-prepares = 보낼 수 있도록 구독 취소 이메일을 준비합니다
reading-unsubscribe-invalid = 이 메일링 리스트의 구독 취소 주소가 유효하지 않습니다.
reading-unsubscribe-busy = 작성 중인 메시지를 완료하거나 닫은 다음 구독 취소를 다시 클릭하십시오.
reading-unsubscribe-asks = 페이지를 열지 않고 { $host }에 구독 취소 요청
reading-unsubscribed = 구독 취소됨
reading-unsubscribe-sent = { $host }에 구독 취소를 요청했습니다.
reading-unsubscribe-refused = { $host }에서 요청을 수락하지 않았습니다. 페이지를 열려면 구독 취소를 다시 클릭하십시오.
reading-expand-all = 모두 펼치기
reading-collapse-all = 모두 접기
# The button on a reply's quoted history.
reading-quoted-show = 생략된 내용 보기
reading-quoted-hide = 펼친 내용 가리기
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
       *[other] 휴지통에 없는 메시지 { $n }개
    }
reading-aside-not-in-spam =
    { $n ->
       *[other] 스팸에 없는 메시지 { $n }개
    }
reading-aside-deleted =
    { $n ->
       *[other] 삭제된 메시지 { $n }개
    }
reading-aside-in-spam =
    { $n ->
       *[other] 스팸에 있는 메시지 { $n }개
    }
reading-aside-in-trash-or-spam =
    { $n ->
       *[other] 휴지통 또는 스팸에 있는 메시지 { $n }개
    }
reading-aside-show = 보기
reading-message-deleted = 삭제됨
reading-message-in-spam = 스팸
reading-message-draft = 임시 저장
reading-aside-hide = 가리기
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
       *[other] 숨겨진 메시지 { $n }개
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = 보낸 사람: { $names }
reading-senders-two = { $a } 및 { $b }
reading-senders-three = { $a }, { $b } 및 { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
       *[other] { $a }, { $b } 외 { $n }명
    }

## A message's body

reading-long-message = 메시지가 길어서 나머지 부분은 표시되지 않습니다.
reading-show-whole-message = 전체 메시지 보기
reading-images-hidden = 개인 정보 보호를 위해 원격 이미지를 숨겼습니다.
reading-load-images = 이미지 불러오기
reading-images-off = 읽기 도우미에서 이미지를 숨겼습니다.
reading-show-images = 이미지 보기
reading-images-shown = 읽기 도우미에서 이미지를 표시합니다.
reading-hide-images = 이미지 숨기기
reading-images-always-from = { $sender } 항상 허용
reading-images-unverified = Nimbra가 이 보낸 사람을 확인하지 못했습니다.
reading-images-failed = 이 이메일은 보낸 사람 확인을 통과하지 못해 이미지가 자동으로 불러와지지 않습니다.
# An image that is not shown, with its description.
reading-image-alt = 이미지: { $alt }
reading-no-content = 내용 없음
reading-load-failed = 이 메시지를 불러올 수 없습니다.
reading-message-gone = 이 메시지는 더 이상 서버에 없습니다.
reading-show-failed = 이 메시지를 표시할 수 없습니다.
reading-try-again = 다시 시도
# The AI summary over a thread, and how many messages it sums up.
reading-brief = 요약
reading-brief-from =
    { $n ->
       *[other] 메시지 { $n }개 기준
    }

## Notices

reading-no-html = 이 메시지에는 표시할 HTML 버전이 없습니다.
reading-original-unavailable = 이 시스템에서는 원본 보기를 사용할 수 없습니다.
reading-still-loading = 메시지를 아직 불러오는 중입니다. 잠시 후 다시 시도하십시오.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = { $date }에 Nimbra에서 프린트함
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
       *[other] 대화 · 메시지 { $n }개
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = 메시지 { $place }/{ $n }
reading-print-message = 메시지
reading-print-no-subject = (제목 없음)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = 받는 사람: { $names }
reading-print-cc = 참조: { $names }
reading-print-opened-pdf = 이 데스크톱에는 인쇄 대화상자가 없어 PDF로 열었습니다. 거기에서 인쇄하십시오.
reading-print-failed = 인쇄할 페이지를 준비하지 못했습니다. 잠시 후 다시 시도하십시오.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = 이 메시지는 너무 커서 여기에 표시할 수 없습니다.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size }B
reading-size-kb = { $size }KB
reading-size-mb = { $size }MB
reading-size-gb = { $size }GB
reading-size-tb = { $size }TB
reading-smime-signed = 서명됨
reading-smime-signed-encrypted = 서명 및 암호화됨
reading-smime-unverified = 서명 확인 안 됨
reading-smime-mismatch = 서명자 불일치
reading-smime-invalid = 서명 유효하지 않음
reading-smime-encrypted = 암호화됨
reading-smime-locked = 복호화할 수 없음
reading-smime-trusted-detail = 서명이 유효하며 인증서를 신뢰할 수 있습니다. 서명된 이후 메시지가 변경되지 않았습니다.
reading-smime-unverified-detail = 서명은 유효하지만, 인증서가 이 { -device }에서 신뢰하지 않는 기관에서 발급되었습니다.
reading-smime-mismatch-detail = 서명은 유효하지만, 인증서가 보낸 사람과 다른 주소용입니다.
reading-smime-invalid-detail = 서명된 후 메시지가 변경되었거나 서명이 손상되었습니다.
reading-smime-encrypted-detail = 이 메시지는 사용자용으로 암호화되었으며 이 { -device }에서 복호화되었습니다.
reading-smime-locked-detail = 이 메시지는 이 { -device }에 없는 인증서용으로 암호화되어 있습니다. 읽으려면 설정에서 인증서를 가져오십시오.
reading-openpgp-unverified = 서명됨, 키 확인 안 됨
reading-openpgp-trusted-detail = 서명이 유효하며 이 OpenPGP 키를 직접 확인했습니다. 서명된 이후 메시지가 변경되지 않았습니다.
reading-openpgp-unverified-detail = 서명은 유효합니다. 키가 보낸 사람의 것인지 확인하려면 보낸 사람과 지문을 비교한 다음, 설정에서 확인됨으로 표시하십시오.
reading-openpgp-mismatch-detail = 서명은 유효하지만, OpenPGP 키가 보낸 사람과 다른 주소용입니다.
reading-openpgp-locked-detail = 이 메시지는 OpenPGP로 암호화되어 있습니다. 읽으려면 설정에서 OpenPGP 키를 추가하십시오.
reading-openpgp-changed = { $address }의 OpenPGP 키가 변경되었습니다. 신뢰하기 전에 새 지문이 그 사람의 것인지 직접 확인하십시오.
reading-openpgp-changed-before = 이전: { $fingerprint }
reading-openpgp-changed-now = 현재: { $fingerprint }
reading-openpgp-attached-key = 이 메시지에 OpenPGP 키가 첨부되어 있습니다. 키를 추가하면 그 소유자에게 암호화된 메일을 보낼 수 있습니다.
reading-openpgp-add-key = 키 추가
reading-openpgp-key-added = { $address }의 OpenPGP 키를 추가했습니다.
reading-openpgp-key-not-added = 그 키를 추가할 수 없습니다.

reading-view-eml = 원본 보기
reading-source-title = 메시지 원본
reading-source-tab-full = 전체 메시지
reading-source-tab-headers = 헤더
reading-source-copy-eml = 원본 복사
reading-source-copy-headers = 헤더 복사
reading-source-save-eml = 원본 저장
reading-source-loading = 원본 불러오는 중…
reading-source-unavailable = 이 메시지의 원본을 사용할 수 없습니다.
reading-source-failed = 원본을 불러오지 못했습니다: { $error }
reading-source-truncated = 뷰어 속도를 유지하기 위해 처음 256 KB만 표시합니다. 전체 메시지는 원본 복사 또는 원본 저장을 사용하세요.
reading-source-too-large = 이 메시지는 10 MB를 초과하여 클립보드에 복사하지 않았습니다. 대신 원본 저장을 사용하세요.
reading-source-copied = 원본을 복사했습니다
reading-source-saved = { $name } 저장됨
notes-add = 메모 추가
notes-edit = 메모 편집
notes-placeholder = 나에게 메모 쓰기…
notes-save = 메모 저장
notes-delete = 메모 삭제
notes-deleted = 메모를 삭제했습니다


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = 나중에 답장
reply-later-remove = 나중에 답장에서 제거
reply-later-added = { $n ->
    [1] 나중에 답장에 추가했습니다
   *[other] { $n }개를 나중에 답장에 추가했습니다
}
reply-later-removed = { $n ->
    [1] 나중에 답장에서 제거했습니다
   *[other] { $n }개를 나중에 답장에서 제거했습니다
}
# Over the pile's list.
reply-later-count = { $n ->
   *[other] 답장할 대화 { $n }개
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = 차례로 답장
reply-later-skip = 건너뛰기
reply-later-stop = 중지
reply-later-all-answered = 모두 답장했습니다
reply-later-empty-title = 답장할 대화가 없습니다
reply-later-empty-line = 나중에 답장에 넣어 둔 대화가 여기에서 기다립니다.

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = { $sender }님의 메시지, { $when }
reading-message-draft-a11y = { $sender }님의 임시 저장 메시지, { $when }
reading-attachments-a11y = 첨부 파일
reading-more-files = +{ $n }개 더
reading-more-files-a11y =
    { $n ->
       *[other] 첨부 파일 { $n }개 더 보기
    }
reading-labels-a11y = 라벨

reading-also-in = { $accounts }에도 있음

screener-ask = { $name } 님이 처음으로 메일을 보냈습니다. 메일을 수락할까요?
screener-yes = 수락
screener-no = 차단
screener-yes-tip = 수락: 앞으로 이 발신자의 메일이 받은 편지함으로 들어옵니다
screener-no-tip = 차단: 앞으로 이 발신자의 메일이 차단됨으로 이동합니다
screener-let-in = 이제 { $name } 님의 메일이 받은 편지함으로 들어옵니다
screener-offline = 오프라인입니다. 발신자를 차단하려면 연결이 필요합니다.
screener-not-saved = 이 설정을 변경할 수 없습니다.
scam-careful = 이 이메일에 주의하십시오.
scam-title = 이 메시지는 사기일 수 있습니다
scam-title-company = { $company }에서 보낸 메일이 아닐 수 있습니다
scam-look-alike = 메시지가 { $domain }에서 왔습니다. { $like }와(과) 비슷해 보이지만 다른 사이트입니다.
scam-name-in-domain = 메시지가 { $domain }에서 왔습니다. { $like }의 이름을 쓰지만 다른 사이트입니다.
scam-other-ending = 메시지가 { $like }이(가) 아니라 { $domain }에서 왔습니다.
scam-claims-company = 발신자 이름은 “{ $name }”이지만 메시지는 { $domain }에서 왔습니다.
scam-personal-mailbox = 발신자 이름은 “{ $name }”이지만 메시지는 개인 메일 주소 { $address }에서 왔습니다.
scam-unreadable-sender = 발신자 이름은 “{ $name }”이지만 주소를 읽을 수 없습니다.
scam-hosted-page = 링크가 누구나 페이지를 만들 수 있는 서비스인 { $opens }(으)로 연결됩니다.
scam-link-mismatch = 링크에는 { $shown }(이)라고 표시되지만 { $opens }을(를) 엽니다.
scam-link-look-alike = 링크에는 { $shown }(이)라고 표시되지만 같은 사이트처럼 보이기만 하는 { $opens }을(를) 엽니다.
scam-opens-look-alike = 링크가 { $like }처럼 보이도록 만든 { $opens }을(를) 엽니다.
scam-number-link = 링크가 숫자로만 된 주소 { $opens }을(를) 엽니다.
scam-known-name = { $name }은(는) 보통 { $address }이(가) 아니라 { $usual }에서 메일을 보냅니다.
scam-failed-checks = 메시지는 { $domain }에서 왔다고 하지만 이를 증명하는 검사를 통과하지 못했습니다.
scam-address-in-name = 발신자 이름에 본인의 것이 아닌 이메일 주소가 표시됩니다: { $name }
scam-risky-file = { $name } 파일이 컴퓨터에 해를 끼칠 수 있습니다.
scam-replies-elsewhere = 답장이 다른 주소인 { $address }(으)로 갑니다.
scam-first-from-domain = { $domain }에서는 보통 메일이 오지 않습니다.
scam-nameless = 메시지는 { $domain }에서 왔지만 링크는 { $opens }(으)로 연결되며, 본문에는 둘 다 언급되지 않습니다.
scam-hidden-text = 메시지에 많은 텍스트가 숨겨져 있습니다. 스팸 필터를 피하려는 수법입니다.
scam-impossible-address = 발신자 주소 { $address }은(는) 실제 주소일 수 없습니다.
scam-odd-letters = “{ $text }”에 보이지 않거나 비슷하게 생긴 글자가 숨겨져 있습니다.
scam-your-name = 발신자 이름은 사용자의 이름인 { $name }이지만 메시지는 다른 곳에서 왔습니다.
scam-mailbox-notice = 메시지는 사용자의 메일함에 관한 것이지만 이메일 제공업체가 보냈다는 근거가 없습니다.
scam-greets-by-address = 이름이 아니라 이메일 주소로 인사합니다.
scam-only-picture = 메시지가 이미지뿐이며 누가 보냈는지 증명할 근거가 없습니다.
scam-to-spam = 스팸으로 이동
scam-trust = 이 발신자 신뢰
scam-link-title = 이 링크는 다른 곳으로 연결됩니다
scam-link-detail = 텍스트에는 { $shown }(이)라고 되어 있지만 링크는 { $opens }을(를) 엽니다.
scam-link-stay = 열지 않기
scam-link-open = 그래도 열기

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = { $name }와(과) 주고받은 기록
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = 모두 표시
reading-person-none = 다른 대화 없음
reading-person-about = 보낸 사람 정보
reading-person-count =
    { $n ->
       *[other] 다른 대화 { $n }개
    }
reading-person-count-over = 다른 대화 { $n }개 이상
reading-person-show-in = 항상 표시할 위치
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }: { $text }
