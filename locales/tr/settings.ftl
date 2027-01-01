# Settings › General

settings-language = Dil
settings-language-detail = Menüler, ayarlar ve bildirimler. Sistem, { -device } üzerinde ayarlı dili kullanır.
settings-language-system = Sistem

# The sections, in the sidebar and as each page's title.
settings-tab-general = Genel
settings-tab-accounts = Hesaplar
settings-tab-appearance = Görünüm
settings-tab-reading = Okuma
settings-tab-composing = Yazma
settings-tab-notifications = Bildirimler
settings-tab-privacy = Gizlilik ve Güvenlik
settings-tab-assistants = MCP asistanları
settings-tab-filters = Filtreler
settings-tab-shortcuts = Kısayollar
settings-tab-about = Hakkında
settings-tab-diagnostics = Tanılama
settings-sections-a11y = Ayar bölümleri

settings-cancel = Vazgeç

# Placeholders of Settings' fields: a new signature's name, the name mail goes out with
# (a sample person's name), an added address's name, and the search fields.
settings-signature-name-placeholder = Adsız
settings-address-name-placeholder = Ayşe Yılmaz
settings-template-recipients-placeholder = ad@example.com
settings-always-bcc-placeholder = arsiv@example.com
settings-alias-name-placeholder = Ad
settings-search = Ayarlarda ara
settings-shortcuts-search = Kısayollarda ara

# Settings search results.
settings-search-empty = Eşleşen ayar yok

# Settings › Diagnostics

settings-diagnostics-detail = Nimbra’nın durumunu gösteren ve yüklenmeyi bitirmeyen bir hesap gibi sorunlarda yardımcı olan bir rapor. Bu bilgisayarda oluşturulur ve siz gönderene veya kopyalayana kadar hiçbir yere gitmez. Adresler, parolalar ve oturum bilgileri gizlenir; postalarınızın hiçbiri raporda yer almaz.
settings-diagnostics-making = Rapor oluşturuluyor…
settings-diagnostics-email = Desteğe e-posta gönder
# { $address } is support's email address.
settings-diagnostics-emailed = Ana pencerede, rapor ekli olarak { $address } adresine bir ileti açık. Ne olduğunu ekleyip gönderin.
settings-diagnostics-copy = Kopyala
settings-diagnostics-copied = Kopyalandı. { $address } adresine bir iletiye veya GitHub’daki bir sorun bildirimine yapıştırın.
settings-diagnostics-log = Günlük dosyasını göster
settings-diagnostics-refresh = Yenile
# The page's explanation, and under it, beside a lock, what is never in the report
# (settings-diagnostics-detail, in two).
settings-diagnostics-intro = Nimbra’nın durumunu gösteren ve yüklenmeyi bitirmeyen bir hesap gibi sorunlarda yardımcı olan bir rapor. Bu bilgisayarda oluşturulur ve siz gönderene veya kopyalayana kadar hiçbir yere gitmez.
settings-diagnostics-private = Adresler, parolalar ve oturum bilgileri gizlenir; postalarınızın hiçbiri raporda yer almaz.
# The summary card: when the report was made, and the mailbox shown with its state.
settings-diagnostics-made = Rapor oluşturuldu
settings-diagnostics-mailbox = Gösterilen posta kutusu
settings-diagnostics-state-sample = Örnek posta
settings-diagnostics-state-signed-out = Oturum kapatıldı
settings-diagnostics-state-signing-in = Oturum açılıyor
settings-diagnostics-state-loading = Yükleniyor
settings-diagnostics-state-loaded = Yüklendi
settings-diagnostics-state-failed = Başarısız
# Under the mailbox's state while the first load waits on a server. { $n } is the count,
# for the plural; { $count } is the same count as shown.
settings-diagnostics-busy =
    { $n ->
        [one] Sunucu bekleniyor, 1 deneme
       *[other] Sunucu bekleniyor, { $count } deneme
    }
# The Accounts card: each account by its kind, "Shown" on the one shown, and how far its
# mail has come down to this computer.
settings-diagnostics-no-accounts = Henüz hesap yok
settings-diagnostics-shown = Gösteriliyor
settings-diagnostics-all-kept = Tümü tutuldu
settings-diagnostics-downloading = İndiriliyor
settings-diagnostics-paused = Duraklatıldı
settings-diagnostics-stopped = Durdu
settings-diagnostics-not-started = Başlamadı
# { $count } is the number of conversations kept, as shown ("2,841").
settings-diagnostics-conversations =
    { $n ->
        [one] { $count } görüşme
       *[other] { $count } görüşme
    }
# After the conversations: { $month } is the oldest month kept ("December 2025").
settings-diagnostics-back-to = en eski: { $month }
# In amber under an account. { $why } is why its download last stopped.
settings-diagnostics-error = Son hata: { $why }
# Then what waits to go out, its parts after it ("Waiting to go out · 3 changes").
settings-diagnostics-waiting = Gönderilmeyi bekliyor
settings-diagnostics-changes =
    { $n ->
        [one] { $count } değişiklik
       *[other] { $count } değişiklik
    }
settings-diagnostics-stuck =
    { $n ->
        [one] Bir kez durdu
       *[other] Art arda { $count } kez durdu
    }
# { $said } is what the app's log said of the last try, as it was written.
settings-diagnostics-last-try = Son deneme: { $said }
# The log's last lines, folded under its title with how many there are.
settings-diagnostics-log-title = Günlük
settings-diagnostics-lines =
    { $n ->
        [one] { $count } satır
       *[other] { $count } satır
    }
settings-diagnostics-no-log = Bu sistemde günlük yok.
settings-diagnostics-log-empty = Günlük boş.
# In the log's title: each line wrapped, rather than on one line scrolling sideways.
settings-diagnostics-wrap = Satırları kaydır
# Clear log, in the log's title, and the question it asks first.
settings-diagnostics-clear = Günlüğü temizle
settings-diagnostics-clear-title = Günlük temizlensin mi?
settings-diagnostics-clear-detail = Nimbra’nın bu bilgisayardaki günlüğü boşaltılır ve yeni satırlar bundan sonra başlar. Bu işlem geri alınamaz.
settings-diagnostics-clear-confirm = Temizle
settings-diagnostics-clear-failed = Günlük temizlenemedi.

settings-screener = Gatekeeper
settings-screener-what = Tanımadığınız birinden gelen ilk posta, siz göndereni kabul edene veya engelleyene kadar Gatekeeper’da bekler. Gelen kutusunda görünmez ve bildirim göndermez. Diğer posta uygulamaları onu göstermeye devam eder.

# Settings › Privacy & Security › Blocked senders

settings-blocked = Engellenen gönderenler
settings-blocked-what = Postaları doğrudan Engellenenler etiketine gider, okundu olarak işaretlenir ve hiç bildirim göndermez.
settings-blocked-how = Birini engellemek için iletisini açın ve o iletinin ⋯ menüsünden Engelle’yi seçin.
settings-blocked-none = Engellenen kimse yok
settings-blocked-unblock = Engeli kaldır
# Beside "Blocked senders" when no one is blocked (else the number).
settings-blocked-count-none = Yok

# A notice when the system refused to make Nimbra the default mail app.
settings-mail-app-not-made =
    { $os ->
        [macos] macOS, Nimbra’yı varsayılan posta uygulaması yapmadı. Birazdan yeniden deneyin.
        [windows] Windows, Nimbra’yı varsayılan posta uygulaması yapmadı. Birazdan yeniden deneyin.
       *[linux] Sisteminiz, Nimbra’yı varsayılan posta uygulaması yapmadı. Birazdan yeniden deneyin.
    }

# The dialog before removing an account.
settings-sign-out = Oturumu kapat
# { $email } is the account's address.
settings-sign-out-title = { $email } hesabının oturumu kapatılsın mı?
settings-sign-out-detail = Nimbra bu hesabın oturumunu kapatır ve postalarını ve onlara eklediğiniz notları bu { -device } üzerinden siler. Sunucudaki postaları ve diğer hesaplarınız olduğu gibi kalır.
# Under it, when the account still has something waiting; { $n } is how many.
settings-sign-out-unsent = { $n } ileti henüz gönderilmedi. Oturumu kapatınca silinir.
settings-sign-out-changes = { $n } değişiklik henüz sunucuya ulaşmadı. Oturumu kapatınca kaybolur.
settings-sign-out-scheduled = { $n } planlanmış ileti gönderilmeyecek. Taslaklarda kalır.
# The switch beside each account in Settings › Accounts: off, Nimbra stops checking the
# account and leaves it out of the main window, keeping its sign-in and mail.
settings-account-turn-off = Hesabı devre dışı bırak
settings-account-turn-on = Hesabı etkinleştir
# The switch's tip when the account is the only one on.
settings-account-last-on = En az bir hesap etkin kalır

# Settings › General

settings-login = Girişte Nimbra’yı aç
settings-check-every = Yeni postaları denetle
# The choices of how often to check: "10 s", "1 min".
settings-seconds = { $n } sn
settings-minutes = { $n } dk
settings-save-to = Ekleri şuraya kaydet
settings-save-downloads = İndirilenler
# The choice that picks a folder (before one is picked).
settings-save-other = Diğer…
settings-save-ask = Her seferinde sor
# The button of the system's folder picker.
settings-save-choose = Seç
# { $folder } is the folder's name.
settings-save-ask-detail = Her dosya için sorar; { $folder } klasöründen başlar.
# Nimbra's icon in the tray (the menu bar on a Mac), and closing the window leaving it running.
settings-tray =
    { $os ->
        [macos] Nimbra’yı menü çubuğunda göster
       *[other] Nimbra’yı bildirim alanında tut
    }
settings-tray-detail =
    { $os ->
        [macos] Menü çubuğundaki simgesinden Nimbra’yı açın, yeni postaları denetleyin veya Nimbra’dan çıkın.
       *[other] Pencereyi kapattığınızda Nimbra bildirim alanında çalışmaya devam eder, yeni postaları denetler ve sizi bilgilendirir. Simgenin menüsünden çıkabilirsiniz.
    }
# Linux, on a desktop with no tray (GNOME without an extension): in place of the two above.
settings-tray-none = Nimbra’yı arka planda çalışır durumda tut
settings-tray-none-detail = Pencereyi kapattığınızda Nimbra çalışmaya devam eder, yeni postaları denetler ve sizi bilgilendirir. Pencereyi geri getirmek için Nimbra’yı yeniden açın, çıkmak için pencerede { -mod }Q tuşlarına basın.
settings-auto-update = Otomatik olarak güncelle
# What the update check does: where it looks differs (the Mac's feed is on nimbra.me,
# Windows' on Nimbra's GitHub releases, Linux's package source).
settings-auto-update-detail =
    { $os ->
        [macos] Birkaç saatte bir nimbra.me’de yeni sürüm olup olmadığını denetler, arka planda indirir ve yeniden başlatmanızı ister. Denetim, istek dışında hiçbir şey göndermez.
        [windows] Birkaç saatte bir GitHub’daki Nimbra sürümlerinde yeni sürüm olup olmadığını denetler, arka planda indirir ve yeniden başlatmanızı ister. Denetim, istek dışında hiçbir şey göndermez.
       *[linux] Birkaç saatte bir nimbra.me’de yeni sürüm olup olmadığını denetler ve sunar. Sisteminiz onu Nimbra’nın paket kaynağından yükler, ardından siz yeniden başlatırsınız. Denetim, istek dışında hiçbir şey göndermez.
    }
settings-auto-update-detail-github = Birkaç saatte bir GitHub’daki Nimbra sürümlerinde yeni sürüm olup olmadığını denetler, arka planda indirir ve yeniden başlatmanızı ister. Denetim, istek dışında hiçbir şey göndermez.
settings-mail-app = Varsayılan posta uygulaması
settings-mail-app-make-default = Varsayılan yap
settings-mail-app-windows = Windows Ayarlar’ı açar; orada e-posta için Nimbra’yı seçin.

# Settings › Accounts

settings-account-add = Hesap ekle
settings-no-account = Henüz hesap yok
settings-drag-to-reorder = Yeniden sıralamak için sürükleyin
# Tooltips of an account's photo.
settings-account-choose-picture = Resim seç
settings-account-remove-picture = Resmi kaldır
settings-account-sign-in-again = Yeniden oturum aç
settings-account-sign-in-again-tip = Yeni bir parola veya API anahtarıyla oturum açın
# A Fastmail account's button, for a new API token.
settings-account-new-token = Yeni belirteç
settings-account-new-token-tip = Yeni bir API belirteciyle oturum açın
settings-account-photo-sign-in-tip = Microsoft fotoğrafınızı göstermek için
settings-account-photo-microsoft = Microsoft fotoğrafınızı gösterin
settings-account-photo-microsoft-detail = Microsoft’un paylaşması için yukarıdaki Yeniden oturum aç’a tıklayın. O zamana kadar kendi resminizi seçebilirsiniz.
settings-account-photo-google = Google fotoğrafınızı gösterin
settings-account-photo-google-detail = Tarayıcınızda, bu hesapla bir kez temel profilinize izin verin.
settings-account-photo-allow = İzin ver
settings-account-photo-letter = Fotoğrafınız yerine bir harf mi?
settings-account-photo-letter-detail = Google her uygulamaya bu resmi verir. Kendi fotoğrafınız için Nimbra’nın Google Cloud projesinde People API’nin açık olması gerekir.
settings-account-photo-check-again = Yeniden kontrol et
settings-account-photo-none = Google’da bu hesap için fotoğraf yok
settings-account-photo-none-detail = Bir fotoğraf ayarladıysanız Workspace yöneticiniz onu uygulamalardan saklıyor olabilir.

# Settings › Appearance

settings-theme = Tema
settings-theme-system = Sistem
settings-theme-light = Açık
settings-theme-dark = Koyu
settings-colors = Renkler
# The sets of colours' names.
settings-colors-nimbra = Nimbra
settings-colors-mono = Mono
settings-colors-one = One
settings-colors-nord = Nord
settings-colors-jetbrains = JetBrains
settings-colors-meridian = Meridian
settings-colors-catppuccin = Catppuccin
settings-colors-tokyonight = Tokyo Night
settings-colors-gruvbox = Gruvbox
settings-colors-rosepine = Rosé Pine
settings-colors-custom = Özel
settings-theme-json = JSON olarak tema
settings-theme-json-detail = Paylaşmak için bu renkleri kopyalayın veya paylaşılan bir temayı yapıştırın.
settings-theme-json-copied = Kopyalandı. Paylaşmak için istediğiniz yere yapıştırın.
settings-theme-json-pasted = Yapıştırdığınız tema artık özel renkleriniz
settings-theme-json-pasted-name = “{ $name }” artık özel renkleriniz
settings-theme-json-none = Panoda tema yok. JSON’unu kopyalayıp buraya yapıştırın.
settings-theme-json-bad-color = { $field } değeri “{ $value }”, #6e5cf6 gibi bir renk değil
settings-community-themes = Topluluk temaları
settings-community-themes-detail = Tarayıcınızda bir galeri: orada bir tema kopyalayın, sonra buraya yapıştırın.
settings-community-themes-open = Göz at
settings-custom-start = Başlangıç
settings-custom-start-detail = Bir setin açık ve koyu renklerini kopyalar, oradan değiştirirsiniz
settings-custom-start-pick = Seç…
settings-custom-editing = Düzenlenen
settings-custom-editing-detail = Açık ve koyu temaların her birinin kendi renkleri vardır
settings-custom-background = Arka plan
settings-custom-text = Metin
settings-custom-sidebar = Kenar çubuğu
settings-custom-sidebar-text = Kenar çubuğu metni
settings-custom-icons = Kenar çubuğu simgeleri
settings-custom-icons-detail = Klasörler ve etiketler her biri kendi renginde ya da hepsi kenar çubuğu metninin renginde
settings-custom-icons-color = Çok renkli
settings-custom-icons-plain = Tek renk
settings-custom-accent = Vurgu
settings-custom-gradient-end = Geçiş sonu
settings-custom-alert = Silme ve uyarılar
settings-custom-star = Yıldızlar ve anımsatıcılar
settings-custom-done = Bitti
settings-custom-hex-detail = Bir hex rengi veya bunlardan biri
settings-custom-low-contrast = Bazı metinler arka planında zor okunabilir
settings-custom-send = Gönder
settings-interface-size = Arayüz boyutu
settings-interface-size-detail = Nimbra pencerelerindeki her şey ({ -alt }{ -mod }+ ve { -alt }{ -mod }−)
settings-follow-text-size = Sistemin metin boyutunu izle
settings-follow-text-size-detail = Arayüz boyutu, sistemin erişilebilirlik ayarlarında seçilen metin boyutuyla birlikte büyür
settings-text-size = Posta metin boyutu
# { $size } is the size's name, in lowercase ("default").
settings-text-size-detail = E-postalarınızın metni: { $size } ({ -mod }+ ve { -mod }−)
settings-contrast = Kontrast
settings-contrast-detail = Artırılmış, metni ve kenarları daha belirgin çizer. Sistem, sistemin erişilebilirlik ayarlarını izler.
settings-contrast-system = Sistem
settings-contrast-increased = Artırılmış
settings-scrollbars = Kaydırma çubuklarını göster
settings-scrollbars-detail = Kayan her listenin ve e-postanın yanında, nerede olduğunuzu gösteren ve sürüklenebilen bir çubuk.
settings-app-icon = Uygulama Simgesi
settings-inbox-type = Gelen Kutusu Türü
settings-inbox-categories-off = Kapalı
settings-inbox-categories-categories = Kategoriler
settings-inbox-categories-important-other = Önemli ve diğer
settings-inbox-default = Varsayılan
settings-inbox-starred-first = Önce yıldızlılar
settings-reading-pane = Okuma Bölmesi
settings-pane-right = Listenin sağında
settings-pane-below = Listenin altında
settings-pane-no-split = Bölme yok
settings-density = Yoğunluk
settings-density-default = Varsayılan
settings-density-comfortable = Rahat
settings-density-compact = Sıkı
settings-separation = İletiler arasında
settings-separation-none = Hiçbiri
settings-separation-lines = Çizgiler
settings-separation-stripes = Şeritler
settings-subject-own-line = Konu ayrı satırda
settings-subject-own-line-detail = İleti listesinde e-postanın başı konunun altında görünür.
settings-two-line-preview = İki satırda önizleme
settings-two-line-preview-detail = Konunun altında e-postanın başı, tek satırın yüksekliğinde iki satır kaplar.
settings-unread-stand-out = Okunmamış postaları öne çıkar
settings-unread-stand-out-detail = Okunmamış postalar kalın, okunanlar daha sakin.
settings-account-colors = Hesap renkleri
settings-account-colors-detail = Tüm gelen kutuları gibi birden çok hesabın listesinde, her e-postanın solundaki ince bir çubuk hesabının rengini gösterir. Kenar çubuğunda hesabın resmini aynı renkte bir halka çevreler: rengi değiştirmek için orada hesaba sağ tıklayın.
settings-inbox-zero = Gelen kutusu sıfır
# What Inbox Zero shows: the sun or the moon as the clock puts them, or the old big headline.
settings-inbox-zero-daylight = Güneş ve ay
settings-inbox-zero-classic = Klasik
settings-row-buttons = Bir görüşmedeki düğmeler, en fazla dört
settings-worded-buttons = Araç çubuğu düğmelerinde yazı
settings-worded-buttons-detail = Yer olduğunda; Yanıtla, Tümünü yanıtla ve İlet de aralarında olur.
settings-column-titles = Sütun başlıkları
settings-column-titles-detail = Listenin üstünde Gönderen, Konu ve Alındı.
settings-checkboxes = Onay kutularını her zaman göster
settings-checkboxes-detail = Yalnızca imlecin altında değil, gönderenlerin resimlerinin yerinde.
settings-mailbox-names = Posta kutusu adları
settings-mailbox-names-detail = Gönderilenler, Bitenler, Spam ve Çöp Kutusu kutularının adları. Sunucuda hiçbir şey değişmez.
# The mark on an email to come back to: a star, or a flag as in Apple Mail and Outlook.
settings-mark = Yıldız ya da bayrak
settings-mark-detail = Geri dönmek için işaretlediğiniz bir e-postanın nasıl gösterileceği. Diğer posta uygulamalarında ikisi aynı işarettir.
settings-mark-star = Yıldız
settings-mark-flag = Bayrak
settings-row-button-done = Bitti olarak işaretle
settings-row-button-snooze = Ertele
settings-row-button-remind = Yanıt gelmezse anımsat
settings-row-button-read = Okundu veya okunmadı olarak işaretle
settings-row-button-star = Yıldızla
settings-row-button-trash = Çöp kutusuna taşı
settings-row-button-spam = Spam bildir
settings-newest-first = Önce en yeni ileti
settings-newest-first-detail = Görüşmeler en son ileti en üstte olacak şekilde açılır.
settings-conversations = İletileri görüşmeler halinde grupla
settings-conversations-detail = Yanıtlar tek bir satırda bir arada durur. Kapalıyken liste her e-postayı ayrı gösterir.
settings-group-by-sender = Postaları gönderene göre grupla
settings-group-by-sender-detail = Tek bir kişi veya hizmetle yapılan görüşmeler tek satırda görünür.
# Settings › Appearance: layouts to start from. { $preset } is one's name: Nimbra, Gmail,
# Apple Mail or Outlook.
settings-presets = Hazır düzenler
settings-presets-detail = Başlangıç için bir düzen. Okuma bölmesini, listeyi, araç çubuğunu ve posta kutusu adlarını; ayrıca görüşmeleri, iletilerin sırasını ve yeni iletinin nerede açılacağını ayarlar. Sonra her birini değiştirebilirsiniz.
settings-presets-changed =
    { $n ->
        [one] { $preset } düzeninden bir ayar değişti
       *[other] { $preset } düzeninden { $n } ayar değişti
    }
# The dialog before a preset replaces settings changed by hand.
settings-presets-title = { $preset } düzeni kullanılsın mı?
settings-presets-confirm = { $preset } düzenini kullan
settings-presets-asks =
    { $n ->
        [one] Değiştirdiğiniz tek düzen ayarının yerini alır.
       *[other] Değiştirdiğiniz { $n } düzen ayarının yerini alır.
    }
settings-deduplicate-mail = Yinelenen e-postaları birleştir
settings-deduplicate-mail-detail = Aynı e-posta birden fazla hesabınıza geldiğinde Tüm gelen kutularında tek satır olarak gösterilir ve yalnızca bir kez bildirim alırsınız. Onunla yaptıklarınız tüm kopyalara uygulanır.
settings-pictures = Profil Resimleri

# The mail text size's names, in Settings and over each message.
settings-text-size-small = Küçük
settings-text-size-default = Varsayılan
settings-text-size-medium = Orta
settings-text-size-large = Büyük
settings-text-size-extra-large = Çok büyük
settings-text-size-huge = Kocaman
settings-text-size-largest = En büyük
# The popover's line and a notice: { $size } is the size's name ("Large text size").
settings-text-size-named = { $size } metin boyutu
settings-text-size-back-to-default = Varsayılana dön

# The app icons' names (Settings › Appearance › App Icon).
settings-app-icon-nimbra = Otomatik
settings-app-icon-nimbra-light = Nimbra açık
settings-app-icon-nimbra-dark = Nimbra koyu
settings-app-icon-daybreak = Şafak
settings-app-icon-borealis = Kutup Işığı
settings-app-icon-ember = Kor
settings-app-icon-tide = Gelgit
settings-app-icon-graphite = Grafit
settings-app-icon-paper = Kâğıt
settings-app-icon-full-moon = Dolunay
settings-app-icon-synthwave = Synthwave
settings-app-icon-sakura = Sakura
settings-app-icon-spectrum = Tayf
settings-app-icon-luxe = Lüks
settings-app-icon-blue-moon = Mavi ay
settings-app-icon-lunar-tide = Ay gelgiti
settings-app-icon-starlight = Yıldız ışığı
settings-app-icon-detail = Nimbra kapalıyken de { -dock } üzerinde gösterilir.

# Settings › Privacy & Security › Contacts and Profile Pictures

settings-contacts = Kişiler
settings-apple-contacts = Apple Kişiler
# The buttons under what went wrong with Apple Contacts.
settings-contacts-try-again = Yeniden Dene
settings-contacts-allow = Erişime İzin Ver
settings-contacts-open-settings = Sistem Ayarları’nı Aç
settings-encrypted-dns = Şifreli DNS
settings-encrypted-dns-detail = Resim aramaları HTTPS üzerinden 1.1.1.1’e gider.

# Settings › Reading

settings-mark-read = Okundu olarak işaretle
settings-mark-read-opened = Açıldığında
settings-mark-read-after =
    { $n ->
        [one] { $n } saniye sonra
       *[other] { $n } saniye sonra
    }
settings-mark-read-manually = Elle
settings-keep-read = Okunan postaları Okunmamış’ta tut
settings-keep-read-detail = Okunmamış’ta açtığınız bir görüşme, listeden ayrılıp geri dönene kadar listede kalır.
settings-space-next-unread = Boşluk tuşu sonraki okunmamışı açar
settings-space-next-unread-detail = Bir iletinin sonunda boşluk tuşu sonraki okunmamış görüşmeye geçer.
# Where in the message list a message lands: top, middle or bottom.
settings-landing = Sonraki iletiyi göster
settings-landing-detail = ↓ veya J tamamı görünmeyen bir iletiye geçtiğinde.
settings-landing-top = Üstte
settings-landing-middle = Ortada
settings-landing-bottom = Altta
settings-attachments = Ekleri göster
settings-attachments-below = Mesajın altında
settings-attachments-above = Mesajın üstünde
settings-file-pictures = Eklerin küçük resimlerini göster
settings-file-pictures-detail = Resimler, toplam 5 MB’a kadar eki olan bir mesajı açtığınızda indirilir. Spam’de asla.
settings-file-pictures-detail-pdf = Resimler ve PDF’ler, toplam 5 MB’a kadar eki olan bir mesajı açtığınızda indirilir. Spam’de asla.
settings-original = Özgün biçimi göster
settings-original-detail = Tek bir iletide geçiş yapmak için ⇧V tuşuna basın.
settings-renderer = E-posta görüntüleyici
settings-renderer-detail = Blitz, e-postaları Rust ile doğrudan Nimbra’nın içinde çizer. Yenidir: bazı e-postalar yanlış görünebilir.
settings-renderer-no-webkit = WebKit bu bilgisayarda çalışamıyor, bu yüzden e-postaları Blitz çiziyor.
settings-editor = İleti düzenleyici
settings-editor-detail = Nimbra’nın kendi düzenleyicisi yenidir. Bundan sonra açılan iletilerde geçerlidir; eksiksiz koruyamadığı ileti WebKit’inkinde açılır.
settings-editor-no-webkit = WebKit bu bilgisayarda çalışamıyor, bu yüzden iletiler Nimbra’nın kendi düzenleyicisinde yazılıyor.
settings-editor-forced = NIMBRA_EDITOR bu çalıştırma için { $editor } düzenleyicisini belirliyor; buradaki seçim, onsuz ilk başlatmadan itibaren geçerli olur.
settings-renderer-forced = NIMBRA_HTML bu çalıştırmada e-postaları { $engine } motoruna çizdiriyor; buradaki seçim, onsuz ilk başlatmadan itibaren geçerli olur.
settings-images = Uzak resimleri yükle
settings-images-detail = Resimler, postalarını açtığınızı gönderenlere bildirebilir.
settings-images-from = Resimleri her zaman yükle
settings-images-from-what = Resimler kapalı olsa bile, e-posta onlardan geldiğini kanıtladığında uzak resimleri yüklenir.
settings-images-from-how = Gönderen veya alan adı eklemek için e-postalarından birinde “Resimleri yükle” altındaki “Her zaman” seçeneğini seçin.
settings-images-from-none = Henüz kimse yok
settings-images-from-remove = Kaldır
settings-reader-images = Okuyucu görünümünde resimleri göster
settings-reader-images-detail = Sade okuma için kapatın. Bir e-postanın resimlerini yine de gösterebilirsiniz.
settings-dark-emails = Koyu temada e-postaları koyulaştır
settings-dark-emails-detail = Resimler renklerini korur.

# Settings › Composing

settings-undo-send = Göndermeyi geri al
settings-undo-send-off = Kapalı
settings-quote = Yanıtlara orijinali ekle
settings-done-after-answer = Yanıtladıktan veya ilettikten sonra bitti olarak işaretle
settings-done-after-answer-detail = Gönderildikten sonra görüşme, Bitti’de olduğu gibi gelen kutusundan çıkar.
settings-send-from = Yeni iletileri şu adresten gönder
settings-send-from-detail = Tüm gelen kutularında ve diğer uygulamalardan gelen bağlantılarda kullanılır. Tek bir hesapta, o hesabın kendi adresi kullanılır.

# Settings › Composing › Addresses

settings-addresses = Adresler
settings-addresses-no-account = Diğer adreslerinden göndermek için bir hesap ekleyin.
settings-addresses-account = Hesap
settings-addresses-account-gmail = Bu hesabın gönderebildiği adresler, Gmail’in listelediği şekliyle.
settings-addresses-account-jmap = Bu hesabın gönderebildiği adresler, sunucusunun listelediği şekliyle ve sizin eklediklerinizle.
settings-addresses-account-other = Bu hesabın gönderdiği diğer adresler. Yanıt, iletinin gönderildiği adresten gider.
settings-addresses-name = Adınız
settings-addresses-name-detail = Bu adresten giden postalar bu adla gider, “Ayşe Yılmaz <ayse@yilmaz.com>” gibi. Yalnızca adresi göndermek için boş bırakın.
settings-always-bcc = Her zaman gizli
settings-always-bcc-detail = Bu hesabın gönderdiği her ileti, yanıtlar ve iletmeler de, bu adreslere gizli olarak gider. Adresleri virgülle ayırın. Bir iletiden Gizli alanında çıkarabilirsiniz.
# { $address } is where replies go.
settings-addresses-reply-to = Yanıtlar şu adrese gider: { $address }
# A pill beside an address that Gmail lists.
settings-addresses-from-gmail = Gmail’den
# A pill: { $server } is the SMTP server Gmail sends the address's mail through.
settings-addresses-via = { $server } üzerinden
# A pill: { $server } is the provider's name ("Fastmail").
settings-addresses-from-server = Kaynak: { $server }
settings-addresses-gmail-default = Gmail’deki gibi yeni iletiler bu adresle başlar.
settings-addresses-default = Varsayılan
settings-addresses-make-default = Varsayılan yap
settings-addresses-default-detail = Bu hesapta ve Tüm gelen kutularında yeni iletiler bu adresle başlar.
settings-addresses-remove = Adresi kaldır
settings-addresses-unaligned = Gmail bunu kendi sunucularından gönderir; bu yüzden bazı alıcılar spam sayabilir. Gmail’de kendi SMTP sunucusu üzerinden gönderin veya Gmail’i alan adının SPF ve DKIM kayıtlarına ekleyin.
settings-addresses-add-gmail = Adres ekle
settings-addresses-add-gmail-detail = Gmail önce adresin size ait olduğunu doğrular. Hazır olduğunda Nimbra onu alır.
settings-addresses-open-gmail = Gmail ayarlarını aç
settings-addresses-add = Ekle
# Under the card of addresses.
settings-addresses-caption-gmail = Bunlar Gmail’deki Postayı farklı gönder bölümünden gelir ve onunla eşit kalır. Gmail bir adresten ancak orada onaylandıktan sonra gönderir.
settings-addresses-caption-jmap = Önce adresi sağlayıcınızın ayarlarında bir kimlik olarak ekleyin. Hazır olduğunda Nimbra onu alır; yazılan bir adresten yalnızca bir kimlik onu kapsıyorsa gönderir.
settings-addresses-caption-other = Önce adresi posta sağlayıcınızda ayarlayın. Nimbra bu adresten bu hesabın sunucusu üzerinden gönderir; adresi tanımayan bir sunucu iletiyi reddedebilir veya kendi adresinizden gönderebilir.
# Why an address typed in could not be added.
settings-addresses-not-an-address = Bu bir e-posta adresi değil.
settings-addresses-own-address = Bu, hesabın kendi adresi.
settings-addresses-already-there = Bu adres zaten var.

# Settings › Composing › Signatures

settings-signatures = İmzalar
settings-signatures-by-address = Adrese göre imzalar
settings-signature-gmail-own = Gmail’de bu adres için bir imza var. Hesabın varsayılanı olarak kullanın.
settings-signature-use-gmail = Gmail’inkini kullan
settings-signature-use-gmail-tip = Gmail’in bu adres için tuttuğu imzayı ekler
settings-signature-account-default = Hesap varsayılanı
settings-signature-none = İmza yok
settings-signatures-no-account = İmza vermek için bir hesap ekleyin.
settings-signatures-account = Her hesabın kendi imzaları ve tümüyle paylaşılanlar vardır.
# A notice: { $n } is how many signatures an account can have.
settings-signature-limit = Bir hesabın en fazla { $n } imzası olabilir.
settings-signature-new = Yeni imza
settings-signature-sent-with = Nimbra ile gönderildi
# Beside the default signature, and its badge.
settings-signature-default = Varsayılan
settings-signature-make-default = Varsayılan yap
settings-signature-none-detail-empty = Bu hesaptan giden iletilerde imza yok. Yeni imza ile bir tane oluşturun.
settings-signature-none-detail = Bu hesaptan giden iletiler imzasız başlar. İstediğinizde düzenleyicide bir imza seçin.
settings-signature-shared = Her hesapta kullan
settings-signature-shared-detail = Tüm hesaplarınızda aynı imza. Burada yapılan değişiklik hepsinde görünür.
# Over the signature's name field (shown in capitals).
settings-signature-name = Ad
settings-signature-delete = İmzayı sil
# The editor's three forms.
settings-signature-text = Metin
settings-signature-html = HTML
settings-signature-preview = Önizleme
settings-signature-mode-a11y = İmza biçimi
settings-signature-text-hint = İleti gibi biçimlendirilir: { -mod }B, { -mod }I, { -mod }U ve bağlantılar için { -mod }K.
settings-signature-html-hint = Kaydedilirken betikler, formlar ve güvenli olmayan bağlantılar çıkarılır.
settings-signature-preview-hint = Resimler bu { -device } üzerinde tutulur.
settings-signature-image-private = Bir resim yüklenemedi: adresi özel bir ağda. Dosyadan eklemek için “Resim ekle…” seçeneğini kullanın.
settings-signature-image-failed = Bir resim yüklenemedi. Adresini kontrol edin veya “Resimleri yenile” ile yeniden deneyin.
settings-signature-refresh-images = Resimleri yenile
settings-signature-ai-tip = Yazma yardımıyla oluştur
settings-signature-ai-placeholder = İmzanızı anlatın: ad, unvan, telefon, bağlantılar…
settings-signature-ai-change = Bir değişiklik isteyin: daha küçük, bir bağlantı, iki sütun…
settings-signature-ai-hint = Neler olması gerektiğini söyleyin: adınız, unvanınız, şirketiniz, telefonunuz, web siteniz ve renkler. Logo için https:// adresini verin. Her yanıt imzanın yerini alır, Geri al da öncekini geri getirir.
settings-signature-ai-go = Oluştur
settings-signature-ai-stop = Durdur
settings-signature-ai-writing = İmzanız yazılıyor…
settings-signature-ai-notice = Bu, istediğinizi ve mevcut imzanızı { $provider } hizmetine, onun koşullarıyla gönderir. Yalnızca bir kez sorulur.
settings-signature-ai-undo = Geri al
settings-signature-ai-undo-tip = Yazma yardımı değiştirmeden önceki imzaya dön
settings-signature-html-only = Bu imzada metin düzenleyicinin koruyamayacağı HTML var. HTML olarak düzenleyin.
settings-signature-edit-html = HTML olarak düzenle
settings-signature-empty = Bu imza boş.
settings-signature-placeholder = İmzanızı yazın…
# The signature's picture (a logo), in rows under its editor. It is sent inside each
# message, not as an attachment.
settings-signature-picture = Resim
settings-signature-picture-detail = Bir logo veya fotoğraf: PNG, JPEG, GIF ya da WebP. Ek olarak değil, her iletinin içinde gönderilir. İmlecin olduğu yere eklenir: taşımak için sürükleyin, boyutunu değiştirmek için tıklayın.
settings-signature-picture-add = Resim ekle…
# On the button while the chosen file is being prepared.
settings-signature-picture-adding = Ekleniyor…
# The Open dialog's button.
settings-signature-picture-prompt = Seç
# Why the file chosen could not be the picture.
settings-signature-picture-unreadable = Dosya okunamadı.
settings-signature-picture-too-large = Bu dosya 10 MB’tan büyük. Daha küçük bir dosya seçin.
settings-signature-picture-not-picture = Nimbra bu dosyayı kullanamıyor. PNG, JPEG, GIF veya WebP biçiminde bir resim seçin.
settings-signature-picture-too-detailed = Bu resim bir imza için fazla ayrıntılı. En iyisi daha sade bir logo.
settings-signature-picture-not-saved = Resim bu { -device } üzerine kaydedilemedi.

# The dialog before deleting a signature. { $name } is its name.
settings-signature-delete-title = “{ $name }” silinsin mi?
settings-signature-delete-shared = Paylaşılan bir imza olduğu için tüm hesaplardan kalkar. Gönderilmiş iletiler ve taslaklar onu olduğu gibi korur.
settings-signature-delete-detail = Yeni iletiler artık bunu kullanamaz. Gönderilmiş iletiler ve taslaklar onu olduğu gibi korur.
settings-signature-delete-confirm = Sil

# Settings › Shortcuts
# { $preset } is a set of keys to start from, named after an app: Nimbra, Gmail, Apple
# Mail or Outlook.

settings-shortcuts-keys-like = Tuş düzeni
# Under "Keys like": how many shortcuts were changed from the preset's.
settings-shortcuts-changed-from =
    { $n ->
        [one] { $preset } düzeninden bir değişiklik
       *[other] { $preset } düzeninden { $n } değişiklik
    }
# The dialog before putting every shortcut back.
settings-shortcuts-reset-title = Tüm kısayollar sıfırlansın mı?
settings-shortcuts-reset-confirm = Sıfırla
settings-shortcuts-reset-own =
    { $n ->
        [one] Değiştirdiğiniz tek kısayol kendi tuşlarına döner.
       *[other] Değiştirdiğiniz { $n } kısayol kendi tuşlarına döner.
    }
settings-shortcuts-reset-to =
    { $n ->
        [one] Değiştirdiğiniz tek kısayol { $preset } düzeninin tuşlarına döner.
       *[other] Değiştirdiğiniz { $n } kısayol { $preset } düzeninin tuşlarına döner.
    }
# The dialog before taking another preset's keys over keys changed by hand.
settings-shortcuts-preset-title = { $preset } kısayolları kullanılsın mı?
settings-shortcuts-preset-confirm = { $preset } düzenini kullan
settings-shortcuts-preset-detail =
    { $n ->
        [one] Değiştirdiğiniz tek kısayol da { $preset } düzeninin tuşlarını alır.
       *[other] Değiştirdiğiniz { $n } kısayol da { $preset } düzeninin tuşlarını alır.
    }

# Settings › Notifications

settings-notify = Yeni postalar için bildirim gönder
settings-mute-new-mail = Yeni e-posta bildirimlerini sessize al
settings-mute-spaces = Alanları sessize al
# Under a switch the system's settings keep from working.
settings-notifications-blocked = { -notification-settings } bölümünde Nimbra için kapalı.
# Setup in the macOS Notifications pane. Allow Notifications is the system switch.
settings-notification-send-test = Test gönder
settings-notification-testing = Sistem bekleniyor…
settings-notification-failed = Bildirim gönderilemedi. Sistem ayarlarınızı denetleyin.
settings-guide-ask = Yeni posta bildirimlerine izin ver
settings-guide-ask-detail = { -device }, Nimbra’nın size bildirim gönderip gönderemeyeceğini soracak.
settings-guide-allow = İzin iste
settings-guide-prompt = İzin bekleniyor
settings-guide-prompt-detail = { -os } isteğinde “İzin Ver”i seçin.
settings-guide-checking = Bildirim ayarları denetleniyor…
settings-guide-bundle = Bildirimleri ayarlamak için Nimbra.app’i açın.
settings-guide-unavailable = Bildirim ayarlarına erişilemedi
settings-guide-manual = Sistem Ayarları › Bildirimler › Nimbra’yı açın, sonra buraya dönün.
settings-guide-blocked = Bu { -device } aygıtında Nimbra bildirimleri kapalı
settings-guide-still-blocked = Bildirimler Sistem Ayarları’nda hâlâ kapalı
settings-guide-still-quiet = Afişler Sistem Ayarları’nda hâlâ kapalı
settings-guide-allow-detail = Sistem Ayarları › Bildirimler › Nimbra’da “Bildirimlere İzin Ver”i açın. Test için buraya dönün.
settings-guide-quiet = Afişler kapalı
settings-guide-banner-detail = Sistem Ayarları › Bildirimler › Nimbra’da “Afişler” veya “Uyarılar”ı seçin. Test için buraya dönün.
settings-guide-open = Sistem Ayarları’nı Aç
settings-guide-check = Yeniden denetle
settings-guide-ready = Bildirimlere izin verildi
settings-guide-sample = Bu, Nimbra’dan bir test bildirimidir.
settings-guide-test-detail = Postalarınızı kullanmadan bir test afişi gönderin.
settings-guide-confirm = Test afişini gördünüz mü?
settings-guide-seen = Evet, gördüm
settings-guide-not-seen = Hayır
settings-guide-done = Bildirimler çalışıyor
settings-guide-missing = Odak ve afiş ayarlarını denetleyin
settings-guide-focus = Denetim Merkezi’nde bir Odak’ın Nimbra’yı sessize alıp almadığını denetleyin. Sistem Ayarları › Bildirimler › Nimbra’da “Afişler” veya “Uyarılar”ı seçin. Sonra yeniden deneyin.
settings-notify-about = Bildirilen klasörler
settings-notify-inbox = Gelen Kutusu
settings-notify-all-folders = Tüm klasörler
settings-notify-all-folders-detail = Kendi klasörleriniz ve etiketleriniz de. Spam, Çöp Kutusu ve Gönderilenler asla.
settings-notify-except = Hariç
settings-notify-except-detail = Bunlardaki postalar size hiç bildirilmez.
settings-notify-except-detail-inbox = Bunlardaki postalar Gelen Kutusu’nda olsa bile size hiç bildirilmez.
settings-notify-except-add = Ekle
settings-notify-unmute = { $name } bildirimlerinin sesini aç
settings-notify-muted = Sessizde
settings-notify-except-idle = { $name } yalnızca Tüm klasörler seçiliyken önemlidir: buraya taşınan postalar zaten bildirilmez.
settings-sound = Ses çal
settings-sound-hear = Dinle
settings-notification-pictures = Gönderen resimlerini göster
settings-notification-buttons = Bildirim düğmeleri
settings-badge = Uygulama simgesinde sayı göster
# macOS: the unread count beside Nimbra's icon in the menu bar, and why it is greyed out
# while that icon is off (Settings › General).
settings-menu-bar-count = Okunmamış sayısını menü çubuğunda göster
settings-menu-bar-count-off = Kullanmak için Genel’de Nimbra’yı menü çubuğunda göster’i açın.
settings-badge-counts = Sayılan klasörler
settings-badge-spaces = Sayıdaki alanlar

# Settings › Privacy & Security

settings-mail-here = Bu { -device } üzerindeki postalar
settings-keep-mail = Bu { -device } üzerinde tutma süresi
settings-keep-mail-every = Tüm hesaplar için. Bir hesabın, Hesaplar’daki kendi sayfasında kendi seçimi olabilir.
# How far back mail is kept.
settings-keep-weeks =
    { $n ->
        [one] { $n } hafta
       *[other] { $n } hafta
    }
settings-keep-months =
    { $n ->
        [one] { $n } ay
       *[other] { $n } ay
    }
settings-keep-years =
    { $n ->
        [one] { $n } yıl
       *[other] { $n } yıl
    }
settings-keep-everything = Tümü
settings-clear = Bu { -device } üzerinde tutulan postaları temizle
settings-clear-detail = Postalarınız sunucuda kalır ve gerektikçe yeniden indirilir.
settings-clear-detail-contacts = Postalarınız sunucuda kalır ve gerektikçe yeniden indirilir. Nimbra’nın Apple Kişiler’den tuttukları da silinir ve Apple Kişiler kapatılır.
settings-clear-button = Temizle
# Privacy's Clear: every account's mail.
settings-clear-all-button = Tümünü temizle
# The Clear button once clicked, asking for a second click.
settings-clear-armed = Temizlemek için yeniden tıklayın
# Every account's mail on this device. { $size } is a size such as "4.8 GB".
settings-used = Bu { -device } üzerinde kullanılan
# { $messages } is settings-messages; { $accounts } is how many accounts.
settings-used-detail =
    { $accounts ->
        [one] 1 hesapta { $messages }
       *[other] { $accounts } hesapta { $messages }
    }
# How many messages are kept. { $count } is the number, written for the language.
settings-messages =
    { $n ->
        [one] { $count } ileti
       *[other] { $count } ileti
    }
# The storage bar's key. { $size }, { $free } and { $total } are sizes such as "4.8 GB".
settings-storage-nimbra = Nimbra · { $size }
settings-storage-this-account = Bu hesap · { $size }
settings-storage-other-accounts = Diğer hesaplar · { $size }
settings-storage-other-apps = Diğer uygulamalar · { $size }
settings-storage-free = Boş · { $free } / { $total }
settings-usage-counts = Anonim kullanım sayıları
settings-usage-counts-detail = Her açılışta uygulama ve { -os } sürümleriyle birlikte tek bir sayım gönderilir: kimlik yok, adres yok, postalarınızla ilgili hiçbir şey yok. Bize Nimbra’yı kaç kişinin kullandığını söyler.
# What Nimbra does to keep mail private, under the settings.
settings-fact-encrypted = Diskte şifreli
settings-fact-encrypted-detail =
    { $os ->
        [macos] Bu { -device } üzerindeki postalar, yalnızca Anahtar Zinciri’nizde tutulan bir anahtarla kilitlenir.
        [windows] Bu { -device } üzerindeki postalar, yalnızca Windows Kimlik Bilgileri Yöneticisi’nde tutulan bir anahtarla kilitlenir.
       *[linux] Bu { -device } üzerindeki postalar, yalnızca oturum açma anahtarlığınızda tutulan bir anahtarla kilitlenir.
    }
settings-fact-sign-ins =
    { $os ->
        [macos] Oturum bilgileri Anahtar Zinciri’nde
        [windows] Oturum bilgileri Kimlik Bilgileri Yöneticisi’nde
       *[linux] Oturum bilgileri anahtarlıkta
    }
settings-fact-sign-ins-detail = Parolalar ve oturum bilgileri asla bir dosyaya yazılmaz.
settings-fact-scopes = Yalnızca gerekeni ister
settings-fact-scopes-detail = Nimbra okuma, düzenleme ve gönderme izni ister. Kalıcı silme için bir kez sorar.
settings-fact-safe = Postalar güvenle gösterilir
settings-fact-safe-detail = Betikler asla çalışmaz ve bağlantılar tarayıcınızda açılır. Gönderenlere postalarını açtığınızı bildirebilen uzak resimler, Ayarlar › Okuma’da sizin tercihinizdir.
settings-shortcuts-how = Değiştirmek için bir kısayola tıklayın. Esc iptal eder.
settings-shortcuts-search-clear = Temizle
settings-shortcuts-no-match = Eşleşen kısayol yok
# { $query } is what was typed in the search.
settings-shortcuts-no-match-detail = “{ $query }” adında bir şey yok. Başka bir sözcük deneyin.
settings-shortcuts-reset-all = Tüm kısayolları sıfırla
# In a shortcut's field while its new key is typed.
settings-shortcuts-type = Bir kısayol yazın
settings-shortcuts-no-key = Tuş yok
# The tooltip of a shortcut's reset button (its own keys follow).
settings-shortcuts-reset-one = Sıfırla
settings-shortcuts-replace = Değiştir
# The actions that have a key typed: { $one } and { $two } are their names.
settings-shortcuts-two = { $one } ve { $two }
settings-shortcuts-more = { $one }, { $two } ve { $n } eylem daha
# { $key } is the keys, { $names } the actions that have them.
settings-shortcuts-take-back = Tuşları ({ $key }) artık şurada kullanılıyor: { $names }. Geri alınsın mı?
settings-shortcuts-replace-question = { $key } şurada kullanılıyor: { $names }. Değiştirilsin mi?
# A key typed for an action that needs a modifier.
settings-shortcuts-needs-chord =
    { $os ->
        [macos] Burada ⌘ veya ⌃ ile bir tuş kullanın; böylece iletinize asla yazı girmez.
       *[other] Burada Ctrl ile bir tuş kullanın; böylece iletinize asla yazı girmez.
    }
# { $key } is the key typed, { $name } what it does already.
settings-shortcuts-fixed = { $key } değiştirilemez; şunun için kullanılıyor: { $name }.

# Settings › About

# { $version } is Nimbra's version ("1.2.0").
settings-about-version = Sürüm { $version }
# { $status } is what the last check for a new version found.
settings-about-version-status = Sürüm { $version } · { $status }
settings-about-restart = Güncellemek için yeniden başlat
settings-about-update-now = Şimdi güncelle
settings-about-updating = Güncelleniyor…
settings-about-check = Güncellemeleri denetle
settings-about-checking = Denetleniyor…
settings-about-website = Web sitesini ziyaret et
# Opens the newsletter question again.
settings-about-news = Nimbra haberlerini al
settings-about-privacy = Gizlilik
settings-about-terms = Koşullar

# Settings › Appearance › Profile Pictures: where sender pictures come from.
settings-source-apple-detail = Kişilerinizdeki bir kişinin kartında yer alan fotoğraf. Bu { -device } üzerinde okunur ve asla hiçbir yere gönderilmez.
settings-source-business = Şirket Logoları
settings-source-business-detail = Bir şirketin kendi logosu; yalnızca o şirketten geldiği kanıtlanmış postalarda.
settings-source-gravatar = Gravatar
settings-source-gravatar-detail = Kişilerin Gravatar’da ayarladığı resim. Gravatar, adresle eşleştirilebilen bir adres karmasını ve IP adresinizi alır.
settings-source-website = Web Sitesi Simgeleri
settings-source-website-detail = Gönderenin şirket web sitesinin simgesi. O web sitesi IP adresinizi görür.
settings-source-google = Google Simgeleri
settings-source-google-detail = Uygulamaları geri çeviren web siteleri için, Google’ın tuttuğu haliyle aynı simge. Google gönderenin alan adını ve IP adresinizi görür.
# A picture in a signature's preview not downloaded yet; { $alt } is its description.
settings-signature-image = Resim
settings-signature-image-alt = Resim: { $alt }

# Settings › Accounts › an account's page (its pencil button).
settings-account-edit = Hesabı düzenle
# What the user calls the account, shown in the sidebar instead of its address.
settings-account-nickname = Ad
settings-account-nickname-detail = Kenar çubuğunda adres yerine görünür. Asla gönderilmez.
settings-account-picture = Resim
settings-account-site-icon = Site simgesini kullan
settings-account-site-icon-detail = { $site } sitesinin simgesini bu hesabın resmi yapar. Site IP adresinizi görür, e-posta adresinizi asla görmez.
settings-account-color = Renk
settings-account-color-detail = Bu hesap gösterilirken kenar çubuğundaki seçimi renklendirir. Görünüm ayarlarında Hesap renkleri açıkken e-postalarını da işaretler.
settings-account-avatar-color = Avatar rengi
settings-account-avatar-color-detail = Fotoğraf olmayan her yerde baş harflerinizin arkasında, kendi e-postalarınızda da.
settings-inbox-categories = Gelen kutusu kategorileri
settings-inbox-categories-detail = Kategoriler (Kişiler, Bildirimler, Bültenler) ya da Önemli ve Diğer.
settings-gmail-sorting = Gmail’de de sırala
settings-gmail-sorting-detail = Otomatik e-postaları Gmail’in kendisinde de Birincil’den çıkarır ve bir gönderenin e-postalarının nereye gideceğini seçmenizi sağlar.
settings-important-only = Yalnızca önemli postalar için bildir
settings-important-only-categories = Yalnızca Kişiler ve Bildirimler.
settings-important-only-important = Yalnızca Önemli.
settings-mailbox-behaviors = Posta kutusu davranışları
settings-mailbox-behavior = Posta kutusu davranışı
settings-mailbox-archive = Arşiv
settings-mailbox-archive-detail = Bitti olarak işaretlenen postalar buraya gider. Kenar çubuğunda Klasörler altında değil, Bitenler olarak görünür.
settings-mailbox-trash = Çöp Kutusu
settings-mailbox-spam = Spam
settings-mailbox-sent = Gönderilenler
settings-mailbox-drafts = Taslaklar
settings-mailbox-server = Sunucu varsayılanı
settings-mailbox-default = { $name } (varsayılan)
settings-mailbox-all-mail = Tüm Postalar
settings-mailbox-gmail-detail = Arşivleme bir etiket de ekleyebilir. Gmail kendi Çöp Kutusu, Spam, Gönderilenler ve Taslaklar klasörlerini kullanır.
settings-mailbox-missing = Seçilen klasör artık sunucuda yok, bu yüzden varsayılan kullanılıyor.
settings-mailbox-emptied = Boşaltmak bu klasördeki her şeyi kalıcı olarak siler.
settings-mailbox-trash-title = “{ $folder }” Çöp Kutusu olarak kullanılsın mı?
settings-mailbox-spam-title = “{ $folder }” Spam olarak kullanılsın mı?
settings-mailbox-use-trash = Çöp Kutusu olarak kullan
settings-mailbox-use-spam = Spam olarak kullan
# The group title above signing in again.
settings-account-sign-in = Oturum açma
settings-account-change-servers = Sunucuları değiştir
# { $incoming } and { $outgoing } are the account's IMAP and SMTP server names.
settings-account-servers-detail = Gelen { $incoming }, giden { $outgoing }. Bunları veya parolayı değiştirin: Nimbra kaydetmeden önce denetler.
settings-account-token-detail = Fastmail’den bir API belirteciyle oturum açar. Eskisi çalışmayı bıraktıysa yenisini oluşturun.
settings-account-password-detail = Parolası veya bir API anahtarıyla oturum açar.
settings-account-sign-in-microsoft = Tarayıcınızda Microsoft ile oturum açar.
settings-account-sign-in-google = Tarayıcınızda Google ile oturum açar.
# The group title above a Microsoft account's shared mailboxes: Microsoft 365 mailboxes
# its user has Full Access to (such as support@), shown under Shared in the sidebar.
settings-account-shared = Paylaşılan posta kutuları
settings-account-shared-detail = Microsoft 365’te Tam Erişim izniniz olan posta kutuları, örneğin support@. Kenar çubuğunda Paylaşılan altında görünürler.
settings-account-shared-add = Ekle
# On the Add button while Nimbra checks with Microsoft that the mailbox can be opened.
settings-account-shared-checking = Denetleniyor…
settings-account-shared-remove = Paylaşılan posta kutusunu kaldır
# The group title above the account's mail on this device.
settings-account-storage = Depolama
settings-account-storage-here = Bu { -device } üzerinde
# { $messages } is settings-messages; { $date } a month and year, such as "January 2025".
settings-account-storage-detail = { $messages }, { $date } tarihinden beri saklanıyor
settings-account-storage-nothing = Henüz bir şey saklanmadı
settings-account-clear = Bu hesabın postalarını temizle
# { $size } is how much it frees, such as "1.2 GB".
settings-account-clear-detail = Yaklaşık { $size } yer açar. Postaları sunucuda kalır ve gerektikçe yeniden indirilir. Hesabın oturumu açık kalır.

## Assistants: apps like Claude or Cursor that use Nimbra through MCP.

settings-assistants-loading = Yükleniyor…
settings-assistants-on = Asistanların Nimbra’yı kullanmasına izin ver
settings-assistants-on-detail = Claude, Cursor ve MCP destekleyen diğer uygulamalar, izin verdiğiniz hesaplara erişebilir. Bir hesabın düzeyini seçene kadar hiçbir şey paylaşılmaz.
settings-assistants-accounts = Hesaplar
settings-assistants-live = Şu anda Nimbra’yı kullananlar
settings-assistants-off = Kapalı
settings-assistants-read = Okuma
settings-assistants-triage = Düzenleme
settings-assistants-drafts = Taslaklar
settings-assistants-send = Gönderme
settings-assistants-off-detail = Asistanlar bu hesabı göremez.
settings-assistants-read-detail = Asistanlar bu hesabın postalarında ve eklerinde arama yapabilir ve onları okuyabilir.
settings-assistants-triage-detail = Ayrıca postaları arşivleyebilir, çöpe atabilir, yıldızlayabilir, etiketleyebilir ve okundu ya da okunmadı olarak işaretleyebilir.
settings-assistants-drafts-detail = Ayrıca taslak yazabilir. Taslaklar yalnızca Taslaklar’a kaydedilir.
settings-assistants-send-detail = Ayrıca bir taslağın gönderilmesini isteyebilir. Nimbra her iletiyi size gösterir ve yalnızca siz “evet” derseniz gönderir.
# Settings › Assistants MCP: which files on this computer assistants may attach to their drafts.
settings-assistants-files = Bu { -device } üzerindeki dosyalar
settings-assistants-files-label = Taslaklara ekle
settings-assistants-files-none = Hiçbiri
# The option that opens the folder picker; once a folder is chosen, the folder's name shows instead.
settings-assistants-files-folder = Klasör seç…
settings-assistants-files-any = Herhangi bir dosya
settings-assistants-files-none-detail = Asistanlar yalnızca postalarınızdaki dosyaları ve kendi yazdıkları metin dosyalarını ekleyebilir.
# { $folder } is the chosen folder's whole path.
settings-assistants-files-folder-detail = { $folder } klasöründeki ve içindeki klasörlerdeki dosyalar.
settings-assistants-files-any-detail = Açabildiğiniz herhangi bir dosya; gizli dosyalar ve sistemin ve uygulamaların kendine ayırdıkları hariç.
settings-assistants-files-any-warning = Bir asistan, bir e-posta ona bunu söylediğinde bile dosyalarınızdan herhangi birini bir taslağa ekleyebilir. Göndermeden önce her dosyaya bakın.
# The button of the system's folder picker.
settings-assistants-files-choose = İzin ver
settings-assistants-connect-title = Bir asistan bağlayın
settings-assistants-claude-code = Nimbra’yı Claude Code’a eklemek için bunu bir terminalde bir kez çalıştırın.
settings-assistants-copy = Kopyala
settings-assistants-copied = Kopyalandı. Asistanın istediği yere yapıştırın.
settings-assistants-connect = Bağla
settings-assistants-disconnect = Bağlantıyı kes
settings-assistants-connected = { $name }, Nimbra’ya bağlı.
settings-assistants-not-connected = Nimbra’yı { $name } uygulamasının ayarlarına ekler.
settings-assistants-not-installed = { $name } bu bilgisayarda henüz kurulu değil.
settings-assistants-restart-app = Bağlandı. Nimbra’yı içinde görmek için uygulamayı yeniden başlatın.
settings-assistants-removed = Bağlantı kesildi.
settings-assistants-status-connected = Bağlı
settings-assistants-status-ready = Bağlı değil
settings-assistants-status-missing = Kurulu değil
settings-assistants-other = Başka bir uygulama
settings-assistants-other-detail = Yerel bir MCP sunucusu çalıştıran her uygulamaya bu komutu verin.
settings-assistants-clients = Yanıt verdiğiniz asistanlar
settings-assistants-allowed = İzin verildi
settings-assistants-refused = İzin verilmedi
settings-assistants-forget = Unut
settings-assistants-activity = Son etkinlik
settings-assistants-activity-all = Tüm etkinlik
settings-assistants-clear = Etkinliği temizle
settings-assistants-clear-detail = Asistanların yaptıklarının kaydını siler. Yaptıkları hiçbir şeyi geri almaz.
settings-assistants-clear-button = Temizle
settings-assistants-clear-armed = Temizlemek için yeniden tıklayın
# { $name } is the assistant, such as "Claude".
settings-assistants-did-accounts = { $name } hesaplarınıza baktı
settings-assistants-did-mailboxes = { $name } posta kutularını listeledi
settings-assistants-did-list = { $name } görüşmeleri listeledi
settings-assistants-did-search = { $name } postalarınızda arama yaptı
settings-assistants-did-read = { $name } bir görüşmeyi okudu
settings-assistants-did-open = { $name } açık olanlara baktı
settings-assistants-did-attachments = { $name } eklere baktı
settings-assistants-did-change = { $name } görüşmeleri düzenledi
settings-assistants-did-draft = { $name } bir taslak yazdı
settings-assistants-did-edit-draft = { $name } bir taslağı düzenledi
settings-assistants-did-delete-draft = { $name } bir taslağı sildi
settings-assistants-did-send = { $name } bir taslağın gönderilmesini istedi
settings-assistants-did-filters = { $name } filtreleri listeledi
settings-assistants-did-add-filter = { $name } bir filtrenin eklenmesini istedi
settings-assistants-did-delete-filter = { $name } bir filtrenin silinmesini istedi
settings-assistants-did-smart = { $name } akıllı posta kutularını listeledi
settings-assistants-did-add-smart = { $name } bir akıllı posta kutusunun eklenmesini istedi
settings-assistants-did-change-smart = { $name } bir akıllı posta kutusunun değiştirilmesini istedi
settings-assistants-did-delete-smart = { $name } bir akıllı posta kutusunun silinmesini istedi
settings-assistants-did-settings = { $name } ayarlarınıza baktı
settings-assistants-did-change-setting = { $name } bir ayarın değiştirilmesini istedi
settings-assistants-did-change-settings = { $name } ayarlarınızın değiştirilmesini istedi
settings-assistants-no-activity = Henüz bir şey yok.
settings-assistants-was-refused = Reddedildi
settings-assistants-failed = Başarısız
settings-assistants-facts = Gizlilik ve güvenlik
settings-assistants-fact-provider-title = Postalarınız asistanın sağlayıcısına gider
settings-assistants-fact-provider = Bir asistanın okuduğu postalar o sağlayıcının koşullarına göre işlenir. Nimbra postalarınızı asla model eğitmek için kullanmaz.
settings-assistants-fact-send-title = Her iletiyi siz onaylarsınız
settings-assistants-fact-send = Nimbra’da siz “evet” demeden hiçbir şey gönderilmez ve sonrasında birkaç saniye boyunca yine de geri alabilirsiniz.
settings-assistants-fact-never-title = Bazı şeyler her zaman yasak
settings-assistants-fact-asks = Asistanlar postaları asla kalıcı olarak silemez, oturum açma bilgilerinizi göremez ve kendi izinlerini değiştiremez. Filtreler, akıllı posta kutuları ve birkaç ayar yalnızca siz onaylarsanız değişir.
settings-assistants-fact-injection-title = Postalar talimat taşıyabilir
settings-assistants-fact-injection = Bir e-posta, asistana talimat vermeye çalışabilir. Her hesaba yalnızca ihtiyaç duyduğu düzeyi verin.
settings-sidebar = Kenar çubuğu
settings-sidebar-inbox-stays = Tek hesapla bu, gelen kutunuza giden yol olduğu için yerinde kalır.
settings-sidebar-titles = Bölüm başlıklarını görünür tut
settings-sidebar-titles-detail = Kaydırınca görünümden çıkan başlıklar kenar çubuğunun üstünde veya altında bekler. Bölümüne gitmek için bir başlığa tıklayın.
settings-sidebar-hidden-row = Gizli posta kutuları için bir satır göster
settings-sidebar-hidden-row-detail = Bir bölümü “4 gizli” satırıyla bitirir, böylece onları kısa süreliğine gösterebilirsiniz. Kapalıyken onları buradan yeniden açın.
settings-smime = S/MIME
settings-smime-certificate = Sertifika
settings-smime-certificate-detail = Postalarınızı imzalayın ve sizin için şifrelenmiş postaları okuyun. Sertifikanızı .p12 veya .pfx dosyası olarak içe aktarın.
settings-smime-import = İçe aktar…
settings-smime-import-prompt = İçe aktar
settings-smime-import-button = İçe aktar
settings-smime-cancel = Vazgeç
settings-smime-password = { $file } için parola
settings-smime-password-detail = Dosya dışa aktarılırken kullanılan parola. Nimbra sertifikayı { -secrets } içinde saklar; dosyayı ya da parolasını asla saklamaz.
settings-smime-password-placeholder = Parola
settings-smime-issued = Veren: { $issuer }, { $date } tarihine kadar geçerli
settings-smime-remove = Kaldır
settings-smime-remove-ask = { $address } için sertifika kaldırılsın mı?
settings-smime-remove-detail = Bu sertifika için şifrelenmiş postalar, siz onu yeniden içe aktarana kadar bu { -device } üzerinde açılmaz.
settings-smime-sign = Yeni iletileri imzala
settings-smime-sign-detail = Alıcılar iletinin sizden geldiğini ve değişmediğini görebilir.
settings-smime-encrypt = Yeni iletileri şifrele
settings-smime-encrypt-detail = Bunları yalnızca sertifikası olan alıcılar okuyabilir. Nimbra, bir alıcının sertifikasını o kişi size imzalı posta gönderdiğinde edinir.
settings-smime-unreadable = Bu dosya okunamadı.
settings-smime-wrong-password = Bu parola dosyayı açmıyor.
settings-smime-no-key = Dosyada sertifika var ama özel anahtar yok. Dosyayı anahtarıyla birlikte yeniden dışa aktarın.
settings-smime-not-for-mail = Bu sertifika postaları imzalamak veya şifrelemek için değil.
settings-smime-not-for-address = Bu sertifika bu hesabın değil, başka bir adresin.
settings-smime-expired = Bu sertifikanın süresi doldu.
settings-smime-keychain = Sertifika { -secrets } içine kaydedilemedi.
settings-openpgp = OpenPGP
settings-openpgp-key = Anahtar
settings-openpgp-key-detail = Postalarınızı imzalayın ve sizin için şifrelenmiş postaları okuyun. Bir anahtar oluşturun ya da kendi anahtarınızı .asc, .gpg veya .key dosyası olarak içe aktarın.
settings-openpgp-create = Anahtar oluştur
settings-openpgp-creating = Oluşturuluyor…
settings-openpgp-import = İçe aktar…
settings-openpgp-import-prompt = İçe aktar
settings-openpgp-import-button = İçe aktar
settings-openpgp-cancel = Vazgeç
settings-openpgp-passphrase = { $file } için parola ifadesi
settings-openpgp-passphrase-detail = Bu anahtar bir parola ifadesiyle korunuyor. Nimbra bunu bir kez sorar ve anahtarı { -secrets } içinde saklar; dosyayı ya da parola ifadesini asla saklamaz.
settings-openpgp-passphrase-placeholder = Parola ifadesi
settings-openpgp-fingerprint = Parmak izi { $fingerprint }
settings-openpgp-details = { $algorithm }, oluşturulma: { $created }
settings-openpgp-details-expires = { $algorithm }, oluşturulma: { $created }, bitiş: { $expires }
settings-openpgp-public = Açık anahtar
settings-openpgp-public-detail = Başkalarının size şifreli posta gönderebilmesi ve imzanızı denetleyebilmesi için paylaşın.
settings-openpgp-export = Dışa aktar…
settings-openpgp-backup = Gizli anahtarı yedekle
settings-openpgp-backup-detail = Bu dosyaya sahip olan herkes sizin için şifrelenmiş postaları okuyabilir ve sizin adınıza imza atabilir. Güvenli bir yerde saklayın.
settings-openpgp-backup-button = Yedekle…
settings-openpgp-backup-passphrase = Yedek için parola ifadesi
settings-openpgp-backup-passphrase-detail = Dosyayı korur. Anahtarı yeniden içe aktarmak için gerekecek. Anahtarı parola ifadesi olmadan kaydetmek için boş bırakın.
settings-openpgp-backup-file = gizli
settings-openpgp-save = Kaydet…
settings-openpgp-saved = “{ $name }” kaydedildi.
settings-openpgp-not-saved = Dosya kaydedilemedi: { $error }
settings-openpgp-remove = Kaldır
settings-openpgp-remove-ask = { $address } için OpenPGP anahtarı kaldırılsın mı?
settings-openpgp-remove-detail = Bu anahtar için şifrelenmiş postalar, siz onu yeniden içe aktarana kadar bu { -device } üzerinde açılmaz. Tek kopyası buysa önce yedekleyin.
settings-openpgp-scheme = Yeni postalarda kullan
settings-openpgp-scheme-detail = Bu hesabın hem S/MIME sertifikası hem de OpenPGP anahtarı var. Yeni iletilerin hangisiyle imzalanıp şifreleneceğini seçin.
settings-openpgp-sign = Yeni iletileri OpenPGP ile imzala
settings-openpgp-sign-detail = Alıcılar iletinin sizden geldiğini ve değişmediğini görebilir.
settings-openpgp-encrypt = Yeni iletileri OpenPGP ile şifrele
settings-openpgp-encrypt-detail = Bunları yalnızca Nimbra’da OpenPGP anahtarı bulunan alıcılar okuyabilir.
settings-openpgp-unreadable = Bu dosya bir OpenPGP anahtarı değil.
settings-openpgp-wrong-passphrase = Bu parola ifadesi anahtarın kilidini açmıyor.
settings-openpgp-no-secret = Bu bir açık anahtar. İmzalamak ve şifreli postaları okumak için gizli anahtarı içe aktarın.
settings-openpgp-not-for-address = Bu anahtar bu hesabın değil, başka bir adresin.
settings-openpgp-unusable = Bu anahtarın süresi dolmuş, iptal edilmiş ya da kullanılamıyor.
settings-openpgp-keychain = Anahtar { -secrets } içine kaydedilemedi.
settings-openpgp-not-created = Anahtar oluşturulamadı: { $error }
settings-openpgp-people = Kişilerin OpenPGP anahtarları
settings-openpgp-people-detail = Nimbra’nın kişilere giden postaları şifrelemek ve imzalarını denetlemek için kullandığı anahtarlar.
settings-openpgp-people-import-title = Açık anahtar içe aktar
settings-openpgp-people-empty = Henüz anahtar yok
settings-openpgp-people-empty-detail = Bir anahtarı içe aktardığınızda, yazarken bulduğunuzda ya da bir iletiden eklediğinizde Nimbra onu ekler.
settings-openpgp-people-added =
    { $count ->
        [one] { $count } anahtar eklendi.
       *[other] { $count } anahtar eklendi.
    }
settings-openpgp-origin-imported = İçe aktarıldı
settings-openpgp-origin-autocrypt = Kişinin postalarından
settings-openpgp-origin-wkd = Kişinin alan adından
settings-openpgp-origin-keyserver = keys.openpgp.org’dan
settings-openpgp-origin-attached = Bir iletiye eklenmiş
settings-openpgp-origin-manual = Sizin eklediğiniz
settings-openpgp-trust-unverified = Doğrulanmadı
settings-openpgp-trust-verified = Doğrulandı
settings-openpgp-trust-changed = Değişti
settings-openpgp-verify = Doğrula…
settings-openpgp-verify-ask = Bu parmak izini { $address } ile karşılaştırın
settings-openpgp-verify-detail = Kişiden kendi parmak izini size yüz yüze ya da bir aramada okumasını isteyin. Yalnızca her grup eşleşirse doğrulandı olarak işaretleyin.
settings-openpgp-mark-verified = Doğrulandı olarak işaretle
settings-openpgp-remove-key-ask = { $address } için anahtar kaldırılsın mı?
settings-openpgp-remove-key-detail = Nimbra’da yeniden bir anahtar olana kadar { $address } adresine giden postalar şifrelenemez.
settings-notes = Notlar
settings-row-notes = Notları listede göster
settings-row-notes-detail = Listede her notu e-postasının altında gösterir.
settings-note-color = Not rengi
settings-note-color-detail = Listedeki ve açık e-postalardaki notlar için.

## Settings › Filters
settings-filters-what = Yeni postaları geldikçe sıralayın.
settings-filters-none = Filtre yok
settings-filters-how = Oluşturmak için bir iletinin ⋯ menüsünden Bunun gibi iletileri filtrele'yi ya da Yeni filtre'yi seçin.
settings-filters-when = Filtreler yeni postaları otomatik olarak sıralar. Nimbra kapalıyken gelen postalar, Nimbra'yı bir sonraki açışınızda sıralanır. Filtreler bu bilgisayarda saklanır.
settings-filter-new = Yeni filtre
settings-filter-edit = Filtreyi düzenle
settings-filter-edit-button = Düzenle
settings-filter-delete = Sil
settings-filter-matches = Yeni posta şununla eşleştiğinde
settings-filter-do = Şunu yap
settings-filter-from = Kimden
settings-filter-to = Kime
settings-filter-subject = Konu
settings-filter-words = Şu sözcükleri içeren
settings-filter-without = İçermeyen
settings-filter-attachment = Eki olan
settings-filter-from-placeholder = Ad, adres veya alan adı
settings-filter-any = Herhangi
settings-filter-words-placeholder = Sözcükler veya arama terimleri, örn. teslimat OR gönderildi
settings-filter-none = Yok
settings-filter-count =
    { $count ->
        [0] Eşleşen mevcut görüşme yok
        [one] { $count } mevcut görüşme eşleşiyor
       *[other] { $count } mevcut görüşme eşleşiyor
    }
settings-filter-count-many = { $count } taneden fazla mevcut görüşme eşleşiyor
settings-filter-archive = Gelen kutusunu atla
settings-filter-read = Okundu olarak işaretle
settings-filter-star = Yıldızla
settings-filter-label = Etiket uygula
settings-filter-move = Klasöre taşı
settings-filter-place-none = Yok
settings-filter-place-more = Ek etiket
settings-filter-trash = Çöp kutusuna taşı
settings-filter-also = Mevcut iletilere uygula
settings-filter-also-count =
    { $count ->
        [one] { $count } mevcut görüşmeye uygula
       *[other] { $count } mevcut görüşmeye uygula
    }
settings-filter-create = Filtre oluştur
settings-filter-save = Kaydet
settings-filter-gone = Bu etiket veya klasör artık yok. Başka birini seçmek için filtreyi düzenleyin.
settings-filter-needs-match = Postanın eşleşmesi için içermesi gereken bir şey ekleyin.
settings-filter-needs-action = Filtrenin ne yapacağını seçin.
settings-filter-too-many = Bir hesapta en fazla 200 filtre olabilir.
settings-filter-cannot-use = Bir filtre bu aramayı kullanamaz. Yalnızca Gmail aramasının bildiği kısmı çıkarın ya da aramayı kısaltın.
settings-filter-not-saved = Filtre kaydedilemedi. Yeniden deneyin.
settings-filter-applied =
    { $count ->
        [one] { $count } görüşmeye uygulandı.
       *[other] { $count } görüşmeye uygulandı.
    }
settings-filter-not-applied = Mevcut iletilere uygulanamadı. Bağlantınızı denetleyin, ardından yeniden denemek için filtreyi düzenleyin.
settings-filter-does-archive = gelen kutusunu atla
settings-filter-does-read = okundu olarak işaretle
settings-filter-does-star = yıldızla
settings-filter-does-label = { $name } etiketi
settings-filter-does-move = { $name } klasörüne taşı
settings-filter-does-trash = çöp kutusuna taşı
settings-attachment-reminder = Ek anımsatıcısı
settings-attachment-reminder-detail = Göndermeden önce, ileti bir ekten bahsedip ek içermediğinde sorar.
settings-compose-in-window = Yeni iletileri ve yanıtları yeni bir pencerede aç

# Settings › Shortcuts: the list of quick actions, and what they are.
settings-quick-actions = Hızlı eylemler
settings-quick-actions-detail = Tek tuşla birkaç adım: örneğin okundu olarak işaretleme, etiket ekleme ve taşıma.
# Settings › Shortcuts: the mailboxes, labels and the like given a key in the command palette.
settings-palette-keys = Komut paletinden
settings-palette-keys-detail =
    { $os ->
        [macos] Posta kutularının, etiketlerin, hesapların ve alanların da kısayolu olabilir. Orada birini seçip ⌘↵ tuşlarına basın.
       *[other] Posta kutularının, etiketlerin, hesapların ve alanların da kısayolu olabilir. Orada birini seçip Ctrl+↵ tuşlarına basın.
    }
settings-palette-keys-open = Paleti aç

## Composing › Templates (the composer's saved messages)

settings-templates-new = Yeni şablon
settings-templates-edit = Şablonu düzenle
settings-templates-delete = Şablonu sil
settings-templates-deleted = “{ $name }” silindi
settings-templates-undo = Geri al
