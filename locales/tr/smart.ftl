# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = AKILLI POSTA KUTULARI
smart-new = Yeni akıllı posta kutusu
smart-edit = Akıllı posta kutusunu düzenle…
smart-delete = Akıllı posta kutusunu sil

smart-title-new = Yeni akıllı posta kutusu
smart-title-edit = Akıllı posta kutusunu düzenle
smart-name = Ad
smart-name-hint = Akıllı posta kutusunun adı
# Before and after the choice between any and all.
smart-match-before = Aşağıdaki koşulların
smart-match-after = uyan iletileri içerir:
smart-match = Koşulların kaçına uyulması gerektiği
smart-any = herhangi birine
smart-all = tümüne
smart-field = Koşulun neye baktığı
smart-how = Nasıl eşleşeceği
smart-value = Değer
smart-value-hint = Değer
smart-choose = Seç…
# After a number of days.
smart-days = gün
smart-condition-a11y = Koşul { $n }
smart-remove = { $n }. koşulu kaldır
smart-add = Koşul ekle
smart-include-trash = Çöp Kutusu’ndaki iletileri dahil et
smart-include-sent = Gönderilenler’deki iletileri dahil et
smart-save = Kaydet
smart-too-long = Tek bir arama için çok fazla. Bir koşulu kaldırın veya birini kısaltın.

## Settings › Smart mailboxes

settings-tab-smart = Akıllı posta kutuları
settings-smart-what = Koşullarına uyan iletileri, nerede olurlarsa olsunlar listeler. Hiçbir şey taşınmaz.
settings-smart-none = Akıllı posta kutusu yok
settings-smart-how = Oluşturmak için Yeni akıllı posta kutusu'nu seçin ya da kenar çubuğundaki + düğmesine basın.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Herhangi biri: { $conditions }
settings-smart-all = Tümü: { $conditions }
settings-smart-delete-detail = Listelediği iletiler oldukları yerde kalır.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Apple Mail’den içe aktar
smart-import-what = Bu Mac’teki Mail’de bulunan akıllı posta kutularınızı getirir.
smart-import-choose = İçe aktar…
# The button of the window a file is chosen in.
smart-import-prompt = İçe aktar
smart-imported = { $n ->
    [one] Apple Mail’den bir akıllı posta kutusu içe aktarıldı.
   *[other] Apple Mail’den { $n } akıllı posta kutusu içe aktarıldı.
}
smart-import-none = Apple Mail’de zaten burada olmayan bir akıllı posta kutusu yok.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Nimbra’da olmayan bir koşul nedeniyle dışarıda bırakıldı: { $names }.
smart-import-unreadable = Bu dosya Apple Mail’in akıllı posta kutularını içermiyor. SyncedSmartMailboxes.plist dosyasını seçin.
# While the window a file is chosen in is open.
smart-import-which = ~/Library/Mail/V10/MailData içindeki SyncedSmartMailboxes.plist dosyasını seçin. Library klasörü gizlidir: ⇧⌘G tuşlarına basıp yolu yazın.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = Bu, iCloud’un sakladığı kopyadır ve biraz geride kalmış olabilir. Bunun yerine Mail’in kendi dosyasını kullanmak için o dosyayı seçin.
smart-import-file = Dosya seç…

## What a condition looks at

smart-field-message = İletinin tümü
smart-field-from = Gönderen
smart-field-recipient = Herhangi bir alıcı
smart-field-subject = Konu
smart-field-received = Alınma tarihi
smart-field-account = Hesap
smart-field-flagged = İleti yıldızlı
smart-field-unflagged = İleti yıldızlı değil
smart-field-read = İleti okunmuş
smart-field-unread = İleti okunmamış
smart-field-in-mailbox = Şu posta kutusunda
smart-field-not-in-mailbox = Şu posta kutusunda değil
smart-field-attachments = Eki var
smart-field-attachment-name = Herhangi bir ekin adı

## How it matches

smart-how-contains = şunu içeriyor
smart-how-contains-not = şunu içermiyor
smart-how-begins = şununla başlıyor
smart-how-ends = şununla bitiyor
smart-how-is = şu
smart-how-is-not = şu değil
smart-how-today = bugün
smart-how-within = şu süre içinde
smart-how-not-within = şu süre içinde değil
