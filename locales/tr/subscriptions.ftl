# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Abonelikler
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Abonelikleri yönet
subscriptions-reading = Postalarınız inceleniyor…
subscriptions-none = Bu bilgisayarda tutulan postalarda bülten yok.
subscriptions-counted-since = { $date } tarihinden beri bu bilgisayarda Nimbra’da açtıklarınızı sayar. Açılmadan okundu olarak işaretlenen e-posta sayılmaz.

## The page's parts

subscriptions-by-hand = Elle tamamlanacaklar
subscriptions-waiting = Sürüyor
subscriptions-left = Abonelikten çıkıldı
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } / { $n }
subscriptions-still = Hâlâ abone
subscriptions-left-before = Daha önce çıkılanlar
subscriptions-senders = { $n } gönderen

## The senders, to tick

subscriptions-pick = Bırakmak istediklerinizi işaretleyin.
subscriptions-picked = { $n } seçildi
subscriptions-pick-none = Tüm işaretleri kaldır
# A button: ticks every sender with no email opened in Nimbra on this computer.
subscriptions-pick-unopened = Burada açılmayan { $n } göndereni işaretle
# Under a sender's name: how many emails, and the account they come to.
subscriptions-row = { $n } e-posta · { $account }
# How many of a sender's emails were opened, under a bar.
subscriptions-never = Hiç açılmadı
subscriptions-some = { $opened } / { $n }
subscriptions-not-counted = Henüz sayılmadı
subscriptions-keep = Tut
subscriptions-kept = Tutuldu

## The bar at the bottom

subscriptions-picked-senders = { $n } gönderen seçildi
subscriptions-ask = { $n } gönderenin aboneliğinden çıkılsın mı?
subscriptions-ask-now = { $n } istek hemen gönderilir.
# Those that only take it on their website or by email.
subscriptions-ask-hand = { $n } tanesini elle tamamlamanız gerekir.
subscriptions-archive =
    { $n ->
        [one] Gelen kutunuzdaki { $n } görüşmesini de arşivle
       *[other] Gelen kutunuzdaki { $n } görüşmesini de arşivle
    }
# How many senders have answered, of all those asked.
subscriptions-answers = { $n } / { $all } yanıt

## What came of it, beside a sender

subscriptions-sent = İstek gönderildi
subscriptions-accepted = İstek kabul edildi
subscriptions-done-by-hand = Elle yapıldı
subscriptions-watch = Üç gün sonra hâlâ yazan bir gönderen yeniden en üste çıkar.

## To finish by hand: why, and the buttons

subscriptions-why-page = Yalnızca web sitesinden yapılabiliyor
subscriptions-why-email = Yalnızca e-postayla yapılabiliyor
subscriptions-why-refused = Otomatik isteği reddetti
subscriptions-why-unreached = Nimbra ulaşamadı
subscriptions-why-unsure = Nimbra yanıt gelmeden kapandı
subscriptions-why-still-writes = Çıktıktan sonra hâlâ yazıyor
subscriptions-opened-page = Sayfasını açtınız. Tamamlandı mı?
subscriptions-opened-email = E-postayı hazırladınız. Gönderildi mi?
subscriptions-open-page = Sayfasını aç
subscriptions-reopen-page = Yeniden aç
subscriptions-prepare-email = E-postayı hazırla
subscriptions-again = Yeniden dene
subscriptions-done = Tamamlandı
subscriptions-stay = { $name } aboneliğini sürdür

## Once all have answered, when the page is closed

subscriptions-left-many = { $n } gönderen isteğinizi kabul etti.
subscriptions-not-left-many = Abonelikler’de elle tamamlanacak { $n } gönderen kaldı.
