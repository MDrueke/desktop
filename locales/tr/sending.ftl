# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Gönderiliyor…
sending-recovery-incomplete = Nimbra bekleyen iletilerin hepsini denetleyemedi. Yeniden göndermeden önce Gönderilenler ve Taslaklar'a bakın.
sending-sent = İleti gönderildi.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = Bekleyen “{ $subject }” gönderildi.
sending-copy-later = Nimbra bir kopyasını saklar ve sunucu izin verdiğinde Gönderilenler’e koyar.
sending-copy-unconfirmed = Nimbra, Gönderilenler’de bir kopyası olup olmadığını denetleyemedi.
sending-copy-no-sent = Bu hesabın Gönderilenler klasörü yok, bu yüzden Nimbra bir kopyasını saklar. Ayarlar › Hesaplar bölümünden bir klasör seçtiğinizde Nimbra kopyayı oraya koyar.
sending-choose-sent = Gönderilenler klasörünü seç

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Ekler hâlâ seçtiğiniz hesaba taşınıyor. Birazdan yeniden deneyin.
sending-empty = Önce bir konu veya ileti yazın.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = “{ $address }” geçerli bir e-posta adresi değil.
sending-no-recipient = En az bir alıcı ekleyin.
sending-too-large = Eklerin toplamı en fazla 25 MB olabilir.
sending-sample-mode = Örnek mod: ileti hiçbir yere gönderilmedi.
sending-not-connected = Bu hesap bağlı değil. Birazdan yeniden deneyin.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Gönderilmedi: { $error }

# Offline
sending-offline-queued = Çevrimdışısınız. İleti, bağlantı geri geldiğinde gönderilecek.
sending-offline-not-kept = Çevrimdışısınız ve ileti bu { -device } üzerinde tutulamıyor. Gönderilene kadar uygulamadan çıkmayın.
sending-busy-queued = Posta sunucusu meşgul. İleti biraz sonra gönderilecek.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Yeniden çevrimiçi.
sending-back-online-kept =
    Yeniden çevrimiçi. “{ $subject }” { $unsure ->
        [yes] gönderilmiş olabilir: Gönderilenler’e bakın
       *[no] gönderilemedi
    }. { $saved ->
        [yes] Taslaklarda duruyor.
       *[no] Bu { -device } üzerinde tutuluyor.
    }
sending-back-online-sent =
    { $n ->
        [one] Yeniden çevrimiçi. Bekleyen { $n } ileti gönderildi.
       *[other] Yeniden çevrimiçi. Bekleyen { $n } ileti gönderildi.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] Yeniden çevrimiçi. Bir değişiklik sunucuda yapılamadı.
       *[other] Yeniden çevrimiçi. { $n } değişiklik sunucuda yapılamadı.
    }

# A message that could not be sent.
sending-maybe-sent = “{ $subject }” gönderilmiş olabilir: yeniden göndermeden önce Gönderilenler’e bakın.
sending-not-sent = “{ $subject }” gönderilmedi.
sending-forwarded-gone = “{ $subject }” gönderilmedi: iletilen ileti artık sunucuda değil, bu yüzden ekleri kaldırıldı.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Taslaklarda duruyor.
sending-why-kept = { $why } Bu { -device } üzerinde tutuluyor.
sending-why-lost = { $why } Hiçbir yere kaydedilemedi; uygulamadan çıkarsanız kaybolur.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } Yazmakta olduğunuz ileti, oturum açtığınızda taslaklarda olacak.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] İleti gönderilmeyecek. Bağlantı geri geldiğinde Taslaklara kaydedilecek.
       *[other] İletiler gönderilmeyecek. Bağlantı geri geldiğinde Taslaklara kaydedilecek.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Bir ileti
sending-quoted-subject = “{ $subject }”
sending-quit-writing = { $what } yarım kaldı.
sending-quit-unscheduled = { $what }, Nimbra kapanmadan önce planlanmadı.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Yerel olarak kaydedildi; sunucu yanıt verince Taslaklar'a gider.
