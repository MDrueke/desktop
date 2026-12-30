# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = 오프라인 상태입니다. 연결되면 Nimbra가 이어서 동기화합니다.
errors-no-answer = { $host }의 응답이 너무 늦습니다. 잠시 후 다시 시도하십시오.
errors-signed-out = 로그인이 만료되었습니다
errors-rate-limited = 지금은 Gmail이 혼잡합니다(요청이 너무 많음). 잠시 후 다시 시도하십시오.
errors-busy = 메일 서버가 혼잡합니다. 잠시 후 다시 시도하십시오.
errors-other-mailbox = 아직 공유 메일함과 다른 메일함 사이에서는 메일을 옮길 수 없습니다.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = 이 메일에는 Message-ID가 없어 다른 계정에 넣을 수 없습니다.
errors-not-kept = 서버가 이 메일을 받았지만 해당 폴더에 없습니다.
errors-all-mail-hidden = 전체보관함이 IMAP에서 숨겨져 있는 동안에는 Gmail이 메일함에서 메일을 뺄 수 없습니다. Gmail 설정의 라벨에서 전체보관함의 IMAP에 표시를 켜세요.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft에서 { $address }을(를) 열도록 허용하지 않았습니다. 이 메일함에 대한 모든 권한이 있는지, IMAP이 켜져 있는지 확인하십시오(관리자가 둘 다 확인할 수 있습니다). 새 권한이 적용되기까지 최대 1시간이 걸릴 수 있습니다.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = 이메일 주소가 아닙니다.
errors-shared-mailbox-own-address = 이 계정의 주소입니다. 이 계정과 공유된 메일함을 추가하십시오.
errors-shared-mailbox-already-there = 이미 추가된 공유 메일함입니다.
errors-shared-mailbox-not-microsoft = 이 방법으로는 Microsoft 계정만 공유 메일함을 열 수 있습니다.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = 계정 하나로 공유 메일함을 최대 { $most }개까지 열 수 있습니다.
errors-shared-mailbox-no-id = Nimbra에서 추가하지 못했습니다. 다시 시도하십시오.
errors-may-have-arrived = Gmail의 응답이 도착하지 않았습니다. 연결 상태를 확인하십시오.
errors-too-large = 이 대화는 너무 커서 Nimbra에서 열 수 없습니다.
errors-draft-gone = 해당 임시 저장 메일이 더 이상 Gmail에 없습니다.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] 여기에는 Apple 계정 암호가 아니라 앱 전용 암호가 필요합니다.
       *[other] { $name }에서는 여기에 계정 암호가 아니라 앱 암호가 필요합니다.
    }
errors-auth-failed = 서버가 사용자 이름 또는 암호를 받아들이지 않았습니다.
errors-smtp-turned-off = 이 계정의 메일을 보내려면 Microsoft에 다시 로그인하십시오. 조직에서 SMTP를 통한 보내기를 껐습니다.
errors-needs-full-access = 영구적으로 삭제하려면 Google의 권한이 하나 더 필요합니다.
errors-needs-consent = 계정 사진을 표시하려면 Microsoft에 다시 로그인하십시오.
errors-alias-not-an-address = 이메일 주소가 아닙니다.
errors-alias-own-address = 이 계정의 주소입니다.
errors-alias-already-there = 이미 추가된 주소입니다.
# A background request stopped because what started it was paused.
errors-held = 백그라운드 요청이 중단됨
