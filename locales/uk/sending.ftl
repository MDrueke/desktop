# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Надсилання…
sending-recovery-incomplete = Nimbra не вдалося перевірити всі листи, що чекають. Перш ніж надсилати знову, перегляньте Надіслані та Чернетки.
sending-sent = Лист надіслано.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = Надіслано «{ $subject }», що чекав у черзі.
sending-copy-later = Копію збережено, і вона потрапить у «Надіслані», щойно сервер це дозволить.
sending-copy-unconfirmed = Не вдалося перевірити, чи є копія в «Надісланих».
sending-copy-no-sent = Цей обліковий запис не має папки «Надіслані», тому копію збережено. Виберіть папку в розділі «Параметри › Облікові записи», і копія потрапить туди.
sending-choose-sent = Вибрати папку «Надіслані»

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Вкладення ще переміщуються до вибраного облікового запису. Спробуйте ще раз за мить.
sending-empty = Спершу напишіть тему або текст листа.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = «{ $address }» не є адресою електронної пошти.
sending-no-recipient = Додайте принаймні одного одержувача.
sending-too-large = Загальний розмір вкладень не може перевищувати 25 МБ.
sending-sample-mode = Демо-режим: лист нікуди не надіслано.
sending-not-connected = Цей обліковий запис не підключено. Спробуйте ще раз за мить.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Не надіслано: { $error }

# Offline
sending-offline-queued = Ви офлайн. Лист буде надіслано, коли з’єднання відновиться.
sending-offline-not-kept = Ви офлайн, і лист не можна зберегти на цьому { -device }. Не виходьте з програми, доки його не буде надіслано.
sending-busy-queued = Поштовий сервер зараз зайнятий. Лист буде надіслано трохи згодом.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Знову онлайн.
sending-back-online-kept =
    Знову онлайн. «{ $subject }»: { $unsure ->
        [yes] можливо, уже надіслано, перевірте «Надіслані»
       *[no] не вдалося надіслати
    }. { $saved ->
        [yes] Лист у «Чернетках».
       *[no] Він зберігається на цьому { -device }.
    }
sending-back-online-sent =
    { $n ->
        [one] Знову онлайн. Надіслано { $n } лист, що чекав.
        [few] Знову онлайн. Надіслано { $n } листи, що чекали.
        [many] Знову онлайн. Надіслано { $n } листів, що чекали.
       *[other] Знову онлайн. Надіслано { $n } листа, що чекали.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [1] Знову онлайн. Одну зміну не вдалося внести на сервері.
        [one] Знову онлайн. { $n } зміну не вдалося внести на сервері.
        [few] Знову онлайн. { $n } зміни не вдалося внести на сервері.
        [many] Знову онлайн. { $n } змін не вдалося внести на сервері.
       *[other] Знову онлайн. { $n } зміни не вдалося внести на сервері.
    }

# A message that could not be sent.
sending-maybe-sent = «{ $subject }», можливо, уже надіслано: перевірте «Надіслані», перш ніж надсилати знову.
sending-not-sent = «{ $subject }» не надіслано.
sending-forwarded-gone = «{ $subject }» не надіслано: листа, який ви пересилаєте, більше немає на сервері, тому його вкладення вилучено.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Лист у «Чернетках».
sending-why-kept = { $why } Він зберігається на цьому { -device }.
sending-why-lost = { $why } Його не вдалося ніде зберегти, тож після виходу він буде втрачений.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } Те, що ви писали, буде в «Чернетках», щойно ви ввійдете.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] Лист не буде надіслано. Він потрапить у «Чернетки», коли з’єднання відновиться.
       *[other] Листи не буде надіслано. Вони потраплять у «Чернетки», коли з’єднання відновиться.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Лист
sending-quoted-subject = «{ $subject }»
sending-quit-writing = { $what } не дописано.
sending-quit-unscheduled = { $what } не було заплановано до закриття Nimbra.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Його збережено локально, і він потрапить у «Чернетки», щойно сервер відповість.
