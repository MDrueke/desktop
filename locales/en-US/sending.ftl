# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Sending…
sending-recovery-incomplete = Nimbra couldn’t check all pending messages. Check Sent and Drafts before sending again.
sending-sent = Message sent.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = Sent “{ $subject }”, which was waiting.
# Added after a notice that mail was sent, when its copy is not in Sent yet: the server
# (IMAP) did not take it there, so it is kept and filed later, or it could not be checked.
sending-copy-later = Nimbra keeps a copy and files it in Sent when the server allows it.
sending-copy-unconfirmed = Nimbra could not check that Sent has a copy.
# Instead, when the account (IMAP) has no Sent folder at all: the copy waits until one is
# chosen in Settings › Accounts › the account › Mailbox behaviors. The notice's button opens it.
sending-copy-no-sent = This account has no Sent folder, so Nimbra keeps a copy. Choose one in Settings › Accounts, and Nimbra files it there.
sending-choose-sent = Choose Sent folder

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = The attachments are still moving to the account you picked. Try again in a moment.
sending-empty = Write a subject or a message first.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = “{ $address }” is not a valid email address.
sending-no-recipient = Add at least one recipient.
sending-too-large = Attachments can be 25 MB in total.
sending-sample-mode = Sample mode: the message was not sent anywhere.
sending-not-connected = That account is not connected. Try again in a moment.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Not sent: { $error }

# Offline
sending-offline-queued = You’re offline. The message will be sent when the connection is back.
sending-offline-not-kept = You’re offline, and the message can’t be kept on this { -device }. Don’t quit until it has been sent.
# The server had no room to take the message now; nothing went out, and the app sends it again by itself.
sending-busy-queued = The mail server is busy. The message will be sent in a moment.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Back online.
sending-back-online-kept =
    Back online. “{ $subject }” { $unsure ->
        [yes] may already be sent: check Sent
       *[no] could not be sent
    }. { $saved ->
        [yes] It is in Drafts.
       *[no] It is kept on this { -device }.
    }
sending-back-online-sent =
    { $n ->
        [one] Back online. { $n } waiting message was sent.
       *[other] Back online. { $n } waiting messages were sent.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] Back online. One change could not be made on the server.
       *[other] Back online. { $n } changes could not be made on the server.
    }

# A message that could not be sent.
sending-maybe-sent = “{ $subject }” may already be sent: check Sent before sending it again.
sending-not-sent = “{ $subject }” was not sent.
# The same, for a forward whose forwarded message was moved or deleted on the server.
sending-forwarded-gone = “{ $subject }” was not sent: the forwarded message is no longer on the server, so its attachments were removed.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } It is in Drafts.
sending-why-kept = { $why } It is kept on this { -device }.
sending-why-lost = { $why } It could not be saved anywhere, so quitting loses it.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } What you were writing will be in Drafts once you sign in.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] The message won’t be sent. It goes to Drafts when the connection is back.
       *[other] The messages won’t be sent. They go to Drafts when the connection is back.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = A message
sending-quoted-subject = “{ $subject }”
sending-quit-writing = { $what } was left unfinished.
sending-quit-unscheduled = { $what } was not scheduled before Nimbra quit.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } It is saved locally and goes to Drafts once the server answers.
