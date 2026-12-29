# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = SON ARAMALAR
search-tips = ARAMA İPUÇLARI
search-people = KİŞİLER
search-conversations = GÖRÜŞMELER
search-places = KLASÖRLER VE ETİKETLER

# Empties the list of recent searches.
search-clear-recent = Tümünü temizle
search-forget-recent = Son aramalardan kaldır

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Birinden gelen
search-tip-subject = Konuda
search-tip-in = Bir klasör ya da etikette
search-tip-attachment = Ekli olanlar
search-tip-note = Notlu
search-tip-unread = Yalnızca okunmamışlar
search-tip-after = Bir tarihten itibaren: 2026, 2026-03-15, Mart 2026
search-tip-combine = Bir kelimeyi hariç tut ya da ikisinden birini bul
search-tip-combine-words = -kelime  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = “{ $query }” için tüm sonuçlar
# Tooltip on a person found.
search-person-tip = Bu kişiyle yazışılan tüm postalar

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = “{ $query }” için sonuç yok

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = “{ $query }” için 1 sonucu gör
search-see-count =
    { $n ->
        [one] “{ $query }” için { $count } sonucun tümünü gör
       *[other] “{ $query }” için { $count } sonucun tümünü gör
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] “{ $query }” için yaklaşık { $count } sonucun tümünü gör
       *[other] “{ $query }” için yaklaşık { $count } sonucun tümünü gör
    }
search-see-all = “{ $query }” için tüm sonuçları gör

search-nothing-yet = Burada henüz bir şey yok. Tüm sonuçları görmek için Return tuşuna basın.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Tüm hesaplar
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Tüm postalarda ara
search-searching = E-postalarda aranıyor
search-clear = Temizle

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Gezin
search-hint-open = Aç
search-hint-account = Hesap
search-hint-close = Kapat
search-trash-and-spam = Çöp kutusu ve spam
search-trash-and-spam-tip = Çöp kutusunda ve spamde de ara

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Postalarda ara
search-results-a11y = Sonuçlar
search-count-a11y =
    { $n ->
        [one] { $n } görüşme bulundu
       *[other] { $n } görüşme bulundu
    }
