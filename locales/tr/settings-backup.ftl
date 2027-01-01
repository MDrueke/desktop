# Settings › General › Backup

settings-backup = Yedekleme
settings-backup-title = Ayarları yedekle
# Shown under the buttons until one is used.
settings-backup-detail = Tercihler, hesaplar, imzalar, şablonlar, filtreler, adresler, notlar, etiket renkleri, renk kuralları, akıllı posta kutuları, kısayollar, hızlı eylemler ve kaydırma eylemleri tek bir dosyada. Renk kuralları ve akıllı posta kutuları, onlara verdiğiniz adresleri ve sözcükleri içerir. Parolalar, oturum bilgileri ve postalar dahil değildir. Dosya şifrelenmez.
settings-backup-export = Dışa aktar…

# The settings as a file someone edits by hand.
settings-file-title = Ayar dosyası
settings-file-detail = Tercihleriniz ve kısayollarınız JSON olarak; düzenleyebilir veya diğer yapılandırma dosyalarınızla birlikte tutabilirsiniz. Dosyada değiştirdikleriniz Nimbra’ya döndüğünüzde geçerli olur. Hesaplar dahil değildir.
settings-file-open = Dosyayı aç
settings-file-not-an-object = içinde ayar yok
settings-file-not-read = Ayar dosyası okunamadı ve hiçbir şey değiştirilmedi: { $error }
settings-file-not-made = Ayar dosyası oluşturulamadı: { $error }
settings-file-not-saved = Ayar dosyası kaydedilemedi, bu yüzden Ayarlar’da değiştirdikleriniz dosyada yok: { $error }
settings-backup-import = İçe aktar…
# The button of the system's Open dialog.
settings-backup-import-prompt = İçe aktar
# { $error } is the system's reason, in English.
settings-backup-not-made = Yedek oluşturulamadı: { $error }
# { $name } is the file's name.
settings-backup-saved = “{ $name }” olarak kaydedildi. Güvenli bir yerde saklayın.
settings-backup-saved-without-filters = { $accounts } filtreleri okunamadığı için dosyada yok.
settings-backup-not-saved = “{ $name }” kaydedilemedi: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Dosya açılamadı: { $error }
settings-backup-not-read = Dosya okunamadı: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = “{ $name }” dosyasından içe aktarıldı.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Kenar çubuğundan { $accounts } hesaplarında oturum açın.
settings-backup-imported-templates-skipped = { $n } şablon eklenemedi.
settings-backup-imported-filters-skipped = { $n } filtre eklenemedi.
settings-backup-imported-filters-failed = { $accounts } filtreleri eklenemedi.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] “{ $name }” dosyasından içe aktarıldı. İmzalarını geri getirmek için { $accounts } hesabını ekleyin, sonra yeniden içe aktarın.
       *[other] “{ $name }” dosyasından içe aktarıldı. İmzalarını geri getirmek için { $accounts } hesaplarını ekleyin, sonra yeniden içe aktarın.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by ", ".
settings-backup-list = { $rest } ve { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Ayarlarınız değiştirilsin mi?
settings-backup-replace = Değiştir
# { $name } is the file's name.
settings-backup-replace-detail = Tercihleriniz, renk kurallarınız, akıllı posta kutularınız, kısayollarınız, hızlı eylemleriniz ve kaydırma eylemleriniz “{ $name }” dosyasındakilerle değiştirilir.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Tercihleriniz, renk kurallarınız, akıllı posta kutularınız, kısayollarınız, hızlı eylemleriniz ve kaydırma eylemleriniz “{ $name }” dosyasındakilerle değiştirilir; şu hesapların imzaları, adresleri ve etiket renkleri de: { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } hesabı bu { -device } üzerinde yok: ekleyin, sonra imzalarını geri getirmek için yeniden içe aktarın.
       *[other] { $accounts } hesapları bu { -device } üzerinde yok: ekleyin, sonra imzalarını geri getirmek için yeniden içe aktarın.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Ayrıca { $accounts } hesaplarını oturum kapalı olarak ekler: bitince oturum açın.
settings-backup-replace-spaces = İçindeki { $n } alan sizinkilerin yerini alır.
settings-backup-replace-templates = Sizinkilere { $n } şablon ekler.
settings-backup-replace-filters = Sizinkilere { $n } filtre ekler.
settings-backup-replace-filters-trash = Bunlardan { $n } tanesi postaları çöp kutusuna taşır.
