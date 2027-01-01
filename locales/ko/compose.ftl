# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = 새로운 메시지
compose-reply = 답장
compose-pill-draft = 임시 저장

# Fields
compose-from = 보낸 사람
compose-from-tip = 다른 주소에서 보내기
compose-add-account = 계정 추가
compose-to = 받는 사람
compose-cc = 참조
compose-bcc = 숨은 참조
compose-subject = 제목
compose-body-placeholder = 메시지 작성…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = 참조 숨은 참조
compose-add-cc-bcc = 참조 및 숨은 참조 추가
compose-hide-cc-bcc = 참조 및 숨은 참조 가리기
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = 주소 입력란 보기
compose-hide-addresses = 주소 입력란 가리기
compose-moving-attachments = 첨부 파일을 옮기는 중…

# The formatting toolbar (tooltips).
compose-format-bold = 굵게
compose-format-italic = 기울임꼴
compose-format-underline = 밑줄
compose-format-link = 링크
compose-format-bullets = 글머리 기호 목록
compose-format-numbers = 번호 매기기 목록
compose-format-quote = 인용
compose-format-clear = 서식 지우기

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = 분리하기
compose-dock = 대화 아래로
compose-open-window = 별도 윈도우에서 열기
compose-close = 닫기
compose-back-into-window = 윈도우로 되돌리기

# Attachments
compose-attach = 첨부
compose-attach-files = 파일 첨부
compose-preview-file = 미리보기
compose-remove-file = 제거
compose-files-fold = 한 줄로 보기
compose-files-unfold = 모든 첨부 파일 보기
compose-no-folders = 폴더는 첨부할 수 없습니다. 먼저 압축하십시오.
compose-too-large = 첨부 파일은 총 25MB까지 가능합니다.
compose-paste-picture-failed = 이미지를 붙여넣을 수 없습니다.
compose-paste-file-failed = 복사한 파일을 읽을 수 없습니다.

# The bottom row: what is happening, and its buttons.
compose-status-sending = 보내는 중…
compose-status-saving = 저장하는 중…
compose-status-saved = 임시 보관함에 저장됨
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = 로컬에 저장됨
compose-status-sample = 샘플 모드: 아무것도 보내지 않습니다.
# The account it would be sent from is signed out.
compose-status-signed-out = 보내려면 다시 로그인하십시오.
compose-status-drop = 첨부하려면 여기에 파일을 놓으십시오.
compose-discard-draft = 임시 저장 메일 폐기
compose-send-later = 나중에 보내기
compose-send-later-tip = Nimbra가 실행 중일 때 이 { -device }에서 보냅니다
compose-send = 보내기

# Asked when a composer with something written is closed.
compose-save-title = 이 임시 저장 메일을 저장하겠습니까?
compose-save-detail = 나중에 마저 작성하도록 임시 보관함에 보관하거나, 작성한 내용을 폐기하십시오.
compose-discard = 폐기
compose-cancel = 취소
compose-save-draft = 임시 저장

# Notices and errors
compose-draft-discarded = 임시 저장 메일 폐기됨
compose-draft-saved = 임시 저장 메일 저장됨
compose-desk-busy = 먼저 해당 윈도우에서 메시지를 완료한 다음 이 메시지를 되돌리십시오.
compose-not-connected = 해당 계정이 아직 연결되지 않았습니다. 잠시 후 다시 시도하십시오.
compose-sample-mode-drafts = 샘플 모드: 임시 저장 메일이 저장되지 않습니다.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = 임시 저장 메일을 저장하지 못했습니다: { $error }
compose-not-deleted = 임시 저장 메일을 삭제하지 못했습니다: { $error }
compose-from-not-changed = 보낸 사람을 변경하지 못했습니다. 첨부 파일을 읽을 수 없습니다({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = “{ $subject }” 메시지를 확인해야 합니다: { $error }
compose-still-saving = 해당 임시 저장 메일을 아직 저장하는 중입니다. 잠시 후 다시 시도하십시오.
compose-draft-deleted-elsewhere = 이 임시 저장 메일은 다른 기기에서 삭제되었습니다. 계속 작성하면 새 임시 저장 메일로 저장됩니다.
compose-draft-gone-on-send = 보내지 못함: 이 임시 저장 메일은 다른 기기에서 전송되었거나 삭제되었습니다. 새 메시지로 보내려면 다시 보내십시오.
compose-sent-elsewhere = 이 메시지는 이미 다른 기기에서 전송되었습니다. 계속 작성하면 변경 사항이 새 임시 저장 메일로 저장됩니다.
compose-forwarded-gone = 전달하려는 메시지가 더 이상 서버에 없어 해당 첨부 파일이 제거되었습니다. 첨부 파일 없이 보내거나, 메시지가 지금 있는 곳에서 다시 전달하십시오.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = 서명의 HTML을 붙여넣거나 작성하십시오
compose-editor-signature-tip = 서명 선택
compose-editor-quote-remove = 인용 제거
compose-editor-signature-add = 서명 추가
compose-editor-signature-edited = 편집됨
compose-editor-quote-tip = 인용된 메시지 보기
compose-editor-label = 메시지
compose-editor-link-placeholder = 링크를 붙여넣거나 입력한 다음 Return 키를 누르십시오
compose-smime-sign = 인증서로 서명
compose-smime-signed = 인증서로 서명됨
compose-smime-encrypt = 암호화
compose-smime-encrypted = 수신자용으로 암호화됨
compose-smime-no-certificate = 이 메시지는 서명하거나 암호화해야 하지만, 이 { -device }에 이 계정의 인증서가 없습니다. 둘 다 끄거나 설정에서 인증서를 가져오십시오.
compose-smime-missing =
    { $count ->
       *[other] { $addresses }에 대해 암호화할 수 없습니다. 아직 인증서가 없습니다. 각 주소에서 서명된 메시지를 받으면 인증서가 생깁니다.
    }
compose-openpgp-sign = OpenPGP 키로 서명
compose-openpgp-signed = OpenPGP 키로 서명됨
compose-openpgp-attach-key = 내 공개 키 첨부
compose-openpgp-key-attached = 공개 키가 첨부됨
compose-openpgp-key-not-attached = 공개 키를 첨부할 수 없습니다.
compose-openpgp-no-key = 이 메시지는 서명하거나 암호화해야 하지만, 이 { -device }에 이 계정의 OpenPGP 키가 없습니다. 둘 다 끄거나 설정에서 키를 추가하십시오.
compose-openpgp-missing =
    { $count ->
       *[other] { $addresses }에 대해 암호화할 수 없습니다. 아직 OpenPGP 키가 없습니다.
    }
compose-openpgp-find =
    { $count ->
       *[other] 키 찾기
    }
compose-openpgp-finding =
    { $count ->
       *[other] 키를 찾는 중…
    }
compose-openpgp-none-on-domain =
    { $count ->
       *[other] 상대방의 도메인에서 키를 게시하지 않습니다. keys.openpgp.org에서 검색할 수 있지만, 그러면 keys.openpgp.org가 누구의 키를 찾았는지 알게 됩니다.
    }
compose-openpgp-none-on-server =
    { $count ->
       *[other] keys.openpgp.org에도 키가 없습니다. 상대방에게 키를 보내 달라고 하거나 암호화를 끄십시오.
    }
compose-openpgp-search-server = keys.openpgp.org 검색
compose-openpgp-search-failed = 검색하지 못했습니다: { $error }
compose-openpgp-found = 키를 찾았습니다. 이제 암호화해서 보낼 수 있습니다.
compose-format-undo = 실행 취소
compose-format-redo = 다시 실행
compose-format-font = 글꼴
compose-format-size = 크기
compose-format-strikethrough = 취소선
compose-format-color = 글자 색
compose-format-align = 정렬
compose-format-outdent = 내어쓰기
compose-format-indent = 들여쓰기
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = 고정 폭
compose-font-wide = 넓게
compose-font-narrow = 좁게
compose-size-small = 작게
compose-size-normal = 보통
compose-size-large = 크게
compose-size-huge = 아주 크게
compose-color-background = 배경색
compose-color-text = 글자 색
compose-color-default = 기본 색
compose-align-left = 왼쪽 정렬
compose-align-center = 가운데 정렬
compose-align-right = 오른쪽 정렬
compose-editor-link-go = 링크로 이동:
compose-editor-link-change = 변경
compose-editor-link-remove = 삭제
compose-image-small = 작게
compose-image-fit = 최적 크기
compose-image-original = 원본 크기
compose-image-full = 전체 너비
compose-image-beside = 텍스트 옆
compose-image-inline = 텍스트 안
compose-image-alt = 대체 텍스트
compose-image-alt-edit = 대체 텍스트 편집
compose-image-alt-placeholder = 이미지를 볼 수 없는 사람을 위해 설명을 입력하세요
compose-image-remove = 삭제
compose-forgot-attachment = “{ $word }”라고 썼지만 첨부된 파일이 없습니다. 파일을 첨부하시겠어요?
compose-forgot-subject = 이 메시지에는 제목이 없습니다.
compose-add-subject = 제목 추가
compose-send-anyway = 그래도 보내기
compose-attachment-words = 첨부, 첨부파일, 첨부 파일, 첨부합니다, 첨부했습니다
compose-answer-reply = 답장
compose-answer-reply-all = 전체 답장
compose-answer-forward = 전달
compose-answer-tip = 답장, 전체 답장 또는 전달

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = 메시지
compose-toolbar-a11y = 서식
compose-remove-recipient-a11y = { $address } 제거
compose-attachments-a11y = 첨부 파일
compose-suggestions-a11y = 추천
compose-signature-a11y = 서명
compose-quoted-a11y = 인용된 메시지
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position } / { $count }
compose-suggestion-address-a11y = { $address }, { $position } / { $count }

compose-editor-quote-failed = 미리보기를 사용할 수 없습니다. 인용은 전송됩니다.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = 템플릿
compose-templates-search = 템플릿 검색
compose-templates-none = 저장된 템플릿이 없습니다
compose-templates-none-yet = 아직 템플릿이 없습니다. 설정 › 작성의 “새 템플릿”이나 메시지를 쓰는 중에 “템플릿으로 저장”으로 만드세요.
compose-templates-save = 템플릿으로 저장…
compose-templates-manage = 템플릿 관리…
compose-templates-save-title = 템플릿으로 저장
compose-templates-save-detail = 제목과 본문을 저장합니다. 받는 사람, 첨부 파일, 서명, 인용문은 포함되지 않습니다.
compose-templates-name = 템플릿 이름
# The name a template gets when none is typed.
compose-templates-untitled = 제목 없음
compose-templates-replace = 바꾸기
compose-templates-do-save = 저장
compose-templates-replaces = 이 이름의 템플릿이 이미 있습니다. 바꾸겠습니까?
# Under the name field until a name already used is typed.
compose-templates-replace-how = 기존 템플릿을 바꾸려면 그 이름을 입력하세요.
compose-templates-saved = “{ $name }” 템플릿으로 저장했습니다
compose-templates-empty = 템플릿으로 저장하려면 본문에 내용을 작성하세요.
compose-templates-too-large = 템플릿으로 저장하기에 너무 큽니다. 이미지를 빼고 다시 시도하세요.
compose-templates-full = 템플릿은 최대 { $n }개까지 만들 수 있습니다. 설정 › 작성에서 하나를 삭제하세요.
compose-templates-no-room = 템플릿을 저장할 공간이 없습니다. 설정 › 작성에서 하나를 삭제하십시오.
compose-templates-taken = 같은 이름의 템플릿이 이미 있습니다.
scam-reply-note = 이 메시지는 { $name } <{ $address }>이(가) 보냈지만 답장은 한 번도 메일을 보낸 적 없는 주소인 { $reply }(으)로 갑니다.
scam-reply-warned = 답장하려는 이메일은 사기일 수 있습니다. 답장은 { $address }이(가) 아니라 한 번도 메일을 보낸 적 없는 주소인 { $reply }(으)로 갑니다.
scam-reply-instead = 대신 { $address }(으)로 답장
