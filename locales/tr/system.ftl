# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Bu sürüm kendini güncellemez.
system-update-not-here-notice = Bu sürüm kendini güncellemez. Güncellemeler için Nimbra’yı nimbra.me adresinden indirin.
system-update-checking = Güncellemeler denetleniyor…
# Linux: while the system installs the newer version.
system-update-installing = Güncelleniyor…
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version } hazır.
system-update-available = Nimbra { $version } kullanılabilir.
system-update-current = Nimbra güncel.
system-update-check-failed = Güncellemeler denetlenemedi.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Güncellemeler denetlenemedi: { $error }.
system-update-install-failed = Güncellenemedi.
system-update-install-failed-notice = Nimbra güncellenemedi: { $error }.
# The update's card.
system-update-card-checking = Güncellemeler denetleniyor…
system-update-card-current = Zaten güncel
system-update-card-ready = Nimbra { $version } hazır. Güncellemek için yeniden başlatın.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = güncellemenin sürüm numarası geçerli değil
system-update-error-not-ours = güncelleme Nimbra’nın sürümlerinden değil
system-update-error-no-checksum = güncellemenin geçerli bir sağlama toplamı yok
system-update-error-not-here = bu sürüm kendini güncellemez
system-update-error-not-bundle = Nimbra.app’ten çalışmıyor
system-update-error-asking = en yeni sürüm sorulurken
system-update-error-reading = en yeni sürüm okunurken
system-update-error-no-folder = klasör yok
system-update-error-folder = Nimbra, { $folder } konumunda kendini güncelleyemiyor
system-update-error-no-home = ana klasör yok
system-update-error-making-folder = güncelleme klasörü oluşturulurken
system-update-error-too-large = güncelleme çok büyük
system-update-error-damaged = güncelleme hasarlı (sağlama toplamı eşleşmiyor)
system-update-error-not-signed = güncelleme Nimbra tarafından imzalanmamış
system-update-error-not-notarized = güncelleme onaylanmamış (notarize edilmemiş)
system-update-error-wrong-version = güncelleme { $version } sürümü değil
system-update-error-quarantine = güncellemenin karantinası kaldırılırken
system-update-error-system-installs = bu sistem güncellemeleri kendisi yükler
system-update-error-downloading = güncelleme indirilirken
system-update-error-saving = güncelleme kaydedilirken
system-update-error-not-deb = güncellemeleri yalnızca .deb ile kurulan Nimbra yükleyebilir
system-update-error-reaching-system = sisteme ulaşılırken
system-update-error-not-in-source = Nimbra { $version } henüz paket kaynağında yok. Birkaç dakika sonra yeniden deneyin
system-update-error-not-installed = sistem Nimbra { $version } sürümünü yüklemedi
system-update-error-no-packagekit = PackageKit kullanılamıyor ({ $error }). Nimbra’yı Yazılım Güncelleyici’den güncelleyin
system-update-error-asking-packagekit = PackageKit’e sorulurken
system-update-error-listening-packagekit = PackageKit dinlenirken
system-update-error-asking-packagekit-to = PackageKit’ten { $method } istenirken
system-update-error-reading-packagekit = PackageKit okunurken
system-update-error-unfinished = sistem güncellemeyi tamamlamadı
system-update-error-packagekit-stopped = PackageKit, güncelleme bitmeden durdu
system-update-error-reaching-packagekit = PackageKit’e ulaşılırken

# A mailto: link opened from another app.
system-mailto-invalid = Bu e-posta bağlantısı geçerli değil.
system-mailto-busy = Yazdığınız iletiyi bitirin veya kapatın, sonra bağlantıyı yeniden açın.
system-link-not-found = Nimbra bu e-postayı hesaplarınızda bulamadı.
system-link-not-understood = Nimbra bu bağlantıyı açamıyor.
system-eml-unreadable = Nimbra { $name } dosyasını açamıyor: Nimbra'nın okuyabildiği bir e-posta değil.
system-eml-too-big = { $name } bir e-posta olarak açılamayacak kadar büyük.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Aç
system-notification-archive = Arşivle
system-notification-mark-read = Okundu Olarak İşaretle
system-notification-trash = Sil
system-notification-mark-read-failed = İleti okundu olarak işaretlenemedi.
system-notification-archive-failed = İleti arşivlenemedi.
system-notification-trash-failed = İleti silinemedi.
system-notification-code-copied = Doğrulama kodu kopyalandı
system-notification-code-failed = Kod kopyalanamadı.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Nimbra gönderilmemiş postalarınızı tutamıyor: Anahtar Zinciri’ndeki anahtarını okuyamıyor. Çıkıp postaları kaybetmek için yeniden çıkın.
        [windows] Nimbra gönderilmemiş postalarınızı tutamıyor: Kimlik Bilgileri Yöneticisi’ndeki anahtarını okuyamıyor. Çıkıp postaları kaybetmek için yeniden çıkın.
       *[linux] Nimbra gönderilmemiş postalarınızı tutamıyor: anahtarlıktaki anahtarını okuyamıyor. Çıkıp postaları kaybetmek için yeniden çıkın.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Girişte açma, Nimbra.app’ten çalışır.
system-login-item-needs-macos-13 = Girişte açma için macOS 13 veya üstü gerekir.
system-login-item-unavailable = Girişte açma kullanılamıyor.
system-login-item-refused-macos = macOS, Nimbra’nın girişte açılmasına izin vermedi. Sistem Ayarları › Genel › Giriş Öğeleri’ni kontrol edin.
system-login-item-off-failed = Girişte açma kapatılamadı.
system-login-item-macos-only = Girişte açma şimdilik yalnızca macOS’te kullanılabilir.
# Linux.
system-login-item-no-settings-folder = Ayarlar klasörünüz bulunamadı.
system-login-item-no-program = Nimbra’nın program dosyası bulunamadı.
system-login-item-save-failed = Giriş öğesi kaydedilemedi.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Nimbra bu masaüstü için yüklü değil.
system-mail-app-failed = Nimbra varsayılan posta uygulaması yapılamadı.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = { $n } okunmamış

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Nimbra, GNU General Public License v3.0 veya sonrası altında sunulan özgür bir yazılımdır ve HİÇBİR GARANTİ içermez. Kaynak kodu aşağıdaki bağlantıdadır. GPUI ve her biri kendi lisansına tabi diğer açık kaynak kitaplıklar üzerine kurulmuştur.
system-about-source-code = Kaynak kodu
system-about-license = Lisans
system-about-changelog = Değişiklik günlüğü

# A mailbox that took more than a minute to load.
system-checking-too-slow = Posta sunucusunun yanıt vermesi çok uzun sürdü. Yeniden denemek için yenileyin.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Nimbra’yı Aç
tray-check = Yeni Postaları Denetle
tray-quit = Nimbra’dan Çık
tray-still-running = Nimbra hâlâ çalışıyor
tray-still-running-detail = Yeni postaları denetler ve sizi bilgilendirir. Pencereyi geri getirmek için Nimbra’yı yeniden açın, çıkmak için pencerede { -mod }Q tuşlarına basın.
