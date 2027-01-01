# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Bitti
reading-delete = Sil
reading-mark-done = Bitti olarak işaretle
reading-snooze = Ertele
reading-star = Yıldızla
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = Okundu
reading-word-unread = Okunmadı
reading-word-move = Taşı
reading-remove-star = Yıldızı kaldır
reading-labels = Etiketler
reading-tags = İşaretler
reading-move-to = Taşı
reading-move-to-trash = Çöp kutusuna taşı
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Taslağı sil
reading-more-actions = Diğer eylemler
reading-back-to-list = Listeye dön
reading-toggle-list = İleti listesini göster veya gizle
reading-edit-draft = Taslağı düzenle
reading-edit-draft-tip = Bu taslağı düzenleyicide aç
reading-previous-thread = Önceki görüşme
reading-next-thread = Sonraki görüşme

# The bar that finds words in the open conversation.
reading-find-placeholder = Bu görüşmede bul
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } / { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } / { $total }+
reading-find-none = Eşleşme yok
reading-find-previous = Önceki eşleşme
reading-find-next = Sonraki eşleşme
reading-find-close = Kapat
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = Daraltılmış metindeki eşleşmeleri göster

## A message's header

reading-reply-to-message = Bu iletiyi yanıtla
reading-reply-all-to-message = Bu iletide tümünü yanıtla
reading-forward-message = Bu iletiyi ilet
reading-text-size = Metin boyutu
reading-message-actions = Bu ileti için diğer eylemler
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Bitiş: { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = kime: { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = kime: { $first }, { $second } ve { $n } kişi daha
reading-to-you = kime: siz
reading-to-undisclosed = kime: gizli alıcılar
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = ben
# The sender, when it is one of the user's own addresses without a name.
reading-me = Ben

## The details card under a message's header

reading-field-from = Kimden
reading-field-to = Kime
reading-field-cc = Bilgi
reading-field-reply-to = Yanıt adresi
reading-field-date = Tarih
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Kimden: { $value }
reading-copied-to = Kime: { $value }
reading-copied-cc = Bilgi: { $value }
reading-copied-reply-to = Yanıt adresi: { $value }
reading-copied-date = Tarih: { $value }
# A pill beside the user's own address.
reading-you = Siz
reading-copied = Kopyalandı
reading-copy-all = Tümünü kopyala
reading-copy-address = Adresi kopyala
reading-copy-date = Tarihi kopyala
reading-code = Doğrulama kodu
reading-copy-code = Kodu kopyala

## Attachments

reading-quick-look = Hızlı Bakış
reading-show-in-folder = Klasörde Göster
reading-add-to-calendar = Takvime ekle
reading-event-all-day = Tüm gün
reading-event-range = { $start } – { $end }
reading-event-cancelled = İptal edildi
reading-event-join = Katıl
reading-event-copy-phone = Numarayı kopyala
reading-saved = Kaydedildi
reading-save-ask = Kaydet…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = { $folder } klasörüne kaydedildi
reading-save-to = { $folder } klasörüne kaydet
reading-save-all = Tümünü kaydet
reading-save-picked = { $n } dosyayı kaydet
reading-files-dragged = { $n ->
    [one] 1 dosya
   *[other] { $n } dosya
}
reading-save-all-to = Tümünü { $folder } klasörüne kaydet
reading-drag-not-ready = { $name } hâlâ indiriliyor. Birazdan yeniden sürükleyin.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = DOSYA
reading-attachments-need-account = Ekler için bağlı bir hesap gerekir.
reading-preview-failed = Dosya önizlenemedi: { $error }
reading-save-failed = Ek kaydedilemedi: { $error }
reading-ask-save-failed = Nereye kaydedileceği sorulamadı: { $error }
reading-download-failed = Ek alınamadı: { $error }
reading-image-failed = Resim alınamadı: { $error }
reading-open-not-what-it-says = Bu ekin içeriği adıyla uyuşmadığı için açılmadı.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } klasörü bulunamadığı için İndirilenler’e kaydedildi.

## The thread

reading-remove-label = Etiketi kaldır
reading-remove-tag = İşareti kaldır
reading-in-trash-own-server = Çöp Kutusu’nda. Posta sunucunuz bir süre sonra silebilir.
reading-in-trash-gmail = Çöp Kutusu’nda. Gmail 30 gün sonra kalıcı olarak siler.
reading-restore = Geri yükle
reading-in-spam = Bu ileti Spam’de. Bağlantılarına ve eklerine dikkat edin.
reading-not-spam = Spam değil
reading-unsubscribe = Abonelikten çık
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Abonelikten çıkmak için tarayıcınızda { $host } adresini açar
reading-unsubscribe-opens-page = Abonelikten çıkmak için listenin sayfasını tarayıcınızda açar
reading-unsubscribe-prepares = Göndermeniz için bir abonelikten çıkma e-postası hazırlar
reading-unsubscribe-invalid = Bu listenin abonelikten çıkma adresi geçerli değil.
reading-unsubscribe-busy = Yazdığınızı bitirin veya kapatın, sonra Abonelikten çık’a yeniden tıklayın.
reading-unsubscribe-asks = Sayfasını açmadan { $host } adresinden aboneliğinizi sonlandırmasını ister
reading-unsubscribed = Abonelikten çıkıldı
reading-unsubscribe-sent = Abonelikten çıkma isteğiniz { $host } adresine gönderildi.
reading-unsubscribe-refused = { $host } isteği kabul etmedi. Sayfasını açmak için Abonelikten çık’a yeniden tıklayın.
reading-expand-all = Tümünü genişlet
reading-collapse-all = Tümünü daralt
# The button on a reply's quoted history.
reading-quoted-show = Kırpılan içeriği göster
reading-quoted-hide = Genişletilen içeriği gizle
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] Çöp Kutusu’nda olmayan { $n } ileti
       *[other] Çöp Kutusu’nda olmayan { $n } ileti
    }
reading-aside-not-in-spam =
    { $n ->
        [one] Spam’de olmayan { $n } ileti
       *[other] Spam’de olmayan { $n } ileti
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } silinmiş ileti
       *[other] { $n } silinmiş ileti
    }
reading-aside-in-spam =
    { $n ->
        [one] Spam’de { $n } ileti
       *[other] Spam’de { $n } ileti
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] Çöp Kutusu’nda veya Spam’de { $n } ileti
       *[other] Çöp Kutusu’nda veya Spam’de { $n } ileti
    }
reading-aside-show = Göster
reading-message-deleted = Silindi
reading-message-in-spam = Spam’de
reading-message-draft = Taslak
reading-aside-hide = Gizle
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } gizli ileti
       *[other] { $n } gizli ileti
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = gönderen: { $names }
reading-senders-two = { $a } ve { $b }
reading-senders-three = { $a }, { $b } ve { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } ve { $n } kişi daha
       *[other] { $a }, { $b } ve { $n } kişi daha
    }

## A message's body

reading-long-message = Bu ileti uzun olduğu için geri kalanı gösterilmiyor.
reading-show-whole-message = İletinin tamamını göster
reading-images-hidden = Gizliliğinizi korumak için uzak resimler gizlendi.
reading-load-images = Resimleri yükle
reading-images-off = Okuyucu görünümünde resimler gizli.
reading-show-images = Resimleri göster
reading-images-shown = Okuyucu görünümünde resimler gösteriliyor.
reading-hide-images = Resimleri gizle
reading-images-always-from = Her zaman: { $sender }
reading-images-unverified = Nimbra bu göndereni doğrulayamadı.
reading-images-failed = Bu e-posta göndereninin denetiminden geçemedi, bu yüzden görselleri otomatik olarak yüklenmeyecek.
# An image that is not shown, with its description.
reading-image-alt = Resim: { $alt }
reading-no-content = İçerik yok
reading-load-failed = Bu ileti yüklenemedi.
reading-message-gone = Bu ileti artık sunucuda değil.
reading-show-failed = Bu ileti gösterilemedi.
reading-try-again = Yeniden dene
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Özet
reading-brief-from =
    { $n ->
        [one] { $n } iletiden
       *[other] { $n } iletiden
    }

## Notices

reading-no-html = Bu iletinin gösterilecek bir HTML sürümü yok.
reading-original-unavailable = Orijinal görünüm bu sistemde kullanılamıyor.
reading-still-loading = İleti hâlâ yükleniyor. Birazdan yeniden deneyin.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Nimbra’dan yazdırıldı: { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Görüşme · { $n } ileti
       *[other] Görüşme · { $n } ileti
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = İleti { $place } / { $n }
reading-print-message = İleti
reading-print-no-subject = (konu yok)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = kime: { $names }
reading-print-cc = bilgi: { $names }
reading-print-opened-pdf = Bu masaüstünde yazdırma penceresi yok, bu yüzden PDF olarak açıldı. Oradan yazdırın.
reading-print-failed = Sayfalar yazdırmaya hazırlanamadı. Birazdan yeniden deneyin.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Bu ileti burada gösterilemeyecek kadar büyük.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = İmzalı
reading-smime-signed-encrypted = İmzalı ve şifreli
reading-smime-unverified = İmza doğrulanmadı
reading-smime-mismatch = İmzalayan eşleşmiyor
reading-smime-invalid = İmza geçersiz
reading-smime-encrypted = Şifreli
reading-smime-locked = Şifre çözülemiyor
reading-smime-trusted-detail = İmza geçerli ve sertifikası güvenilir. İleti imzalandığından beri değişmedi.
reading-smime-unverified-detail = İmza geçerli, ancak sertifikası bu { -device } tarafından güvenilmeyen bir yetkiliden geliyor.
reading-smime-mismatch-detail = İmza geçerli, ancak sertifikası gönderenin adresi için değil, başka bir adres için.
reading-smime-invalid-detail = İleti imzalandıktan sonra değişti ya da imza bozuk.
reading-smime-encrypted-detail = Bu ileti sizin için şifrelendi ve bu { -device } üzerinde şifresi çözüldü.
reading-smime-locked-detail = Bu ileti, bu { -device } üzerinde olmayan bir sertifika için şifrelenmiş. Okumak için sertifikayı Ayarlar’da içe aktarın.
reading-openpgp-unverified = İmzalı, anahtar doğrulanmadı
reading-openpgp-trusted-detail = İmza geçerli ve bu OpenPGP anahtarını siz doğruladınız. İleti imzalandığından beri değişmedi.
reading-openpgp-unverified-detail = İmza geçerli. Anahtarın gönderene ait olduğundan emin olmak için parmak izini gönderenle karşılaştırın, ardından Ayarlar’da doğrulandı olarak işaretleyin.
reading-openpgp-mismatch-detail = İmza geçerli, ancak OpenPGP anahtarı gönderenin adresi için değil, başka bir adres için.
reading-openpgp-locked-detail = Bu ileti OpenPGP ile şifrelenmiş. Okumak için OpenPGP anahtarınızı Ayarlar’da ekleyin.
reading-openpgp-changed = { $address } için OpenPGP anahtarı değişti. Güvenmeden önce yeni parmak izinin o kişiye ait olduğunu kendisiyle teyit edin.
reading-openpgp-changed-before = Önce: { $fingerprint }
reading-openpgp-changed-now = Şimdi: { $fingerprint }
reading-openpgp-attached-key = Bu iletiye bir OpenPGP anahtarı eklenmiş. Sahibine şifreli yazmak için anahtarı ekleyin.
reading-openpgp-add-key = Anahtarı ekle
reading-openpgp-key-added = { $address } için OpenPGP anahtarı eklendi.
reading-openpgp-key-not-added = Bu anahtar eklenemedi.

reading-view-eml = Kaynağı görüntüle
reading-source-title = İleti kaynağı
reading-source-tab-full = İletinin tamamı
reading-source-tab-headers = Üstbilgiler
reading-source-copy-eml = Kaynağı kopyala
reading-source-copy-headers = Üstbilgileri kopyala
reading-source-save-eml = Kaynağı kaydet
reading-source-loading = Kaynak yükleniyor…
reading-source-unavailable = Bu ileti için kaynak kullanılamıyor.
reading-source-failed = Kaynak yüklenemedi: { $error }
reading-source-truncated = Görüntüleyicinin akıcı kalması için ilk 256 KB gösteriliyor. İletinin tamamı için Kaynağı kopyala veya Kaynağı kaydet kullanın.
reading-source-too-large = Bu ileti 10 MB boyutundan büyük olduğu için panoya kopyalanmadı. Bunun yerine Kaynağı kaydet kullanın.
reading-source-copied = Kaynak kopyalandı
reading-source-saved = { $name } kaydedildi
notes-add = Not ekle
notes-edit = Notu düzenle
notes-placeholder = Kendinize bir not yazın…
notes-save = Notu kaydet
notes-delete = Notu sil
notes-deleted = Not silindi


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = Sonra yanıtla
reply-later-remove = Sonra yanıtla listesinden kaldır
reply-later-added = { $n ->
    [one] Sonra yanıtla listesine eklendi
   *[other] { $n } öğe Sonra yanıtla listesine eklendi
}
reply-later-removed = { $n ->
    [one] Sonra yanıtla listesinden kaldırıldı
   *[other] { $n } öğe Sonra yanıtla listesinden kaldırıldı
}
# Over the pile's list.
reply-later-count = { $n ->
    [one] Yanıtlanacak 1 görüşme
   *[other] Yanıtlanacak { $n } görüşme
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = Sırayla yanıtla
reply-later-skip = Atla
reply-later-stop = Durdur
reply-later-all-answered = Tümü yanıtlandı
reply-later-empty-title = Yanıtlanacak bir şey yok
reply-later-empty-line = Sonra yanıtla listesine eklediğiniz görüşmeler burada bekler.

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = { $sender } kişisinden ileti, { $when }
reading-message-draft-a11y = { $sender } kişisinin taslağı, { $when }
reading-attachments-a11y = Ekler
reading-more-files = +{ $n } daha
reading-more-files-a11y =
    { $n ->
        [one] { $n } ek daha göster
       *[other] { $n } ek daha göster
    }
reading-labels-a11y = Etiketler

reading-also-in = Şurada da var: { $accounts }

screener-ask = { $name } size ilk kez yazıyor. Postaları kabul edilsin mi?
screener-yes = Kabul et
screener-no = Engelle
screener-yes-tip = Kabul et: postaları bundan sonra gelen kutunuza gider
screener-no-tip = Engelle: postaları bundan sonra Engellenenler’e gider
screener-let-in = { $name } artık size yazabilir
screener-offline = Çevrimdışısınız. Bir göndereni engellemek için bağlantı gerekir.
screener-not-saved = Bu ayar değiştirilemedi.
scam-careful = Bu e-postaya dikkat edin.
scam-title = Bu ileti dolandırıcılık olabilir
scam-title-company = Bu ileti { $company } tarafından gönderilmemiş olabilir
scam-look-alike = İletinin geldiği yer: { $domain }. { $like } adresine benziyor ama farklı bir site.
scam-name-in-domain = İletinin geldiği yer: { $domain }. { $like } adını kullanıyor ama farklı bir site.
scam-other-ending = İletinin geldiği yer { $like } değil, { $domain }.
scam-claims-company = Gönderenin adı “{ $name }” ama iletinin geldiği yer: { $domain }.
scam-personal-mailbox = Gönderenin adı “{ $name }” ama ileti kişisel bir posta kutusundan geldi: { $address }.
scam-unreadable-sender = Gönderenin adı “{ $name }” ama adresi okunamıyor.
scam-hosted-page = Bir bağlantı, herkesin sayfa oluşturabildiği bir hizmete gidiyor: { $opens }.
scam-link-mismatch = Bir bağlantı { $shown } gösteriyor ama { $opens } adresini açıyor.
scam-link-look-alike = Bir bağlantı { $shown } gösteriyor ama yalnızca aynı siteye benzeyen { $opens } adresini açıyor.
scam-opens-look-alike = Bir bağlantı, { $like } gibi görünmesi için yapılmış { $opens } adresini açıyor.
scam-number-link = Bir bağlantı yalnızca sayılardan oluşan bir adres açıyor: { $opens }.
scam-known-name = { $name } genellikle { $address } adresinden değil, { $usual } adresinden yazar.
scam-failed-checks = İleti { $domain } adresinden geldiğini söylüyor ama bunu kanıtlayacak denetimleri geçemedi.
scam-address-in-name = Gönderenin adında kendisine ait olmayan bir e-posta adresi görünüyor: { $name }.
scam-risky-file = { $name } dosyası bilgisayarınıza zarar verebilir.
scam-replies-elsewhere = Yanıtlar farklı bir adrese gidiyor: { $address }.
scam-first-from-domain = { $domain } adresinden genellikle e-posta almazsınız.
scam-nameless = İleti { $domain } adresinden geldi ama bağlantıları { $opens } adresine gidiyor ve metinde ikisi de geçmiyor.
scam-hidden-text = İleti çok miktarda metin gizliyor; bu, spam filtrelerini aşmak için kullanılan bir hiledir.
scam-impossible-address = Gönderenin adresi { $address } gerçek olamaz.
scam-odd-letters = “{ $text }” içinde görünmez veya başkalarına benzeyen harfler gizli.
scam-your-name = Gönderenin adı olarak sizin adınız, { $name }, görünüyor ama ileti başka bir yerden geldi.
scam-mailbox-notice = İleti posta kutunuzla ilgili ama e-posta sağlayıcınızın gönderdiğini gösteren bir şey yok.
scam-greets-by-address = İleti size adınızla değil, e-posta adresinizle sesleniyor.
scam-only-picture = İleti yalnızca bir resimden oluşuyor ve kimin gönderdiğini kanıtlayan bir şey yok.
scam-to-spam = Spam’e taşı
scam-trust = Bu gönderene güven
scam-link-title = Bu bağlantı başka bir yere gidiyor
scam-link-detail = Metinde { $shown } yazıyor ama bağlantı { $opens } adresini açıyor.
scam-link-stay = Açma
scam-link-open = Yine de aç

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = { $name } ile geçmiş
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = Tümünü göster
reading-person-none = Başka görüşme yok
reading-person-about = Gönderen hakkında
reading-person-count =
    { $n ->
       *[other] { $n } görüşme daha
    }
reading-person-count-over = { $n } taneden fazla görüşme daha
reading-person-show-in = Her zaman şurada göster
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }: { $text }
