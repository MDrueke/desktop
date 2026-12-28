# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = 送信中…
sending-recovery-incomplete = Nimbra は待機中のメッセージをすべて確認できませんでした。もう一度送信する前に、送信済みと下書きを確認してください。
sending-sent = メッセージを送信しました。
# { $subject } is the message's subject, shortened.
sending-sent-waiting = 待機中だった「{ $subject }」を送信しました。
sending-copy-later = コピーを保存し、サーバーが許可したときに送信済みに入れます。
sending-copy-unconfirmed = 送信済みにコピーがあるか確認できませんでした。
sending-copy-no-sent = このアカウントには送信済みフォルダがないため、コピーを保存しています。「設定 › アカウント」でフォルダを選ぶと、そこに入れます。
sending-choose-sent = 送信済みフォルダを選択

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = 添付ファイルを選択したアカウントに移動中です。しばらくしてからもう一度お試しください。
sending-empty = 先に件名かメッセージを入力してください。
# Send, with an address that is not one, or with none at all.
sending-wrong-address = 「{ $address }」は有効なメールアドレスではありません。
sending-no-recipient = 宛先を1つ以上追加してください。
sending-too-large = 添付ファイルは合計25 MBまでです。
sending-sample-mode = サンプルモード：メッセージはどこにも送信されていません。
sending-not-connected = そのアカウントは接続されていません。しばらくしてからもう一度お試しください。
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = 送信されませんでした：{ $error }

# Offline
sending-offline-queued = オフラインです。接続が戻るとメッセージが送信されます。
sending-offline-not-kept = オフラインで、メッセージをこの{ -device }に保存できません。送信されるまで終了しないでください。
sending-busy-queued = メールサーバーが混み合っています。メッセージはまもなく送信されます。

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = オンラインに戻りました。
sending-back-online-kept =
    オンラインに戻りました。「{ $subject }」は{ $unsure ->
        [yes] すでに送信された可能性があります。送信済みを確認してください
       *[no] 送信できませんでした
    }。{ $saved ->
        [yes] 下書きにあります。
       *[no] この{ -device }に保存されています。
    }
sending-back-online-sent =
    { $n ->
       *[other] オンラインに戻りました。待機中だった{ $n }件のメッセージを送信しました。
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
       *[other] オンラインに戻りました。{ $n }件の変更をサーバーに反映できませんでした。
    }

# A message that could not be sent.
sending-maybe-sent = 「{ $subject }」はすでに送信された可能性があります。もう一度送信する前に送信済みを確認してください。
sending-not-sent = 「{ $subject }」は送信されませんでした。
sending-forwarded-gone = 「{ $subject }」は送信されませんでした：転送するメッセージがサーバー上にもうないため、その添付ファイルは削除されました。
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why }下書きにあります。
sending-why-kept = { $why }この{ -device }に保存されています。
sending-why-lost = { $why }どこにも保存できなかったため、終了すると失われます。
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why }作成中だった内容は、サインインすると下書きに入ります。

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
       *[other] メッセージは送信されません。接続が戻ると下書きに保存されます。
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = メッセージ
sending-quoted-subject = 「{ $subject }」
sending-quit-writing = { $what }が作成途中のままです。
sending-quit-unscheduled = Nimbraの終了前に{ $what }は予約されませんでした。
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why }ローカルに保存されており、サーバーが応答すると下書きに移ります。
