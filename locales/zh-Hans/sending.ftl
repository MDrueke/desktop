# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = 正在发送…
sending-recovery-incomplete = Nimbra 无法检查所有等待发送的邮件。再次发送前，请查看已发送和草稿。
sending-sent = 邮件已发送。
# { $subject } is the message's subject, shortened.
sending-sent-waiting = 已发送等待中的“{ $subject }”。
sending-copy-later = Nimbra 会保留一份副本，并在服务器允许时放入“已发送”。
sending-copy-unconfirmed = Nimbra 无法确认“已发送”中是否有副本。
sending-copy-no-sent = 此账户没有“已发送”文件夹，因此 Nimbra 会保留一份副本。在“设置 › 账户”中选取一个，Nimbra 就会放入其中。
sending-choose-sent = 选取“已发送”文件夹

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = 附件仍在移到你选择的账户。请稍后再试。
sending-empty = 请先填写主题或邮件内容。
# Send, with an address that is not one, or with none at all.
sending-wrong-address = “{ $address }”不是有效的电子邮件地址。
sending-no-recipient = 请至少添加一位收件人。
sending-too-large = 附件总大小上限为 25 MB。
sending-sample-mode = 示例模式：邮件未发送到任何地方。
sending-not-connected = 该账户未连接。请稍后再试。
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = 未发送：{ $error }

# Offline
sending-offline-queued = 你已离线。连接恢复后会发送邮件。
sending-offline-not-kept = 你已离线，且邮件无法保存在这台{ -device }上。发送完成前请勿退出。
sending-busy-queued = 邮件服务器繁忙。邮件稍后会发送。

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = 已恢复联网。
sending-back-online-kept =
    已恢复联网。“{ $subject }”{ $unsure ->
        [yes] 可能已经发送：请查看“已发送”
       *[no] 无法发送
    }。{ $saved ->
        [yes] 它在草稿中。
       *[no] 它保存在这台{ -device }上。
    }
sending-back-online-sent =
    { $n ->
       *[other] 已恢复联网。已发送 { $n } 封等待中的邮件。
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [1] 已恢复联网。有一项更改无法在服务器上完成。
       *[other] 已恢复联网。有 { $n } 项更改无法在服务器上完成。
    }

# A message that could not be sent.
sending-maybe-sent = “{ $subject }”可能已经发送：再次发送前请查看“已发送”。
sending-not-sent = “{ $subject }”未发送。
sending-forwarded-gone = “{ $subject }”未发送：所转发的邮件已不在服务器上，因此其附件已被移除。
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why }它在草稿中。
sending-why-kept = { $why }它保存在这台{ -device }上。
sending-why-lost = { $why }它无法保存到任何地方，因此退出将会丢失。
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why }登录后，你正在撰写的内容会在草稿中。

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
       *[other] 邮件不会发送。连接恢复后会存入草稿。
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = 一封邮件
sending-quoted-subject = “{ $subject }”
sending-quit-writing = { $what }尚未写完。
sending-quit-unscheduled = Nimbra 退出前，{ $what }未完成定时。
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why }它已存储在本地，服务器响应后会存入草稿。
