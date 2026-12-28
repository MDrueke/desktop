# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = 이 빌드는 자동으로 업데이트되지 않습니다.
system-update-not-here-notice = 이 빌드는 자동으로 업데이트되지 않습니다. 업데이트를 받으려면 nimbra.me에서 Nimbra를 다운로드하십시오.
system-update-checking = 업데이트 확인 중…
# Linux: while the system installs the newer version.
system-update-installing = 업데이트 중…
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version } 준비가 완료되었습니다.
system-update-available = Nimbra { $version }을(를) 사용할 수 있습니다.
system-update-current = Nimbra가 최신 버전입니다.
system-update-check-failed = 업데이트를 확인할 수 없습니다.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = 업데이트를 확인할 수 없습니다: { $error }.
system-update-install-failed = 업데이트할 수 없습니다.
system-update-install-failed-notice = Nimbra를 업데이트할 수 없습니다: { $error }.
# The update's card.
system-update-card-checking = 업데이트 확인 중…
system-update-card-current = 이미 최신 버전임
system-update-card-ready = Nimbra { $version } 준비가 완료되었습니다. 업데이트하려면 재시작하십시오.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = 업데이트의 버전이 올바른 버전 형식이 아님
system-update-error-not-ours = 업데이트가 Nimbra 릴리스에서 온 것이 아님
system-update-error-no-checksum = 업데이트에 유효한 체크섬이 없음
system-update-error-not-here = 이 빌드는 자동으로 업데이트되지 않음
system-update-error-not-bundle = Nimbra.app에서 실행되고 있지 않음
system-update-error-asking = 최신 버전을 요청하는 중 오류 발생
system-update-error-reading = 최신 버전을 읽는 중 오류 발생
system-update-error-no-folder = 폴더 없음
system-update-error-folder = Nimbra는 { $folder }에서 자동으로 업데이트할 수 없음
system-update-error-no-home = 홈 폴더 없음
system-update-error-making-folder = 업데이트 폴더를 만드는 중 오류 발생
system-update-error-too-large = 업데이트가 너무 큼
system-update-error-damaged = 업데이트가 손상됨(체크섬 불일치)
system-update-error-not-signed = 업데이트가 Nimbra의 서명을 받지 않음
system-update-error-not-notarized = 업데이트가 공증되지 않음
system-update-error-wrong-version = 업데이트가 { $version } 버전이 아님
system-update-error-quarantine = 업데이트의 격리 속성을 해제하는 중 오류 발생
system-update-error-system-installs = 이 시스템은 업데이트를 직접 설치함
system-update-error-downloading = 업데이트를 다운로드하는 중 오류 발생
system-update-error-saving = 업데이트를 저장하는 중 오류 발생
system-update-error-not-deb = .deb로 설치한 Nimbra만 업데이트를 설치할 수 있음
system-update-error-reaching-system = 시스템에 연결하는 중 오류 발생
system-update-error-not-in-source = Nimbra { $version }이(가) 아직 패키지 소스에 없음. 몇 분 후 다시 시도하십시오
system-update-error-not-installed = 시스템이 Nimbra { $version }을(를) 설치하지 않음
system-update-error-no-packagekit = PackageKit을 사용할 수 없음({ $error }). 소프트웨어 업데이터에서 Nimbra를 업데이트하십시오
system-update-error-asking-packagekit = PackageKit에 요청하는 중 오류 발생
system-update-error-listening-packagekit = PackageKit 응답을 기다리는 중 오류 발생
system-update-error-asking-packagekit-to = PackageKit에 { $method } 요청 중 오류 발생
system-update-error-reading-packagekit = PackageKit 응답을 읽는 중 오류 발생
system-update-error-unfinished = 시스템이 업데이트를 완료하지 않음
system-update-error-packagekit-stopped = 업데이트가 끝나기 전에 PackageKit이 중지됨
system-update-error-reaching-packagekit = PackageKit에 연결하는 중 오류 발생

# A mailto: link opened from another app.
system-mailto-invalid = 이 이메일 링크는 유효하지 않습니다.
system-mailto-busy = 작성 중인 메시지를 완료하거나 닫은 다음 링크를 다시 여십시오.
system-link-not-found = 계정에서 해당 이메일을 찾지 못했습니다.
system-link-not-understood = Nimbra에서 이 링크를 열 수 없습니다.
system-eml-unreadable = Nimbra에서 { $name } 파일을 열 수 없습니다. Nimbra가 읽을 수 있는 이메일이 아닙니다.
system-eml-too-big = { $name } 파일이 너무 커서 이메일로 열 수 없습니다.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = 열기
system-notification-archive = 보관
system-notification-mark-read = 읽음으로 표시
system-notification-trash = 삭제
system-notification-mark-read-failed = 메시지를 읽음으로 표시할 수 없습니다.
system-notification-archive-failed = 메시지를 보관할 수 없습니다.
system-notification-trash-failed = 메시지를 삭제할 수 없습니다.
system-notification-code-copied = 인증 코드 복사됨
system-notification-code-failed = 코드를 복사할 수 없습니다.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] 키체인의 키를 읽을 수 없어 보내지 않은 메일을 보관할 수 없습니다. 메일을 잃더라도 종료하려면 다시 종료하십시오.
        [windows] 자격 증명 관리자의 키를 읽을 수 없어 보내지 않은 메일을 보관할 수 없습니다. 메일을 잃더라도 종료하려면 다시 종료하십시오.
       *[linux] 키링의 키를 읽을 수 없어 보내지 않은 메일을 보관할 수 없습니다. 메일을 잃더라도 종료하려면 다시 종료하십시오.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = 로그인 시 열기는 Nimbra.app에서만 작동합니다.
system-login-item-needs-macos-13 = 로그인 시 열기를 사용하려면 macOS 13 이상이 필요합니다.
system-login-item-unavailable = 로그인 시 열기를 사용할 수 없습니다.
system-login-item-refused-macos = macOS에서 로그인 시 Nimbra를 열도록 허용하지 않았습니다. 시스템 설정 › 일반 › 로그인 항목을 확인하십시오.
system-login-item-off-failed = 로그인 시 열기를 끌 수 없습니다.
system-login-item-macos-only = 로그인 시 열기는 현재 macOS에서만 사용할 수 있습니다.
# Linux.
system-login-item-no-settings-folder = 설정 폴더를 찾을 수 없습니다.
system-login-item-no-program = Nimbra 프로그램 파일을 찾을 수 없습니다.
system-login-item-save-failed = 로그인 항목을 저장할 수 없습니다.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = 이 데스크톱에 Nimbra가 설치되어 있지 않습니다.
system-mail-app-failed = Nimbra를 기본 메일 앱으로 설정할 수 없습니다.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = 읽지 않음 { $n }개

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Nimbra는 GNU General Public License v3.0 이상에 따른 자유 소프트웨어이며, 어떠한 보증도 제공하지 않습니다. 소스는 아래 링크에서 볼 수 있습니다. GPUI 및 기타 오픈 소스 라이브러리를 기반으로 하며, 각 라이브러리에는 고유한 라이선스가 적용됩니다.
system-about-source-code = 소스 코드
system-about-license = 라이선스
system-about-changelog = 변경 사항

# A mailbox that took more than a minute to load.
system-checking-too-slow = 메일 서버의 응답이 너무 오래 걸렸습니다. 다시 시도하려면 새로 고치십시오.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Nimbra 열기
tray-check = 새로운 메일 확인
tray-quit = Nimbra 종료
tray-still-running = Nimbra가 계속 실행 중입니다
tray-still-running-detail = 새로운 메일을 확인하고 알려 줍니다. 윈도우를 다시 표시하려면 Nimbra를 다시 여십시오. 종료하려면 윈도우에서 { -mod }Q를 누르십시오.
