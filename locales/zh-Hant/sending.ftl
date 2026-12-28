# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = 正在寄出…
sending-recovery-incomplete = Nimbra 無法檢查所有等待寄出的郵件。再次寄出前，請查看寄件備份和草稿。
sending-sent = 郵件已寄出。
# { $subject } is the message's subject, shortened.
sending-sent-waiting = 已寄出等待中的「{ $subject }」。
sending-copy-later = Nimbra 會保留一份副本，並在伺服器允許時放入寄件備份。
sending-copy-unconfirmed = Nimbra 無法確認寄件備份中是否有副本。
sending-copy-no-sent = 此帳號沒有寄件備份資料夾，因此 Nimbra 會保留一份副本。在「設定 › 帳號」中選擇一個，Nimbra 就會放入其中。
sending-choose-sent = 選擇寄件備份資料夾

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = 附件仍在移至你選擇的帳號。請稍後再試一次。
sending-empty = 請先撰寫主旨或內容。
# Send, with an address that is not one, or with none at all.
sending-wrong-address = 「{ $address }」不是有效的電子郵件地址。
sending-no-recipient = 請至少新增一位收件人。
sending-too-large = 附件總計上限為 25 MB。
sending-sample-mode = 範例模式：郵件並未寄出。
sending-not-connected = 該帳號未連線。請稍後再試一次。
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = 未寄出：{ $error }

# Offline
sending-offline-queued = 你目前離線。連線恢復後就會寄出郵件。
sending-offline-not-kept = 你目前離線，而且郵件無法保存在這部{ -device }上。在郵件寄出之前，請勿結束 Nimbra。
sending-busy-queued = 郵件伺服器忙碌中。郵件稍後就會寄出。

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = 已恢復連線。
sending-back-online-kept =
    已恢復連線。「{ $subject }」{ $unsure ->
        [yes] 可能已經寄出：請檢查寄件備份
       *[no] 無法寄出
    }。{ $saved ->
        [yes] 它在草稿中。
       *[no] 它保存在這部{ -device }上。
    }
sending-back-online-sent =
    { $n ->
       *[other] 已恢復連線。已寄出 { $n } 封等待中的郵件。
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [1] 已恢復連線。有一項變更無法在伺服器上完成。
       *[other] 已恢復連線。有 { $n } 項變更無法在伺服器上完成。
    }

# A message that could not be sent.
sending-maybe-sent = 「{ $subject }」可能已經寄出：再次寄出前請先檢查寄件備份。
sending-not-sent = 「{ $subject }」未寄出。
sending-forwarded-gone = 「{ $subject }」未寄出：所轉寄的郵件已不在伺服器上，因此其附件已被移除。
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why }它在草稿中。
sending-why-kept = { $why }它保存在這部{ -device }上。
sending-why-lost = { $why }它無法儲存在任何地方，結束 Nimbra 就會遺失。
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why }登入後，您正在撰寫的內容會在草稿中。

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
       *[other] 郵件不會寄出。連線恢復後會存入草稿。
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = 一封郵件
sending-quoted-subject = 「{ $subject }」
sending-quit-writing = { $what }尚未寫完。
sending-quit-unscheduled = Nimbra 結束前，{ $what }尚未排程。
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why }它已儲存在本機，伺服器回應後會存入草稿。
