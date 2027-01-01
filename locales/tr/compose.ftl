# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Yeni ileti
compose-reply = Yanıtla
compose-pill-draft = Taslak

# Fields
compose-from = Kimden
compose-from-tip = Başka bir adresten gönder
compose-add-account = Hesap ekle
compose-to = Kime
compose-cc = Bilgi
compose-bcc = Gizli
compose-subject = Konu
compose-body-placeholder = İletinizi yazın…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Bilgi Gizli
compose-add-cc-bcc = Bilgi ve Gizli ekle
compose-hide-cc-bcc = Bilgi ve Gizli’yi gizle
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = Adres alanlarını göster
compose-hide-addresses = Adres alanlarını gizle
compose-moving-attachments = Ekler taşınıyor…

# The formatting toolbar (tooltips).
compose-format-bold = Kalın
compose-format-italic = İtalik
compose-format-underline = Altı çizili
compose-format-link = Bağlantı
compose-format-bullets = Madde işaretli liste
compose-format-numbers = Numaralı liste
compose-format-quote = Alıntı
compose-format-clear = Biçimlendirmeyi temizle

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Ayır
compose-dock = Görüşmenin altında
compose-open-window = Ayrı pencerede aç
compose-close = Kapat
compose-back-into-window = Pencereye geri al

# Attachments
compose-attach = Ekle
compose-attach-files = Dosya ekle
compose-preview-file = Önizle
compose-remove-file = Kaldır
compose-files-fold = Tek satır göster
compose-files-unfold = Tüm ekleri göster
compose-no-folders = Klasörler eklenemez. Önce sıkıştırın.
compose-too-large = Eklerin toplamı en fazla 25 MB olabilir.
compose-paste-picture-failed = Resim yapıştırılamadı.
compose-paste-file-failed = Kopyalanan bir dosya okunamadı.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Gönderiliyor…
compose-status-saving = Kaydediliyor…
compose-status-saved = Taslaklara kaydedildi
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = Yerel olarak kaydedildi
compose-status-sample = Örnek mod: hiçbir şey gönderilmez.
# The account it would be sent from is signed out.
compose-status-signed-out = Göndermek için yeniden oturum açın.
compose-status-drop = Eklemek için dosyaları buraya bırakın.
compose-discard-draft = Taslağı sil
compose-send-later = Daha sonra gönder
compose-send-later-tip = Nimbra çalışırken bu { -device } üzerinden gönderilir
compose-send = Gönder

# Asked when a composer with something written is closed.
compose-save-title = Bu taslak kaydedilsin mi?
compose-save-detail = Daha sonra bitirmek için Taslaklarda tutun veya yazdıklarınızı silin.
compose-discard = Sil
compose-cancel = Vazgeç
compose-save-draft = Taslağı kaydet

# Notices and errors
compose-draft-discarded = Taslak silindi
compose-draft-saved = Taslak kaydedildi
compose-desk-busy = Önce o penceredeki iletiyi bitirin, sonra bunu geri koyun.
compose-not-connected = Bu hesap henüz bağlı değil. Birazdan yeniden deneyin.
compose-sample-mode-drafts = Örnek mod: taslaklar kaydedilmez.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Taslak kaydedilmedi: { $error }
compose-not-deleted = Taslak silinmedi: { $error }
compose-from-not-changed = Kimden değiştirilmedi: ekler okunamadı ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = “{ $subject }” ilgilenmenizi bekliyor: { $error }
compose-still-saving = Bu taslak hâlâ kaydediliyor. Birazdan yeniden deneyin.
compose-draft-deleted-elsewhere = Bu taslak başka bir cihazdan silindi. Yeni bir taslak olarak kaydetmek için yazmaya devam edin.
compose-draft-gone-on-send = Gönderilmedi: bu taslak başka bir cihazdan gönderildi veya silindi. Yeni bir ileti olarak göndermek için yeniden gönderin.
compose-sent-elsewhere = Bu ileti başka bir cihazdan zaten gönderildi. Değişikliklerinizi yeni bir taslak olarak kaydetmek için yazmaya devam edin.
compose-forwarded-gone = İletilen ileti artık sunucuda değil, bu yüzden ekleri kaldırıldı. İletinizi ekler olmadan gönderin veya iletiyi şu an bulunduğu yerden yeniden iletin.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = İmzanın HTML’ini yapıştırın veya yazın
compose-editor-signature-tip = Bir imza seçin
compose-editor-quote-remove = Alıntıyı kaldır
compose-editor-signature-add = İmza ekle
compose-editor-signature-edited = Düzenlendi
compose-editor-quote-tip = Alıntılanan iletiyi göster
compose-editor-label = İleti
compose-editor-link-placeholder = Bir bağlantı yapıştırın veya yazın, sonra Return tuşuna basın
compose-smime-sign = Sertifikanızla imzala
compose-smime-signed = Sertifikanızla imzalandı
compose-smime-encrypt = Şifrele
compose-smime-encrypted = Alıcıları için şifrelendi
compose-smime-no-certificate = Bu iletinin imzalanması veya şifrelenmesi isteniyor, ancak bu hesabın bu { -device } üzerinde sertifikası yok. İkisini de kapatın ya da sertifikayı Ayarlar’da içe aktarın.
compose-smime-missing =
    { $count ->
        [one] { $addresses } için şifrelenemiyor: bu adres için henüz sertifika yok. Bu adresten gelen imzalı bir ileti sertifikayı getirir.
       *[other] { $addresses } için şifrelenemiyor: bu adresler için henüz sertifika yok. Her birinden gelen imzalı bir ileti birer sertifika getirir.
    }
compose-openpgp-sign = OpenPGP anahtarınızla imzala
compose-openpgp-signed = OpenPGP anahtarınızla imzalandı
compose-openpgp-attach-key = Açık anahtarımı ekle
compose-openpgp-key-attached = Açık anahtarınız eklendi
compose-openpgp-key-not-attached = Açık anahtarınız eklenemedi.
compose-openpgp-no-key = Bu iletinin imzalanması veya şifrelenmesi isteniyor, ancak bu hesabın bu { -device } üzerinde OpenPGP anahtarı yok. İkisini de kapatın ya da Ayarlar’da bir anahtar ekleyin.
compose-openpgp-missing =
    { $count ->
        [one] { $addresses } için şifrelenemiyor: bu adres için henüz OpenPGP anahtarı yok.
       *[other] { $addresses } için şifrelenemiyor: bu adresler için henüz OpenPGP anahtarı yok.
    }
compose-openpgp-find =
    { $count ->
        [one] Anahtarı bul
       *[other] Anahtarları bul
    }
compose-openpgp-finding =
    { $count ->
        [one] Anahtar aranıyor…
       *[other] Anahtarlar aranıyor…
    }
compose-openpgp-none-on-domain =
    { $count ->
        [one] Bu adresin kendi alan adı bir anahtar yayınlamıyor. keys.openpgp.org’da arayabilirsiniz; bu durumda o hizmet kimin anahtarını aradığınızı öğrenir.
       *[other] Bu adreslerin kendi alan adları anahtar yayınlamıyor. keys.openpgp.org’da arayabilirsiniz; bu durumda o hizmet kimlerin anahtarlarını aradığınızı öğrenir.
    }
compose-openpgp-none-on-server =
    { $count ->
        [one] keys.openpgp.org’da da bu adres için anahtar yok. Kişiden anahtarını size göndermesini isteyin ya da Şifrele’yi kapatın.
       *[other] keys.openpgp.org’da da bu adresler için anahtar yok. Kişilerden anahtarlarını size göndermelerini isteyin ya da Şifrele’yi kapatın.
    }
compose-openpgp-search-server = keys.openpgp.org’da ara
compose-openpgp-search-failed = Arama başarısız oldu: { $error }
compose-openpgp-found = Anahtarlar bulundu. Artık şifreli gönderebilirsiniz.
compose-format-undo = Geri al
compose-format-redo = Yinele
compose-format-font = Yazı tipi
compose-format-size = Boyut
compose-format-strikethrough = Üstü çizili
compose-format-color = Metin rengi
compose-format-align = Hizala
compose-format-outdent = Girintiyi azalt
compose-format-indent = Girintiyi artır
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Sabit genişlik
compose-font-wide = Geniş
compose-font-narrow = Dar
compose-size-small = Küçük
compose-size-normal = Normal
compose-size-large = Büyük
compose-size-huge = Çok büyük
compose-color-background = Arka plan rengi
compose-color-text = Metin rengi
compose-color-default = Varsayılan renk
compose-align-left = Sola hizala
compose-align-center = Ortala
compose-align-right = Sağa hizala
compose-editor-link-go = Bağlantıya git:
compose-editor-link-change = Değiştir
compose-editor-link-remove = Kaldır
compose-image-small = Küçük
compose-image-fit = En uygun
compose-image-original = Orijinal boyut
compose-image-full = Tam genişlik
compose-image-beside = Metnin yanında
compose-image-inline = Metin içinde
compose-image-alt = Alternatif metin
compose-image-alt-edit = Alternatif metni düzenle
compose-image-alt-placeholder = Resmi göremeyenler için açıklayın
compose-image-remove = Kaldır
compose-forgot-attachment = “{ $word }” yazdınız ama ek yok. Dosya eklemek mi istediniz?
compose-forgot-subject = Bu iletinin konusu yok.
compose-add-subject = Konu ekle
compose-send-anyway = Yine de gönder
compose-attachment-words = ekte, ek dosya, ekli, ekteki, ekledim, ekte bulabilirsiniz
compose-answer-reply = Yanıtla
compose-answer-reply-all = Tümünü yanıtla
compose-answer-forward = İlet
compose-answer-tip = Yanıtla, tümünü yanıtla veya ilet

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = İleti
compose-toolbar-a11y = Biçimlendirme
compose-remove-recipient-a11y = Kaldır: { $address }
compose-attachments-a11y = Ekler
compose-suggestions-a11y = Öneriler
compose-signature-a11y = İmza
compose-quoted-a11y = Alıntılanan ileti
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position } / { $count }
compose-suggestion-address-a11y = { $address }, { $position } / { $count }

compose-editor-quote-failed = Önizleme kullanılamıyor. Alıntı gönderilecek.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Şablonlar
compose-templates-search = Şablonlarda ara
compose-templates-none = Kayıtlı şablon yok
compose-templates-none-yet = Henüz şablon yok. Ayarlar › Yazma bölümündeki “Yeni şablon” ile ya da ileti yazarken “Şablon olarak kaydet” ile bir tane oluşturun.
compose-templates-save = Şablon olarak kaydet…
compose-templates-manage = Şablonları yönet…
compose-templates-save-title = Şablon olarak kaydet
compose-templates-save-detail = Konuyu ve iletiyi kaydeder. Alıcılar, ekler, imzanız ve alıntılanan metin dahil edilmez.
compose-templates-name = Şablon adı
# The name a template gets when none is typed.
compose-templates-untitled = Adsız
compose-templates-replace = Değiştir
compose-templates-do-save = Kaydet
compose-templates-replaces = Bu adda bir şablon zaten var. Değiştirilsin mi?
# Under the name field until a name already used is typed.
compose-templates-replace-how = Var olan bir şablonu değiştirmek için adını girin.
compose-templates-saved = “{ $name }” şablonu olarak kaydedildi
compose-templates-empty = Şablon olarak kaydetmek için iletiye bir şey yazın.
compose-templates-too-large = Şablon için çok büyük. Bir resmi çıkarıp yeniden deneyin.
compose-templates-full = En fazla { $n } şablonunuz olabilir. Ayarlar › Yazma bölümünden birini silin.
compose-templates-no-room = Şablonlar için yer kalmadı. Ayarlar › Yazma bölümünden birini silin.
compose-templates-taken = Bu ada sahip başka bir şablon var.
scam-reply-note = Bu iletiyi { $name } <{ $address }> gönderdi ama yanıtlar daha önce hiç yazmadığınız bir adrese gidiyor: { $reply }.
scam-reply-warned = Yanıtladığınız e-posta dolandırıcılık olabilir. Yanıtınız { $address } adresine değil, daha önce hiç yazmadığınız { $reply } adresine gider.
scam-reply-instead = Bunun yerine { $address } adresini yanıtla
