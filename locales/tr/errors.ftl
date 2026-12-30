# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Çevrimdışısınız. Bağlantı geri geldiğinde Nimbra eksikleri tamamlayacak.
errors-no-answer = { $host } yanıt vermekte çok gecikti. Biraz sonra yeniden deneyin.
errors-signed-out = Oturumunuzun süresi doldu
errors-rate-limited = Gmail şu anda meşgul (çok fazla istek). Bir dakika sonra yeniden deneyin.
errors-busy = Posta sunucusu meşgul. Biraz sonra yeniden deneyin.
errors-other-mailbox = Postalar henüz paylaşılan bir posta kutusu ile başka bir posta kutusu arasında taşınamaz.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Bu iletinin Message-ID’si yok, bu yüzden başka bir hesaba konulamaz.
errors-not-kept = Sunucu bu iletiyi kabul etti, ancak ileti o klasörde değil.
errors-all-mail-hidden = Tüm Postalar IMAP'te gizliyken Gmail bir posta kutusundan posta çıkaramaz. Gmail ayarlarında, Etiketler altında Tüm Postalar için IMAP'te göster'i açın.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft { $address } adresini açmanıza izin vermedi. Ona Tam Erişim izniniz olduğunu ve onun için IMAP’in açık olduğunu denetleyin (yöneticiniz ikisini de denetleyebilir). Yeni bir iznin çalışması bir saati bulabilir.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Bu bir e-posta adresi değil.
errors-shared-mailbox-own-address = Bu, bu hesabın kendi adresi. Onunla paylaşılan bir posta kutusu ekleyin.
errors-shared-mailbox-already-there = Bu paylaşılan posta kutusu zaten var.
errors-shared-mailbox-not-microsoft = Paylaşılan bir posta kutusunu bu şekilde yalnızca bir Microsoft hesabı açabilir.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Bir hesap en fazla { $most } paylaşılan posta kutusu açabilir.
errors-shared-mailbox-no-id = Nimbra onu ekleyemedi. Yeniden deneyin.
errors-may-have-arrived = Gmail’den yanıt gelmedi. Bağlantınızı kontrol edin.
errors-too-large = Bu görüşme Nimbra’da açılamayacak kadar büyük.
errors-draft-gone = Bu taslak artık Gmail’de değil.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud burada Apple Hesabı parolanızı değil, uygulamaya özel bir parola istiyor.
       *[other] { $name } burada hesabın kendi parolasını değil, bir uygulama parolası istiyor.
    }
errors-auth-failed = Sunucu kullanıcı adını veya parolayı kabul etmedi.
errors-smtp-turned-off = Bu hesabın postasını göndermek için Microsoft’ta yeniden oturum açın: kuruluşu SMTP üzerinden göndermeyi kapattı.
errors-needs-full-access = Kalıcı olarak silmek için Google’dan bir izin daha gerekiyor.
errors-needs-consent = Hesabın fotoğrafını göstermek için Microsoft’ta yeniden oturum açın.
errors-alias-not-an-address = Bu bir e-posta adresi değil.
errors-alias-own-address = Bu, hesabın kendi adresi.
errors-alias-already-there = Bu adres zaten var.
# A background request stopped because what started it was paused.
errors-held = bir arka plan isteği geri çekildi
