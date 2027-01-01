# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Kenar çubuğunu göster veya gizle
sidebar-back = Geri
sidebar-forward = İleri
sidebar-check-mail = Yeni posta var mı bak

## Offline

sidebar-offline = Çevrimdışı
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting = Çevrimdışı · { $n } işlem bekliyor
sidebar-offline-detail = Değişiklikler tutulur ve bağlantı geri geldiğinde gönderilir
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } yavaş yanıt veriyor
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting = { $n } işlem bekliyor
sidebar-waiting-detail = Değişiklikler tutulur ve sunucu yanıt verir vermez gönderilir

## Search field

sidebar-search = Postalarda ara
sidebar-clear-search = Aramayı temizle
sidebar-tree-a11y = Posta kutuları

## Section titles, drawn in capitals

sidebar-section-split = GELEN KUTUSU KATEGORİLERİ
sidebar-section-accounts = HESAPLAR
sidebar-section-mailbox = POSTA KUTUSU
sidebar-section-labels = ETİKETLER
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = KLASÖRLER
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = İŞARETLER
sidebar-section-shared = PAYLAŞILAN

## Rows

sidebar-all-inboxes = Tüm gelen kutuları
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n } gizli
sidebar-hide-again = Yeniden gizle
sidebar-new-label = Yeni etiket
sidebar-new-folder = Yeni klasör
sidebar-new-tag = Yeni işaret
sidebar-account-folders-a11y = { $account }, klasörler
sidebar-account-labels-a11y = { $account }, etiketler
sidebar-new-folder-in = { $account } içinde yeni klasör
sidebar-new-label-in = { $account } içinde yeni etiket
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = İçindeki etiketleri göster
sidebar-show-folders-inside = İçindeki klasörleri göster
sidebar-hide-labels-inside = İçindeki etiketleri gizle
sidebar-hide-folders-inside = İçindeki klasörleri gizle

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Ekip
sidebar-demo-calendar = Takvim
sidebar-demo-newsletters = Bültenler
sidebar-demo-other = Diğer
sidebar-demo-product = Ürün
sidebar-demo-design = Tasarım
sidebar-demo-finance = Finans
sidebar-demo-travel = Seyahat
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = İş · 3 hesap

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Yeniden başlat
sidebar-update-install = Güncelle
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } hazır
sidebar-update-available = Nimbra { $version } kullanılabilir
sidebar-update-restart-detail = Güncellemek için Nimbra’yı yeniden başlatın
sidebar-update-install-detail = Güncellemeyi yükleyin
# $version is the version just installed.
sidebar-just-updated = Nimbra { $version } sürümüne güncellendi
sidebar-read-changelog = Değişiklik günlüğünü okuyun
sidebar-open-release-notes = Sürüm notlarını açın
sidebar-dismiss = Kapat

## The Settings row at the bottom

sidebar-settings = Ayarlar
sidebar-add-account = Hesap ekle
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } hesap
       *[other] { $n } hesap
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Posta indiriliyor
sidebar-counting = Posta sayılıyor
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = %{ $percent }
sidebar-downloading-tip = Postanız, sunucu olmadan açılıp aranabilmesi için bu bilgisayara kaydediliyor
sidebar-downloaded = Posta indirildi
