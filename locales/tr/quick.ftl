## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } görüşme
       *[other] { $n } görüşme
    }
# Everything was as the action would set it.
quick-nothing = { $name }: değiştirilecek bir şey yok.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } görüşme olduğu gibi kaldı: { $why }.
       *[other] { $n } görüşme olduğu gibi kaldı: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
        [one] { $accounts } hesabında “{ $folder }” klasörü yok
       *[other] { $accounts } hesaplarında “{ $folder }” klasörü yok
    }
quick-no-tag =
    { $count ->
        [one] { $accounts } hesabında “{ $tag }” etiketi yok
       *[other] { $accounts } hesaplarında “{ $tag }” etiketi yok
    }
quick-not-connected =
    { $count ->
        [one] { $accounts } hesabı bağlı değil
       *[other] { $accounts } hesapları bağlı değil
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] { $accounts } hesabının klasörleri henüz bilinmiyor, hesabı bir kez açın
       *[other] { $accounts } hesaplarının klasörleri henüz bilinmiyor, her birini bir kez açın
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = Taslaklar, Spam veya Çöp Kutusu içinde
# Reminders are kept with the mail on this computer.
quick-no-reminders = bu { -device } üzerinde saklanan postalar açılamıyor, bu yüzden onları geri getirecek bir şey olmazdı
# Several account names.
quick-two = { $one } ve { $two }
quick-more = { $one }, { $two } ve { $n } tane daha

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Yeni
quick-edit = Düzenle
quick-delete = Sil
quick-delete-question = “{ $name }” silinsin mi?
# The page's title.
quick-title-new = Yeni hızlı eylem
quick-title-edit = Hızlı eylemi düzenle
quick-name = Ad
# An example of a name.
quick-name-placeholder = Bültenler
quick-key = Tuş
quick-key-detail = Açık veya seçili görüşmelere uygulanır.
quick-key-clear = Tuşu kaldır
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } şu anda şunun için kullanılıyor: { $names }. Kaydedince bu eyleme geçer.
# The heading over the steps below.
quick-steps = Adımlar
quick-step-read = Okundu veya okunmadı
quick-step-star = Yıldız
quick-step-add-tags = Etiket ekle
quick-step-remove-tags = Etiket kaldır
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Anımsat
quick-no-reminder = Anımsatma yok
quick-remind-detail = Gelen kutusundan ayrılır ve o zaman geri gelir.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Ertele: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Sonra
# A step's options; the first leaves the conversation as it is.
quick-as-is = Olduğu gibi bırak
quick-mark-read = Okundu olarak işaretle
quick-mark-unread = Okunmadı olarak işaretle
quick-star-on = Yıldızla
quick-star-off = Yıldızı kaldır
quick-choose-tag = Etiket seç…
quick-no-tags = Henüz etiket yok
quick-all-tags = Başka etiket yok
# The ✕ on a tag in the list.
quick-tag-off = “{ $tag }” işaretini listeden çıkar
quick-then-stay = Yerinde bırak
quick-then-archive = Arşivle
quick-then-move = Taşı
quick-folder = Klasör
quick-folder-detail = Her görüşmenin kendi hesabında adına göre bulunur.
quick-choose-folder = Klasör seç…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Şu anda hiçbir hesapta yok: { $names }
quick-save = Kaydet
quick-needs = Bir ad ve en az bir adım gerekiyor.
# Its steps in a line, under its name.
quick-sum-add = Ekle: { $tags }
quick-sum-remove = Kaldır: { $tags }
quick-sum-move = Taşı: { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Daha fazlası: Ayarlar › Kısayollar
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Hızlı eylemleri düzenle…

quick-step-copy = Şuraya da kopyala
quick-copy-detail = Görüşmenin kendisi nereye giderse gitsin, ikinci bir kopya.
quick-no-copy = Kopya yok
quick-sum-copy = { $folder } klasörüne kopyala
quick-one-folder = { $accounts } hesabında bir e-posta yalnızca bir klasörde olabilir, kopya onu taşırdı
quick-step-save = Ekleri şuraya kaydet
quick-save-detail = Her şeyden önce; geri alma dosyaları orada bırakır.
quick-save-off = Kaydetme
quick-save-gone = Şu anda bu bilgisayarda yok: { $folder }
quick-sum-save = Ekleri { $folder } klasörüne kaydet
quick-saving = { $name }: ekler kaydediliyor…
quick-saved = { $folder } klasörüne kaydedilen dosya: { $n }. Geri alma onları orada bırakır.
quick-saved-before = Ekler zaten { $folder } klasöründe.
quick-no-files = Kaydedilecek ek yok.
quick-saved-only = Liste bu arada değişti, bu yüzden diğer adımlar yapılmadı.
quick-no-save-folder = “{ $folder }” klasörüne ulaşılamıyor
quick-not-saved = “{ $file }” kaydedilemedi ({ $error })
quick-not-read = ekler okunamadı ({ $error })
quick-locked = şifreli ve burada açılamıyor
