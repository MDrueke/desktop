# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Nimbra Hakkında
menu-app-check-for-updates = Güncellemeleri Denetle…
menu-app-settings = Ayarlar…
menu-app-hide-nimbra = Nimbra’yı Gizle
menu-app-hide-others = Diğerlerini Gizle
menu-app-show-all = Tümünü Göster
menu-app-quit-nimbra = Nimbra’dan Çık

menu-file = Dosya
menu-file-new-message = Yeni İleti
menu-file-check-for-mail = Yeni Postaları Denetle
menu-file-print-conversation = Görüşmeyi Yazdır…
menu-file-print-this-message = Bu İletiyi Yazdır…
menu-file-close-window = Pencereyi Kapat

menu-edit = Düzen
menu-edit-cut = Kes
menu-edit-copy = Kopyala
menu-edit-paste = Yapıştır
menu-edit-select-all = Tümünü Seç
menu-edit-find-mail = Posta Bul
menu-edit-command-palette = Komut Paleti…

menu-view = Görüntü
menu-view-show-or-hide-sidebar = Kenar Çubuğunu Göster veya Gizle
menu-view-show-or-hide-list = Listeyi Göster veya Gizle
menu-view-original-formatting-or-reader = Özgün Biçim veya Okuyucu
menu-view-default-text-size = Varsayılan Metin Boyutu
menu-view-bigger-text = Daha Büyük Metin
menu-view-smaller-text = Daha Küçük Metin
menu-view-actual-size = Gerçek Boyut
menu-view-zoom-in = Yakınlaştır
menu-view-zoom-out = Uzaklaştır

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Görünüm
menu-appearance-system = Sistem
menu-appearance-light = Açık
menu-appearance-dark = Koyu
menu-appearance-switch-light-and-dark = Açık ve Koyu Arasında Geçiş Yap

menu-message = İleti
menu-message-reply = Yanıtla
menu-message-reply-all = Tümünü Yanıtla
menu-message-forward = İlet
menu-message-forward-as-attachment = Ek Olarak İlet
menu-message-mark-done = Bitti Olarak İşaretle
menu-message-mark-read-or-unread = Okundu veya Okunmadı Olarak İşaretle
menu-message-star = Yıldızla
menu-message-snooze = Ertele…
menu-message-move-to = Taşı…
menu-message-move-to-trash = Çöp Kutusuna Taşı
menu-message-report-spam = Spam bildir
menu-message-undo = Geri Al

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Pencere
menu-window-minimize = Küçült
menu-window-close-window = Pencereyi Kapat

menu-window-button-minimize = Küçült
menu-window-button-maximize = Büyüt
menu-window-button-restore = Geri yükle

menu-help = Yardım
menu-help-report-a-problem = Sorun Bildir…
menu-help-keyboard-shortcuts = Klavye Kısayolları
menu-help-release-notes = Sürüm Notları
menu-help-diagnostics = Tanılama…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Yeni İleti
menu-dock-inbox = Gelen Kutusu
menu-dock-starred = Yıldızlı
menu-dock-snoozed = Ertelenenler
menu-dock-drafts = Taslaklar
menu-dock-sent = Gönderilenler

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Bir komut, posta kutusu veya aranacak sözcükler yazın
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Klasör veya etiket
        [one] Klasör veya etiket
       *[other] { $n } görüşme için klasör veya etiket
    }
palette-move-to = Taşı…
palette-hide-images = Okuyucu görünümünde resimleri gizle
palette-show-images = Okuyucu görünümünde resimleri göster
palette-snooze = Ertele…
palette-all-inboxes = Tüm gelen kutuları
# Beside an account's row, dimmed.
palette-account = Hesap
# The last row while typing; $words is what was typed.
palette-search-mail = Postalarda “{ $words }” ara
palette-inbox = Gelen Kutusu
palette-spam = Spam
palette-new-folder = Yeni klasör…
palette-new-label = Yeni etiket…
# Group headings, shown in capitals.
palette-head-conversation = Bu görüşme
palette-head-commands = Komutlar
palette-head-go-to = Git
palette-head-mail = Posta
palette-head-recent = Son kullanılanlar
palette-head-move-to = Taşı
palette-head-everywhere = Her yerde
# The badge before the field in Move to.
palette-move-to-badge = Taşı
palette-nowhere = Henüz taşınacak bir yer yok.
palette-no-matches = Eşleşme yok
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Taşı
palette-enter-open = Aç
palette-enter-search = Ara
palette-enter-run = Çalıştır
palette-hint-navigate = Gezin
palette-hint-commands = Komutlar
palette-hint-close = Kapat
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = Kısayolu değiştir
palette-hint-remove = Kısayolu kaldır

menu-message-view-source = Kaynağı görüntüle
palette-view-source = Kaynağı görüntüle
palette-copy-source = Kaynağı kopyala

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = Komut Paleti
palette-results-a11y = Sonuçlar
palette-count-a11y =
    { $n ->
        [one] { $n } eşleşme
       *[other] { $n } eşleşme
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = { $account } hesabındaki { $folder } klasörüne taşınıyor…
palette-across-moved = { $account } hesabındaki { $folder } klasörüne taşındı. Geri alma yalnızca aslını geri getirir.
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
        [one] { $account } hesabındaki { $folder } klasörüne kopyalandı. Bu sırada bir şey değiştiği için aslı taşınmadı.
       *[other] { $account } hesabındaki { $folder } klasörüne kopyalandı. Bu sırada { $n } görüşme değiştiği için asılları taşınmadı.
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = { $account } hesabındaki { $folder } klasörüne taşındı. Aslı çöp kutusunda.
palette-across-failed = { $account } hesabına taşınmadı, aslı değişmedi: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = Bazı iletileri zaten { $account } hesabında.
palette-across-not-connected = { $account } bağlı değil.
palette-across-copy-badge = Kopyala
palette-across-copy-placeholder =
    { $n ->
        [0] Kopya için başka bir hesaptaki klasör
        [one] Kopya için başka bir hesaptaki klasör
       *[other] { $n } görüşmenin kopyaları için başka bir hesaptaki klasör
    }
palette-across-enter-copy = Kopyala
palette-across-copying = { $account } hesabındaki { $folder } klasörüne kopyalanıyor…
palette-across-copy-done = { $account } hesabındaki { $folder } klasörüne kopyalandı. Aslı olduğu yerde kalıyor.
palette-across-copy-failed = { $account } hesabına kopyalanmadı: { $why }
palette-across-into-placeholder = { $account } hesabındaki klasör
palette-across-menu-account = { $account } hesabına…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = Bu görüşmede gönderilmemiş bir taslak var. Önce onu gönderin veya silin ya da görüşmeyi kopyalayın.
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = Bu görüşmede taşınacak veya kopyalanacak ileti yok.
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
        [one] Biri { $account } hesabında, diğerleri olduğu gibi kaldı: { $why }
       *[other] { $n } görüşme { $account } hesabında, diğerleri olduğu gibi kaldı: { $why }
    }
