# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = 보내는 중…
sending-recovery-incomplete = Nimbra가 대기 중인 메시지를 모두 확인하지 못했습니다. 다시 보내기 전에 보낸 편지함과 임시 보관함을 확인하세요.
sending-sent = 메시지를 보냈습니다.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = 대기 중이던 “{ $subject }” 메시지를 보냈습니다.
sending-copy-later = 사본을 보관해 두었다가 서버가 허용하면 보낸 편지함에 넣습니다.
sending-copy-unconfirmed = 보낸 편지함에 사본이 있는지 확인할 수 없었습니다.
sending-copy-no-sent = 이 계정에는 보낸 편지함 폴더가 없어 사본을 보관해 둡니다. 설정 › 계정에서 폴더를 선택하면 그곳에 넣습니다.
sending-choose-sent = 보낸 편지함 폴더 선택

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = 첨부 파일을 아직 선택한 계정으로 옮기는 중입니다. 잠시 후 다시 시도하십시오.
sending-empty = 먼저 제목이나 메시지를 작성하십시오.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = “{ $address }”은(는) 올바른 이메일 주소가 아닙니다.
sending-no-recipient = 받는 사람을 한 명 이상 추가하십시오.
sending-too-large = 첨부 파일은 총 25MB까지 가능합니다.
sending-sample-mode = 샘플 모드: 메시지를 아무 곳에도 보내지 않았습니다.
sending-not-connected = 해당 계정이 연결되어 있지 않습니다. 잠시 후 다시 시도하십시오.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = 보내지 못함: { $error }

# Offline
sending-offline-queued = 오프라인 상태입니다. 연결되면 메시지를 보냅니다.
sending-offline-not-kept = 오프라인 상태이며, 이 { -device }에 메시지를 보관할 수 없습니다. 전송될 때까지 종료하지 마십시오.
sending-busy-queued = 메일 서버가 혼잡합니다. 잠시 후 메시지를 보냅니다.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = 다시 온라인 상태입니다.
sending-back-online-kept =
    다시 온라인 상태입니다. “{ $subject }” 메시지는 { $unsure ->
        [yes] 이미 전송되었을 수 있으니 보낸 편지함을 확인하십시오
       *[no] 전송하지 못했습니다
    }. { $saved ->
        [yes] 임시 보관함에 있습니다.
       *[no] 이 { -device }에 보관되어 있습니다.
    }
sending-back-online-sent =
    { $n ->
       *[other] 다시 온라인 상태입니다. 대기 중이던 메시지 { $n }개를 보냈습니다.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [1] 다시 온라인 상태입니다. 변경 사항 1개를 서버에 적용하지 못했습니다.
       *[other] 다시 온라인 상태입니다. 변경 사항 { $n }개를 서버에 적용하지 못했습니다.
    }

# A message that could not be sent.
sending-maybe-sent = “{ $subject }” 메시지는 이미 전송되었을 수 있습니다. 다시 보내기 전에 보낸 편지함을 확인하십시오.
sending-not-sent = “{ $subject }” 메시지를 보내지 못했습니다.
sending-forwarded-gone = “{ $subject }” 메시지를 보내지 못했습니다: 전달하려는 메시지가 더 이상 서버에 없어 해당 첨부 파일이 제거되었습니다.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } 임시 보관함에 있습니다.
sending-why-kept = { $why } 이 { -device }에 보관되어 있습니다.
sending-why-lost = { $why } 아무 곳에도 저장할 수 없었으므로 종료하면 사라집니다.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } 작성하던 내용은 로그인하면 임시 보관함에 있습니다.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
       *[other] 메시지를 보내지 않습니다. 연결되면 임시 보관함에 저장됩니다.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = 메시지
sending-quoted-subject = “{ $subject }”
sending-quit-writing = { $what } 작성이 끝나지 않았습니다.
sending-quit-unscheduled = Nimbra가 종료되기 전에 { $what }을(를) 예약하지 못했습니다.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } 로컬에 저장되어 있으며 서버가 응답하면 임시 보관함으로 이동합니다.
