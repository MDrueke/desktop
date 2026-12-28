# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Yeni alan
# Before there are Spaces: the switcher's one item, standing for every account (its tooltip,
# then what screen readers say), and the one row of its right-click menu.
spaces-home = Ana sayfa
spaces-home-a11y = Ana sayfa, tüm hesaplar
spaces-hide-switcher = Alan değiştiriciyi gizle
# The name of the Space the other accounts are in when the first Space is made.
spaces-first-name = Kişisel
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Alan { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Hesap yok
        [one] { $n } hesap
       *[other] { $n } hesap
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = İş
spaces-sample-side = Yan proje
palette-deliver-sample = Örnek posta teslim et

## New Space and Edit Space

spaces-new-title = Yeni alan
spaces-edit-title = Alanı düzenle
spaces-name-placeholder = Ad
spaces-icon = Simge
spaces-color = Renk
spaces-accounts = Hesaplar
spaces-accounts-note = İşaretli hesaplar kendi alanlarından buraya taşınır.
spaces-create = Oluştur
spaces-save = Kaydet

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = { $name } alanını kendinize göre yapın.
spaces-empty-list = Bu alanda henüz hesap yok.
spaces-empty-sidebar = Henüz hesap yok
spaces-empty-line = Bir alanın, diğer alanlarınızdan ayrı kendi gelen kutusu, araması ve Kimden menüsü vardır. Bir hesap ekleyin ya da buraya bir hesap taşıyın.
spaces-empty-add = Hesap ekle
spaces-empty-move-heading = Ya da buraya bir hesap taşıyın
spaces-empty-move = Buraya taşı
spaces-empty-move-a11y = { $address } hesabını { $space } alanına taşı
spaces-empty-show-all = { $n } hesabın tümünü göster
spaces-empty-keys = Alanlar arasında { $first } – { $last } ile geçin

## A Space's right-click menu

spaces-menu-rename = Yeniden adlandır…
spaces-menu-icon = Simge
spaces-menu-color = Renk
spaces-menu-mute = Bildirimleri sessize al
spaces-menu-unmute = Bildirimlerin sesini aç
spaces-menu-badge-hide = Sayıdan gizle
spaces-menu-badge-show = Sayıda göster
spaces-menu-delete = Alanı sil…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, { $n } okunmamış
       *[other] { $name }, { $n } okunmamış
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, { $n } okunmamış, sessizde
       *[other] { $name }, { $n } okunmamış, sessizde
    }
# The handle a row is dragged by.
spaces-reorder = Yeniden sırala
spaces-color-none = Renk yok
spaces-color-red = Kırmızı
spaces-color-orange = Turuncu
spaces-color-yellow = Sarı
spaces-color-green = Yeşil
spaces-color-mint = Nane
spaces-color-teal = Deniz mavisi
spaces-color-blue = Mavi
spaces-color-purple = Mor
spaces-color-pink = Pembe
spaces-color-gray = Gri
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Harf
spaces-icon-house = Ev
spaces-icon-briefcase = Evrak çantası
spaces-icon-user = Kişi
spaces-icon-users = Kişiler
spaces-icon-heart = Kalp
spaces-icon-star = Yıldız
spaces-icon-rocket = Roket
spaces-icon-code = Kod
spaces-icon-book-open = Kitap
spaces-icon-sparkles = Pırıltılar
spaces-icon-layers = Katmanlar
spaces-icon-zap = Şimşek
spaces-icon-mail = Posta
spaces-icon-palette = Palet

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = “{ $name }” silinsin mi?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = Hesapları şuraya taşınır: { $first }. Hiçbir posta silinmez.
spaces-delete-confirm = Alanı sil

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Alana git: { $name }
shortcuts-action-next-space = Sonraki alan
shortcuts-action-prev-space = Önceki alan
shortcuts-fixed-go-space = Bir alana git

## Settings › Spaces

settings-tab-spaces = Alanlar
# Before there are Spaces: what they are, under the page's title.
settings-spaces-lede = İşi ve özel hayatı ayrı tutun: Bir alan hesaplarınızı gruplar ve kenar çubuğu bir seferde birini gösterir.
settings-spaces-point-inbox = Kendi gelen kutusu
settings-spaces-point-inbox-detail = Kenar çubuğu, Tüm gelen kutuları, arama ve Kimden menüsü yalnızca alanın hesaplarını gösterir.
settings-spaces-point-switch = Anında geçiş
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-point-switch-detail = Kenar çubuğunun altından, { $first } ile { $last } arasındaki tuşlarla ya da iki parmakla kaydırarak.
settings-spaces-point-mute = Sessizdeyken sakin
settings-spaces-point-mute-detail = Sessizdeki bir alan bildirim göndermez ve sayı göstermez, yalnızca gri bir nokta gösterir.
# Beside New Space.
settings-spaces-new-note = Hesaplarını oluştururken seçin. Diğerleri olduğu gibi kalır.
# With Spaces: beside the switcher at the top of the page. { $first } and { $last } as above.
settings-spaces-intro-short = Her alanın kendi gelen kutusu, araması ve Kimden menüsü vardır. Kenar çubuğunun altından, { $first } ile { $last } arasındaki tuşlarla ya da iki parmakla kaydırarak geçiş yapın.
settings-spaces-switcher = Alan değiştiriciyi gösterin
settings-spaces-switcher-detail = Henüz bir alan oluşturmadan önce de kenar çubuğunun altında görünür.
# The same setting while there are Spaces: then the switcher always shows.
settings-spaces-switcher-detail-on = Bir veya daha fazla alan varken her zaman görünür. Kapalıyken, hiç alan yokken gizlenir.
settings-spaces-count =
    { $n ->
        [0] Hesap yok
        [one] { $n } hesap
       *[other] { $n } hesap
    }
settings-spaces-muted = Sessizde
settings-spaces-off-badge = Sayıda değil
settings-spaces-empty = Hesapları buraya sürükleyin.

## An account's page in Settings › Accounts

settings-account-space = Alan
settings-account-space-detail = Postaları yalnızca bu alan açıkken görünür.
