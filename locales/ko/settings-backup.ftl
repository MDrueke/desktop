# Settings › General › Backup

settings-backup = 백업
settings-backup-title = 설정 백업
# Shown under the buttons until one is used.
settings-backup-detail = 환경설정, 계정, 서명, 템플릿, 필터, 주소, 메모, 라벨 색상, 색상 규칙, 스마트 메일함, 단축키, 빠른 동작 및 쓸어넘기기 동작을 하나의 파일에 담습니다. 색상 규칙과 스마트 메일함에는 지정한 주소와 단어가 들어 있습니다. 암호, 로그인 정보와 메일은 포함되지 않습니다. 파일은 암호화되지 않습니다.
settings-backup-export = 내보내기…

# The settings as a file someone edits by hand.
settings-file-title = 설정 파일
settings-file-detail = 환경설정과 단축키를 JSON 형식으로 담은 파일입니다. 직접 편집하거나 다른 구성 파일과 함께 보관할 수 있습니다. 파일에서 변경한 내용은 Nimbra로 돌아오면 적용됩니다. 계정은 포함되지 않습니다.
settings-file-open = 파일 열기
settings-file-not-an-object = 설정이 들어 있지 않습니다
settings-file-not-read = 설정 파일을 읽을 수 없어 아무것도 변경하지 않았습니다: { $error }
settings-file-not-made = 설정 파일을 만들 수 없습니다: { $error }
settings-file-not-saved = 설정 파일을 저장할 수 없어 설정에서 변경한 내용이 파일에 들어 있지 않습니다: { $error }
settings-backup-import = 가져오기…
# The button of the system's Open dialog.
settings-backup-import-prompt = 가져오기
# { $error } is the system's reason, in English.
settings-backup-not-made = 백업을 만들 수 없습니다: { $error }
# { $name } is the file's name.
settings-backup-saved = “{ $name }”(으)로 저장했습니다. 안전한 곳에 보관하십시오.
settings-backup-saved-without-filters = { $accounts } 계정의 필터를 읽을 수 없어 파일에 포함되지 않았습니다.
settings-backup-not-saved = “{ $name }”을(를) 저장할 수 없습니다: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = 파일을 열 수 없습니다: { $error }
settings-backup-not-read = 파일을 읽을 수 없습니다: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = “{ $name }”에서 가져왔습니다.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = 사이드바에서 { $accounts } 계정에 로그인하십시오.
settings-backup-imported-templates-skipped = 템플릿 { $n }개를 추가할 수 없습니다.
settings-backup-imported-filters-skipped = 필터 { $n }개를 추가할 수 없습니다.
settings-backup-imported-filters-failed = { $accounts } 계정의 필터를 추가할 수 없습니다.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
       *[other] “{ $name }”에서 가져왔습니다. 서명을 복원하려면 { $accounts } 계정을 추가한 다음 다시 가져오십시오.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by ", ".
settings-backup-list = { $rest } 및 { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = 설정을 대치하겠습니까?
settings-backup-replace = 대치
# { $name } is the file's name.
settings-backup-replace-detail = 환경설정, 색상 규칙, 스마트 메일함, 단축키, 빠른 동작 및 쓸어넘기기 동작이 “{ $name }”의 내용으로 바뀝니다.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = 환경설정, 색상 규칙, 스마트 메일함, 단축키, 빠른 동작 및 쓸어넘기기 동작이 “{ $name }”의 내용으로 바뀌며, { $accounts }의 서명, 주소 및 라벨 색상도 바뀝니다.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
       *[other] { $accounts } 계정이 이 { -device }에 없습니다. 서명을 복원하려면 계정을 추가한 다음 다시 가져오십시오.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = { $accounts } 계정도 로그아웃된 상태로 추가됩니다. 완료되면 로그인하십시오.
settings-backup-replace-spaces = 파일의 스페이스 { $n }개가 지금의 스페이스를 대체합니다.
settings-backup-replace-templates = 지금의 템플릿에 템플릿 { $n }개를 추가합니다.
settings-backup-replace-filters = 지금의 필터에 필터 { $n }개를 추가합니다.
settings-backup-replace-filters-trash = 그중 { $n }개는 메일을 휴지통으로 이동합니다.
