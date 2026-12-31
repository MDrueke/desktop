# A row's right-click menu in the message list.

actions-menu-mark-read = Okundu olarak işaretle
actions-menu-mark-unread = Okunmadı olarak işaretle
actions-menu-star = Yıldızla
actions-menu-unstar = Yıldızı kaldır
actions-menu-mark-done = Bitti olarak işaretle
actions-menu-move-to-inbox = Gelen kutusuna taşı
actions-menu-move-to-trash = Çöp kutusuna taşı
actions-menu-delete-forever = Kalıcı olarak sil
actions-menu-report-spam = Spam bildir
actions-menu-open-in-gmail = Gmail’de aç
actions-menu-find-from = { $address } adresinden gelen postalar
actions-menu-find-with = { $address } ile tüm postalar
actions-menu-find-subject = Bu konuya sahip postalar

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = { $service } ilk kez yükleniyor…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = E-postalar ilk kez yükleniyor…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } görüşme
       *[other] { $n } görüşme
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Yeniden başlat
actions-menu-update = Güncelle
actions-menu-updating = Nimbra { $version } sürümüne güncelleniyor…
actions-menu-checking = Nimbra { $version } kontrol ediliyor…

# Notices and the Undo pill.
actions-menu-dismiss = Kapat
actions-notice-in-palette-a11y = { $action } komut paletinde de var, { $key }.
actions-menu-undo = Geri al
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Gönderildi

# The composer's From menu.
actions-menu-edit-addresses = Adresleri düzenle…

# The label picker.
actions-menu-search = Ara
actions-menu-no-matches = Eşleşme yok
actions-menu-labels-need-account = Etiketler için bağlı bir hesap gerekir.
actions-menu-one-account = Tek bir hesaptan görüşmeler seçin.
actions-menu-no-labels = Henüz etiketiniz yok.
actions-menu-no-tags = Henüz işaretiniz yok.
actions-menu-create-new = Yeni oluştur…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Gelen Kutusu
actions-menu-spam = Spam
actions-menu-nowhere = Henüz taşınacak bir yer yok.

actions-menu-copy = Kopyala
actions-menu-open-link = Bağlantıyı aç
actions-menu-copy-link = Bağlantıyı kopyala
actions-menu-save-image = Resmi farklı kaydet…
actions-menu-copy-image = Resmi kopyala
actions-menu-open-image = Resmi aç
actions-menu-copy-nimbra-link = Nimbra bağlantısını kopyala
actions-link-copied = Bağlantı kopyalandı
actions-address-copied = Adres kopyalandı

# The composer's signature menu.
actions-menu-no-signature = İmza yok
actions-menu-edit-signatures = İmzaları düzenle…
actions-menu-reset-signature = Kayıtlı imzaya geri dön
# A signature saved without a name.
actions-menu-untitled-signature = Adsız

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Düzenle…
actions-menu-new-folder-inside = İçinde yeni klasör…
actions-menu-delete-folder = Klasörü sil…
actions-menu-new-label-inside = İçinde yeni etiket…
actions-menu-delete-label = Etiketi sil…
actions-menu-delete-tag = İşareti sil…
actions-menu-move-up = Yukarı taşı
actions-menu-move-down = Aşağı taşı
actions-menu-mute-notifications = Bildirimleri sessize al
actions-menu-unmute-notifications = Bildirimlerin sesini aç

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Kenar çubuğunda göster
actions-menu-show-mailbox = { $name } göster
actions-menu-show-all-hidden = Tümünü göster
actions-menu-sidebar-settings = Kenar çubuğu ayarları…
actions-menu-hide-from-sidebar = Kenar çubuğunda gizle
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Gelen kutusu kategorilerinin sırasını sıfırla
        [labels] Etiket sırasını sıfırla
        [folders] Klasör sırasını sıfırla
       *[other] Posta kutusu sırasını sıfırla
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Spam’i boşalt…
       *[trash] Çöp kutusunu boşalt…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Okuyucu görünümü
actions-menu-original = Orijinal görünüm
actions-menu-forward-attachment = Ek olarak ilet
actions-menu-print-conversation = Görüşmeyi yazdır
actions-menu-print = Yazdır
actions-menu-save-all-attachments = Tüm ekleri kaydet
actions-menu-avatar-color = Avatar rengi
actions-menu-always-show-in = Her zaman şurada göster…
actions-menu-category-automatic = Otomatik
actions-menu-category-put = { $name } her zaman { $category } içinde gösterilecek
actions-menu-category-put-automatic = { $name } yeniden otomatik sıralanıyor
actions-menu-filter-like-this = Bunun gibi iletileri filtrele
actions-menu-block-name = Engelle: { $name }
actions-menu-unblock-name = Engeli kaldır: { $name }
actions-menu-delete-message = Bu iletiyi sil
actions-menu-restore-message = Bu iletiyi geri yükle
actions-menu-mark-unread-from-here = Buradan itibaren okunmadı yap
actions-menu-translate = Çevir
actions-menu-remind-if-no-reply = Yanıt gelmezse anımsat

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = { $name } boşaltılıyor…
actions-empty-already = { $name } zaten boştu.
actions-emptied =
    { $n ->
        [one] { $name } klasöründen { $n } ileti kalıcı olarak silindi.
       *[other] { $name } klasöründen { $n } ileti kalıcı olarak silindi.
    }
# Shown with the error that stopped it.
actions-empty-failed = { $name } boşaltılamadı
# { $email } is another account's address.
actions-empty-other-account = { $email } hesabındaki { $name } klasörünü boşaltmak için o hesabı açın ve bir kez orada boşaltın.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Spam
actions-bin-trash = Çöp Kutusu

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] { $n } görüşme kalıcı olarak silindi.
       *[other] { $n } görüşme kalıcı olarak silindi.
    }
# { $email } is another account's address.
actions-delete-other-account = { $email } hesabından kalıcı olarak silmek için o hesabı açın ve bir kez orada silin.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = { $n } taslak silindi
actions-removed-many-trash = { $n } çöp kutusuna taşındı
actions-removed-many-inbox = { $n } gelen kutusuna taşındı
actions-removed-many-spam = { $n } spam olarak bildirildi
actions-removed-many-restored = { $n } geri yüklendi
actions-removed-many-done = { $n } bitti olarak işaretlendi

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Taslak silindi
actions-removed-trash = Çöp kutusuna taşındı
actions-removed-inbox = Gelen kutusuna taşındı
actions-removed-spam = Spam olarak bildirildi
actions-removed-restored = Geri yüklendi
actions-removed-done = Bitti olarak işaretlendi

# The times offered when snoozing.
actions-snooze-later-today = Bugün daha sonra
actions-snooze-in-three-hours = Üç saat sonra
actions-snooze-tomorrow-morning = Yarın sabah
actions-snooze-this-weekend = Bu hafta sonu
actions-snooze-next-week = Gelecek hafta
actions-snooze-no-reply-three-days = 3 gün içinde yanıt gelmezse anımsat
actions-snooze-no-reply-week = Bir hafta içinde yanıt gelmezse anımsat

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Kimse yanıt vermezse şu tarihte geri getireceğim: { $when }
actions-snoozed-until = Ertelendi: { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] “{ $subject }” değiştirilemedi ve listeye geri döndü: { $error }
       *[no] “{ $subject }” değiştirilemedi: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Henüz yanıt yok
actions-woke-back = Ertelemeden döndü
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Bu hesap şu anda bağlı değil.
actions-not-in-mailbox = Bu görüşme artık açık posta kutusunda değil.

# Marking done what may be done already.
actions-marked-done = Bitti olarak işaretlendi.
actions-done-already =
    { $n ->
        [one] Bu görüşme zaten bitti.
       *[other] Bu görüşmeler zaten bitti.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Yok
actions-swipe-done = Bitti
actions-swipe-snooze = Ertele
actions-swipe-trash = Çöp Kutusu
actions-swipe-read = Okundu
actions-swipe-star = Yıldızla

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Gelen
actions-swipe-button-inbox-tip = Gelen kutusuna taşı
actions-swipe-button-done = Bitti
actions-swipe-button-done-tip = Bitti olarak işaretle
actions-swipe-button-snooze = Ertele
actions-swipe-button-snooze-tip = Ertele
actions-swipe-button-delete = Sil
actions-swipe-button-delete-tip = Kalıcı olarak sil
actions-swipe-button-trash = Çöp
actions-swipe-button-trash-tip = Çöp kutusuna taşı
actions-swipe-button-read = Okundu
actions-swipe-button-read-tip = Okundu olarak işaretle
actions-swipe-button-unread = Okunmadı
actions-swipe-button-unread-tip = Okunmadı olarak işaretle
actions-swipe-button-star = Yıldızla
actions-swipe-button-star-tip = Yıldızla
actions-swipe-button-unstar = Yıldızı kaldır
actions-swipe-button-unstar-tip = Yıldızı kaldır
actions-message-deleted = İleti çöp kutusuna taşındı
actions-menu-send-now = Şimdi gönder

actions-menu-view-source = Kaynağı görüntüle
actions-menu-appearance = Görünüm

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Görüşme eylemleri
actions-menu-mailbox-a11y = Posta kutusu eylemleri
actions-menu-account-a11y = Hesap eylemleri
actions-menu-label-a11y = Etiket eylemleri
actions-menu-image-a11y = Resim eylemleri
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Önceki ay
actions-snooze-next-month-a11y = Sonraki ay
