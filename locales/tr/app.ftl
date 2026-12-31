# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Görüntüle
app-cancel = Vazgeç
app-settings-window = Ayarlar

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra, oturum bilginizi { -secrets } üzerinden okuyamadı. Hiçbir şey silinmedi ve oturumunuz hâlâ açık. Yeniden deneyin ve { $os ->
        [linux] masaüstünüz
       *[other] { -os }
    } sorarsa erişime izin verin.
app-keychain-waiting = { $os ->
        [linux] Masaüstünüz
       *[other] { -os }
    } parolanızı veya izninizi istiyor olabilir; belki başka bir pencerenin arkasında. Nimbra yanıt alır almaz devam eder.
app-store-unavailable = Nimbra bu { -device } üzerinde tuttuklarını açamadı. Hiçbir şey silinmedi. { $os ->
        [macos] Anahtar Zinciri’ne
        [windows] Kimlik Bilgileri Yöneticisi’ne
       *[linux] Anahtarlığa
    } erişime izin verin ve Nimbra’yı yeniden açın.
app-keyring-unavailable = Nimbra oturum açma bilgilerinizi saklayamıyor veya okuyamıyor: anahtarlık başlamadı. GNOME Keyring, KWallet ya da KeePassXC gibi Secret Service sunan bir anahtarlık kurun veya başlatın, sonra yeniden deneyin.

## Mailbox names, as titles.

app-view-all-inboxes = Tüm gelen kutuları
app-view-inbox = Gelen Kutusu
app-view-primary = Kişiler
app-view-updates = Bildirimler
app-view-promotions = Bültenler
app-view-social = Sosyal
app-view-other = Diğer
app-view-starred = Yıldızlı
app-view-snoozed = Ertelenenler
app-view-reminders = Anımsatıcılar
app-view-screener = Gatekeeper
app-view-scheduled = Planlananlar
app-view-files = Dosyalar
app-view-drafts = Taslaklar
app-view-sent = Gönderilenler
app-view-done = Bitenler
app-view-all-mail = Tüm Postalar
app-view-archive = Arşiv
app-view-important = Önemli
app-view-spam = Spam
app-view-trash = Çöp Kutusu
# Settings › Appearance › Mailbox names: what Apple Mail (junk) and Outlook (the others) call
# Spam, Sent and Trash. Use the words those apps have in your language.
app-view-junk = İstenmeyen
app-view-junk-email = Gereksiz E-posta
app-view-sent-items = Gönderilmiş Öğeler
app-view-deleted-items = Silinmiş Öğeler
app-view-search = Arama
# A label whose name is not known yet.
app-view-label = Etiket
app-view-blocked = Engellenenler

## Search fields.

app-search-placeholder = Postalarda ara
app-finder-placeholder = Postalarda, kişilerde ve konularda ara
app-palette-placeholder = Bir komut, posta kutusu veya aranacak sözcükler yazın
app-label-name = Etiket adı

## Notices.

app-list-changed = Liste bu arada değişti, bu yüzden hiçbir şey yapılmadı.
# { $whose } is the account’s address.
app-other-sign-in-expired = { $whose } hesabının oturumu sona erdi. Yeniden bağlanmak için o hesaba geçin.
app-another-sign-in-expired = Başka bir hesabın oturumu sona erdi. Yeniden bağlanmak için o hesaba geçin.
app-portable-unguarded = Nimbra bu sürücüdeki klasörlerini yalnızca size özel yapamadı. Bu bilgisayarı kullanan diğer kişiler onları açıp değiştirebilir.
app-microsoft-expired = Microsoft oturumunuz sona erdi. Devam etmek için yeniden oturum açın.
app-password-refused = Sunucu artık bu hesabın parolasını kabul etmiyor. Devam etmek için yeniden oturum açın.
app-token-refused = Sunucu artık bu hesabın API belirtecini kabul etmiyor. Devam etmek için yeniden oturum açın.
app-google-expired = Google oturumunuz sona erdi. Devam etmek için yeniden bağlanın.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Kalıcı olarak silinsin mi?
       *[other] { $n } görüşme kalıcı olarak silinsin mi?
    }
app-delete-forever-body = Sunucudan kalıcı olarak silinirler. Bu işlem geri alınamaz.
app-delete-forever = Kalıcı olarak sil
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = { $name } uygulamasına izin verilsin mi?
app-allow-assistant-body = { $name }, Nimbra’nın asistan araçlarını kullanmak istiyor. Yalnızca Ayarlar › MCP asistanları bölümünde açtığınız hesaplara erişebilir ve bir şey gönderilmeden önce Nimbra size sorar. Okuduğu postalar o asistanın sağlayıcısına gider.
app-allow-assistant = İzin ver
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = { $name } adına gönderilsin mi?
app-assistant-send-body = { $name } bu iletiyi { $account } adresinden yazdı. Olduğu gibi gönderin ya da önce düzenleyin. Gönderdikten sonra birkaç saniye boyunca yine de geri alabilirsiniz.
app-assistant-send = Gönder
app-assistant-edit = Düzenle
app-assistant-send-new = yeni
app-assistant-send-from = Kimden
app-assistant-send-to = Kime
app-assistant-send-cc = Bilgi
app-assistant-send-bcc = Gizli
app-assistant-send-subject = Konu
app-assistant-send-files = Dosyalar
app-assistant-delete-title = Bu taslak silinsin mi?
app-assistant-send-unknown = { $people } adresine daha önce hiç yazmadınız.
app-assistant-send-in = { $n } sn içinde gönderiliyor
app-assistant-sending = { $name } adına gönderiliyor…
app-assistant-unsent = Gönderilmedi. Taslak hâlâ Taslaklar’da.
# Edit was pressed on an assistant's message while another one is being written in Nimbra.
app-assistant-edit-busy = Önce Nimbra’da açık olanı bitirin ya da kapatın, sonra bu iletiyi düzenleyin.
# Edit was pressed on it, but its draft had been changed meanwhile: the composer shows that one.
app-assistant-edit-changed = Bu taslak bu arada değişti. Şu anki hâli burada; sohbette yaptığınız değişiklikler yok.
# In the command palette, while an assistant's question waits in its own window: goes to it.
app-assistant-answer = Asistanın sorusunu yanıtla
# How many people a message goes to, over a list too long to show whole. { $n } is 4 or more.
app-assistant-send-people = { $n } alıcı
app-assistant-filter-title = { $name } bir filtre ekleyebilsin mi?
app-assistant-filter-body = { $name }, { $account } hesabına bu filtreyi eklemek istiyor. Bundan sonra oradaki yeni postaları düzenler. Ayarlar › Filtreler bölümünden değiştirebilirsiniz.
app-assistant-filter-delete-title = { $name } bir filtreyi silebilsin mi?
app-assistant-filter-delete-body = { $name }, { $account } hesabından bu filtreyi silmek istiyor. Zaten düzenlediği postalar oldukları yerde kalır.
# An assistant asks to set up a smart mailbox or change a setting, which is shown below.
# { $name } is the assistant.
app-assistant-smart-title = { $name } bir akıllı posta kutusu ekleyebilsin mi?
app-assistant-smart-body = { $name }, kenar çubuğuna bu akıllı posta kutusunu eklemek istiyor. Bu kutu postaları yalnızca listeler, hiçbir şeyi taşımaz.
app-assistant-smart-add = Akıllı posta kutusu ekle
app-assistant-smart-change-title = { $name } bir akıllı posta kutusunu değiştirebilsin mi?
# { $mailbox } is the name it has now.
app-assistant-smart-change-body = { $name }, “{ $mailbox }” kutusunu aşağıdaki gibi değiştirmek istiyor.
app-assistant-smart-delete-title = { $name } bir akıllı posta kutusunu silebilsin mi?
app-assistant-smart-delete-body = { $name } bu akıllı posta kutusunu silmek istiyor. Listelediği postalar oldukları yerde kalır.
# Before what else a smart mailbox lists: "Include messages from Trash".
app-assistant-smart-also = Ayrıca
app-assistant-change = Değiştir
app-assistant-setting-title = { $name } bir ayarı değiştirebilsin mi?
app-assistant-setting-body = { $name } bu ayarı değiştirmek istiyor. Ayarlar bölümünden eski haline getirebilirsiniz.
app-assistant-setting = Ayar
app-assistant-setting-now = Şimdi
# Before the value the setting would have.
app-assistant-setting-then = Yeni değer
app-assistant-setting-on = Açık
app-assistant-setting-off = Kapalı
app-assistant-suggest-title = { $name } bu taslakta değişiklik önerebilsin mi?
app-assistant-suggest-body = { $name }, { $account } hesabındaki “{ $subject }” için değişiklik önermek istiyor. Değişiklikleri iletide kabul eder veya reddedersiniz. Nimbra’dan çıkana kadar bu taslağa yazdıklarınızı okuyabilir ve yeniden öneride bulunabilir.
app-assistant-settings-title = { $n ->
        [1] { $name } bir ayarı değiştirebilsin mi?
       *[other] { $name } { $n } ayarı değiştirebilsin mi?
    }
app-assistant-settings-body = { $n ->
        [1] { $name } bu ayarı değiştirmek istiyor. Ayarlar bölümünden eski haline getirebilirsiniz.
       *[other] { $name } bu ayarların tümünü birlikte değiştirmek istiyor. Ayarlar bölümünden eski haline getirebilirsiniz.
    }
# A setting's value now, then the one an assistant would give it: "Off → On".
app-assistant-settings-change = { $from } → { $to }
# In place of a value: there is none, such as an action with no keys.
app-assistant-settings-none = Hiçbiri
# A keyboard shortcut an assistant would change. $action is what it does ("Archive").
app-assistant-settings-shortcut = Kısayol: { $action }
app-assistant-settings-hide-sidebar = Kenar çubuğunu gizle
app-assistant-settings-hidden-mailboxes = Gizli posta kutuları
app-full-access-title = Bir izin daha
app-full-access-body = Kalıcı olarak silmek için Google’ın tam posta erişimi gerekir; Nimbra bunu gerekene kadar istemez. İzin vermeniz için Google tarayıcınızda açılır; siz izin verene kadar hiçbir şey silinmez.
app-full-access-continue = Tarayıcıda devam et
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Spam boşaltılsın mı?
       *[trash] Çöp Kutusu boşaltılsın mı?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Spam’deki her şey sunucudan kalıcı olarak silinir. Bu işlem geri alınamaz.
           *[other] Spam’deki her şey, { $n } hesabın tümünde, sunucudan kalıcı olarak silinir. Bu işlem geri alınamaz.
        }
       *[trash] { $n ->
            [one] Çöp Kutusu’ndaki her şey sunucudan kalıcı olarak silinir. Bu işlem geri alınamaz.
           *[other] Çöp Kutusu’ndaki her şey, { $n } hesabın tümünde, sunucudan kalıcı olarak silinir. Bu işlem geri alınamaz.
        }
    }
app-empty-bin = { $bin ->
        [spam] Spam’i boşalt
       *[trash] Çöp Kutusu’nu boşalt
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = “{ $name }” silinsin mi?
app-delete-folder-body = Bu, hesabın sunucusundaki bir klasör: içindeki postalarla birlikte silinir.
app-delete-label-body = Etiket Gmail’den kaldırılır. Etiketin olduğu postalar yerinde kalır.
# A label of a JMAP account (Fastmail): its server, not Gmail. “Done” is app-view-done.
app-delete-jmap-label-body = Etiket posta sunucunuzdan kaldırılır. Yalnızca bu etikette olan postalar Bitenler’e taşınır; diğerleri yerinde kalır.
app-delete-proton-label-body = Etiket Proton Mail’den kaldırılır. Etiketin olduğu postalar yerinde kalır.
app-delete-proton-folder-body = Klasör Proton Mail’den kaldırılır. İçindeki postalar “Tüm Postalar”da kalır.
# A tag of an IMAP account (a keyword on its messages).
app-delete-tag-body = İşaret, posta sunucunuzdaki postalardan kaldırılır. Postalar yerinde kalır.
app-delete-folder = Klasörü sil
app-delete-label = Etiketi sil
app-delete-tag = İşareti sil
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Bu hesaptan kaldırılır:
       *[other] { $n } hesapta var. Kaldırılacak olanları seçin:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Yeniden oturum aç
app-status-sign-in = Oturum aç
app-status-microsoft-ended = Microsoft bu hesabın oturumunu sonlandırdı. Yeniden oturum açmanız için Nimbra, Microsoft’u tarayıcınızda açar.
app-status-waiting-microsoft = Microsoft bekleniyor
app-status-waiting-google = Google bekleniyor
app-status-finish-in-browser = Oturum açmayı tarayıcınızda tamamlayın, sonra buraya dönün.
app-status-google-app-password = Google artık bu hesabın uygulama parolasını kabul etmiyor. Yeni bir parolayla yeniden oturum açın.
app-status-jmap-password = Sunucu artık bu hesabın parolasını kabul etmiyor. Yeniden oturum açın veya sunucu sunuyorsa bir uygulama parolası ya da API anahtarı kullanın.
app-status-jmap-token = Sunucu artık bu hesabın API belirtecini kabul etmiyor. Yeni bir belirteçle yeniden oturum açın.
app-status-own-servers = Posta sunucusu artık bu hesabın parolasını kabul etmiyor. Yeniden oturum açın veya hesapta iki adımlı oturum açma varsa bir uygulama parolası kullanın.
app-status-connect = Gelen kutunuzu bağlayın
app-status-first-gmail = Gmail’i Google Hesabınızdan bir uygulama parolasıyla ya da başka herhangi bir adresi ekleyin. Postalarınız bu { -device } üzerinde, şifrelenmiş olarak kalır.
app-status-add-gmail = Gmail ekle
app-status-google = Nimbra, oturum açmanız için Google’ı tarayıcınızda açar. Postalarınızı okuyabilir, arşivleyebilir ve yazdıklarınızı gönderebilir. Postaları kalıcı olarak silmek için önce Google’dan izniniz istenir.
app-status-connect-gmail = Gmail’i bağla
app-status-failed = Bir sorun oluştu
app-status-try-again = Yeniden dene
app-status-waiting-secrets = { $os ->
        [macos] Anahtar Zinciri bekleniyor
        [windows] Kimlik Bilgileri Yöneticisi bekleniyor
       *[linux] Anahtarlık bekleniyor
    }
app-status-fetching = Gelen kutunuz alınıyor
app-status-few-seconds = Bu birkaç saniye sürer.
app-welcome-private = Nimbra, sağlayıcınızla oturum açar. Postalarınız bu { -device } üzerinde, şifrelenmiş olarak kalır.
app-status-other-address = Başka bir adres kullan
app-google-before = Daha önce Google ile oturum açtınız mı?
app-use-google-sign-in = Google ile oturum aç
app-google-stuck = Google’ın sayfasında mı takıldınız?
app-use-app-password = Uygulama parolası kullan

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Bildirimler çalışıyor.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] { $n } yeni ileti daha
       *[other] { $n } yeni ileti daha
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Henüz yanıt yok
app-mailbox-back-from-snooze = Ertelemeden döndü
# An account whose server has stopped answering, or several ("Work, Home +1"); { $time }
# is when it last answered: "9:41 PM", with the date when not today.
app-mailbox-last-updated = { $account }: son güncelleme { $time }
# The same, when it has not answered since Nimbra started.
app-mailbox-not-checked = { $account }: yeni e-postalar denetlenemedi
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Taslak silinmedi: { $error }
app-mailbox-account-offline = Bu hesap çevrimdışı. Değişiklik, hesap geri geldiğinde yapılır.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Posta göndermek için bir hesap ekleyin veya bunun yerine raporu kopyalayın.
app-diagnostics-composing = Yazdığınız iletiyi bitirin veya kapatın, sonra yeniden deneyin.
app-diagnostics-not-opened = İleti açılamadı. Bunun yerine raporu kopyalayın.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Ne oldu ve o sırada ne yapıyordunuz?{"\u000A"}{"\u000A"}{"\u000A"}Tanılama raporu ektedir. Raporda posta, adres veya parola yoktur.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Bu Mac’teki kişilerden adres önerir, aramada kişileri bulur ve fotoğraflarını gösterir. Hiçbir yere bir şey gönderilmez.
app-contacts-restricted = Apple Kişiler bu Mac’te kullanılamıyor.
app-contacts-denied = Nimbra’nın kişilerinizi okumasına izin verilmiyor. Sistem Ayarları’ndan izin verebilirsiniz.
app-contacts-not-asked = Nimbra’nın kişilerinizi okumak için izninize ihtiyacı var.
app-contacts-waiting = macOS’in sizden erişim istemesi bekleniyor.
app-contacts-not-read = Kişileriniz okunamadı.
app-contacts-reading = Kişileriniz okunuyor.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Bu Mac’te e-posta adresi olan kişi yok.
        [one] E-posta adresi olan { $count } kişi.
       *[other] E-posta adresi olan { $count } kişi.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Tutulan en eski: { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Posta sayılıyor: şimdiye kadar { $count } görüşme
       *[other] Posta sayılıyor: şimdiye kadar { $count } görüşme
    }
# With conversations off, after the conversations: their messages one by one, listed
# before they download. { $n } is the count, for the plural; { $count } is the same
# count as shown ("12,350").
app-kept-listing-messages = { $n ->
        [one] İletiler listeleniyor: şimdiye kadar { $count } ileti
       *[other] İletiler listeleniyor: şimdiye kadar { $count } ileti
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Posta indiriliyor: { $count } görüşme kaldı
       *[other] Posta indiriliyor: { $count } görüşme kaldı
    }
app-kept-paused-offline = Çevrimdışısınız
app-kept-paused-signed-out = Oturum kapatıldı. Devam etmek için yeniden oturum açın
app-kept-paused-slow-down = Sunucu yavaşlamayı istedi
app-kept-paused-no-answer = Sunucu yanıt vermiyor
app-kept-paused-daily-limit = Günlük indirme sınırına ulaşıldı
app-kept-paused-retry = { $why }. { $time } itibarıyla yeniden denenecek
app-kept-paused-retry-day = { $why }. { $when } yeniden denenecek

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = İndirilenler

## The loading screen, while the first load waits for the server.

app-loading-slow = Posta sunucusunun yanıtı biraz zaman alıyor: büyük bir posta kutusu ilk seferde birkaç dakika sürebilir. Nimbra kendiliğinden denemeye devam eder; sizin bir şey yapmanız gerekmez.
app-loading-rate-limited = Posta hizmeti, Nimbra’dan bir süre yavaşlamasını istedi. Kendiliğinden denemeye devam eder; sizin bir şey yapmanız gerekmez.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit), under app-cooldown-title. { $account } is its
# address.
app-cooldown-card = Posta hizmetinin sınırına ulaşıldı: { $account }
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = { $time } sonra yeniden denenecek
# The same, once the wait is over and it is being checked.
app-cooldown-now = Yeniden deneniyor…
# The card's title, and the notification when that starts.
app-cooldown-title = Eşitleme duraklatıldı
app-cooldown-body = { $account } posta hizmetinin sınırına ulaştı. Nimbra { $time } sonra kendiliğinden yeniden dener.

## For screen readers: the main window's panes.

# The list of conversations beside the sidebar.
app-list-a11y = Görüşmeler
app-file-window-failed = Dosya penceresi açılamadı: { $error }
