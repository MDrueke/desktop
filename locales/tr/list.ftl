# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = { $n } öğenin tümü seçildi
# Some threads are picked; { $n } is how many.
list-selected = { $n } seçildi
list-select-all = Tümünü seç
list-clear-selection = Seçimi temizle
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] İlk { $count } görüşme seçildi.
       *[other] İlk { $count } görüşme seçildi.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } görüşme seçildi
       *[other] { $n } görüşme seçildi
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Bitti olarak işaretle
list-move-to-inbox = Gelen kutusuna taşı
list-read-or-unread = Okundu veya okunmadı
list-star = Yıldızla
list-label = Etiketle
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Alındı
list-move-to = Taşı
list-snooze = Ertele
list-spam = Spam
list-trash = Çöp Kutusu
list-select = Seç
list-deselect = Seçimi kaldır
list-saving-to-drafts = Taslaklara kaydediliyor
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Yerel olarak kaydedildi, eşitleme bekleniyor
list-scheduled-to-send = Gönderilmek üzere planlandı
list-remind-if-no-reply = 3 gün içinde yanıt gelmezse anımsat

## Pull to refresh

list-pull-to-refresh = Yenilemek için çekin
list-release-to-refresh = Yenilemek için bırakın
list-checking-for-mail = Yeni posta denetleniyor…
# Shown when a refresh has finished.
list-pull-done = Tamam

## The list's header

# Filter: every thread.
list-filter-all = Tümü
# Filter: unread threads only.
list-filter-unread = Okunmamış
list-filter-needs-reply = Yanıt bekleyen
list-compose = Oluştur
list-new-message = Yeni ileti

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = { $mailbox } içinde okunmamış bir şey yok
list-empty-unread-line = Okuduklarınız hâlâ burada.
list-empty-search-title = Sonuç yok
# { $query } is what was searched for.
list-empty-search-line = “{ $query }” ile eşleşen bir şey yok.
list-search-for = “{ $query }” için sonuçlar
list-create-filter = Filtre oluştur
list-search-count =
    { $n ->
        [one] { $count } sonuç
       *[other] { $count } sonuç
    }
list-search-about =
    { $n ->
        [one] Yaklaşık { $count } sonuç
       *[other] Yaklaşık { $count } sonuç
    }
list-empty-unlisted-title = Henüz hepsi burada değil
list-empty-unlisted-line = Geri kalanı kontrol edilemedi. Yeniden denemek için yenileyin.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = { $mailbox } boş
list-empty-snoozed-line = Bir görüşmeyi sonraya bırakmak için üzerindeyken H tuşuna basın.
new-senders-show-all = Tümünü göster ({ $n })
list-empty-screener-title = Bekleyen yok
list-empty-screener-line = Tanımadığınız kişilerden gelen postalar burada yanıtınızı bekler.
list-empty-scheduled-line = Daha sonra gönder ile gönderdiğiniz iletiler gidene kadar burada bekler.
list-empty-reminders-line = Kimse yanıt vermediğinde haber almak için H tuşuna basıp “Yanıt gelmezse anımsat”ı seçin.
list-empty-line = Görüşmeler burada görünecek.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Okunmamış görüşme yok.
        [one] { $count } okunmamış görüşme.
       *[other] { $count } okunmamış görüşme.
    }
list-idle-drafts-line = Başladığınız iletiler siz gönderene kadar burada bekler.
# Beside the J and K keys: they move through the list.
list-idle-move = Gezin
# Beside the Return key: it opens the conversation.
list-idle-open = Aç

## Inbox Zero

list-inbox-zero = Gelen kutusu sıfır.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Geri almak için
list-undo-after = tuşuna basın
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Planlananlar
list-mailbox-trash = Çöp Kutusu
list-mailbox-spam = Spam
list-mailbox-inbox = Gelen Kutusu
list-mailbox-drafts = Taslaklar
list-mailbox-sent = Gönderilenler
list-mailbox-done = Bitenler

## The list's sections

list-section-senders = YENİ GÖNDERENLER
list-section-starred = YILDIZLI
list-section-rest = DİĞER HER ŞEY

## Dragging threads

list-drag-other-account = Bu görüşmeler başka bir hesaba ait ve bu hesap onları alamıyor.
list-drag-already-in-inbox = Zaten gelen kutusunda.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Ben

## Screen readers

list-filters-a11y = Filtre
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Okunmamış
list-row-starred-a11y = Yıldızlı
list-row-draft = Taslak
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } ve { $n } kişi daha
       *[other] { $sender } ve { $n } kişi daha
    }
list-row-snoozed-a11y = { $when } zamanına kadar ertelendi
list-row-reminder-a11y = Kimse yanıtlamazsa { $when } geri gelir
list-row-messages-a11y =
    { $n ->
        [one] { $n } ileti
       *[other] { $n } ileti
    }
list-row-group-a11y = Grup
list-group-count-more-a11y = { $n } veya daha fazla
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Gelen kutusuna dön
list-group-done-title = { $n } görüşme bitti olarak işaretlensin mi?
list-group-trash-title = { $n } görüşme çöp kutusuna taşınsın mı?
list-group-ask-starred = Bunların { $n } tanesi yıldızlı.
list-group-ask-older = Bu gönderenle daha eski görüşmeler kalır.
list-row-invite-a11y = Davet
list-row-attachments-a11y = Ekler
list-row-note-a11y = Not: { $note }
list-loading-a11y = Posta yükleniyor
list-loading-more-a11y = Daha fazla görüşme yükleniyor

list-duplicate-also-in = Şurada da var: { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Tüm dosyalar
files-kind-image = Görseller
files-kind-pdf = PDF’ler
files-kind-document = Belgeler
files-kind-sheet = Tablolar
files-kind-slides = Sunumlar
files-kind-video = Videolar
files-kind-audio = Ses
files-kind-archive = ZIP dosyaları
files-kind-invite = Davetler
files-kind-code = Kod
files-kind-other = Diğer dosyalar
files-anyone = Herkes
files-you = Ben
files-find = Dosya bul
files-kinds-a11y = Dosya türü
files-senders-a11y = Gönderen
files-since = { $date } tarihinden beri dosyalar
files-everything = Tüm dosyalar
files-kept = Her hesabın sakladığı postalardaki dosyalar
files-keep-more = Daha eski postaları sakla
files-downloading = Eski e-postalar hâlâ indiriliyor.
files-empty = Henüz dosya yok
files-empty-line = Gönderdiğiniz ve aldığınız dosyalar.
files-empty-match = Eşleşen dosya yok
files-show-all = Tüm dosyaları göster
files-save-all = Tümünü kaydet
files-clear = Temizle
files-picked = { $n ->
    [one] 1 dosya seçildi
   *[other] { $n } dosya seçildi
}
files-saved = { $n ->
    [one] 1 dosya { $folder } klasörüne kaydedildi.
   *[other] { $n } dosya { $folder } klasörüne kaydedildi.
}
