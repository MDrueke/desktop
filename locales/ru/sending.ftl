# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Отправка…
sending-recovery-incomplete = Nimbra не удалось проверить все ожидающие письма. Прежде чем отправлять снова, проверьте Отправленные и Черновики.
sending-sent = Письмо отправлено.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = Отправлено ожидавшее письмо «{ $subject }».
sending-copy-later = Копия сохранена и попадёт в «Отправленные», когда сервер это позволит.
sending-copy-unconfirmed = Не удалось проверить, есть ли копия в «Отправленных».
sending-copy-no-sent = У этого аккаунта нет папки «Отправленные», поэтому копия сохранена. Выберите папку в разделе «Настройки › Аккаунты», и копия попадёт туда.
sending-choose-sent = Выбрать папку «Отправленные»

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Вложения ещё переносятся в выбранный аккаунт. Повторите чуть позже.
sending-empty = Сначала напишите тему или текст письма.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = «{ $address }» не является адресом электронной почты.
sending-no-recipient = Добавьте хотя бы одного получателя.
sending-too-large = Вложения могут занимать не более 25 МБ в сумме.
sending-sample-mode = Деморежим: письмо никуда не отправлено.
sending-not-connected = Этот аккаунт не подключён. Повторите чуть позже.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Не отправлено: { $error }

# Offline
sending-offline-queued = Нет подключения к сети. Письмо будет отправлено, когда связь вернётся.
sending-offline-not-kept = Нет подключения к сети, и письмо нельзя сохранить на этом { -device }. Не закрывайте приложение, пока оно не отправится.
sending-busy-queued = Почтовый сервер сейчас занят. Письмо будет отправлено чуть позже.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Снова в сети.
sending-back-online-kept =
    Снова в сети. Письмо «{ $subject }» { $unsure ->
        [yes] возможно, уже отправлено: проверьте «Отправленные»
       *[no] не удалось отправить
    }. { $saved ->
        [yes] Оно в черновиках.
       *[no] Оно хранится на этом { -device }.
    }
sending-back-online-sent =
    { $n ->
        [one] Снова в сети. Отправлено { $n } ожидавшее письмо.
        [few] Снова в сети. Отправлено { $n } ожидавших письма.
        [many] Снова в сети. Отправлено { $n } ожидавших писем.
       *[other] Снова в сети. Отправлено { $n } ожидавшего письма.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [1] Снова в сети. Одно изменение не удалось внести на сервере.
        [one] Снова в сети. { $n } изменение не удалось внести на сервере.
        [few] Снова в сети. { $n } изменения не удалось внести на сервере.
        [many] Снова в сети. { $n } изменений не удалось внести на сервере.
       *[other] Снова в сети. { $n } изменения не удалось внести на сервере.
    }

# A message that could not be sent.
sending-maybe-sent = Письмо «{ $subject }», возможно, уже отправлено: проверьте «Отправленные», прежде чем отправлять его снова.
sending-not-sent = Письмо «{ $subject }» не отправлено.
sending-forwarded-gone = Письмо «{ $subject }» не отправлено: пересылаемого письма больше нет на сервере, поэтому его вложения удалены.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Оно в черновиках.
sending-why-kept = { $why } Оно хранится на этом { -device }.
sending-why-lost = { $why } Его не удалось нигде сохранить, поэтому при выходе оно потеряется.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } То, что вы писали, появится в черновиках, когда вы войдёте.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] Письмо не будет отправлено. Оно попадёт в черновики, когда связь вернётся.
       *[other] Письма не будут отправлены. Они попадут в черновики, когда связь вернётся.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Письмо
sending-quoted-subject = Письмо «{ $subject }»
sending-quit-writing = { $what } осталось недописанным.
sending-quit-unscheduled = { $what } не было запланировано до завершения работы Nimbra.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Оно сохранено локально и попадёт в черновики, как только сервер ответит.
