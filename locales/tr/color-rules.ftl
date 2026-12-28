# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Renk: { $color }

## The colors

color-rules-red = kırmızı
color-rules-orange = turuncu
color-rules-yellow = sarı
color-rules-green = yeşil
color-rules-teal = deniz mavisi
color-rules-blue = mavi
color-rules-purple = mor
color-rules-pink = pembe

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Bunun gibi postaları renklendir…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Postaları renklendir
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Hangi postalar renklendirilsin
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = Gönderen: { $address }
color-rules-from-domain = Şu alan adındaki herkes: { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = Bu konuyla…
# The name of that field, and its hint while it is empty.
color-rules-subject = Konudaki sözcükler
# Over the eight colors.
color-rules-color = Renk
# Opens the full form for a rule.
color-rules-more = Diğer seçenekler…
color-rules-add = Kural ekle
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Kuralı güncelle
color-rules-update-note = Bu, zaten var olan bir kuralınızı günceller, açar ve en üste taşır.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = Postalar nasıl seçilsin
color-rules-form = Form
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = Yeni renk kuralı
color-rules-title-edit = Renk kuralını düzenle
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Arama söz dizimi
# Over the conditions: mail has to meet every one of them.
color-rules-all = Bunların tümüne uysun
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Koşul { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = Neye bakılacağı
color-rules-match-a11y = Nasıl eşleşeceği
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Gönderenin alan adı
color-rules-field-sender = Gönderen
color-rules-field-subject = Konu
color-rules-field-label = Etiket
color-rules-field-attachment = Ek
# Whether the mail is unread or read.
color-rules-field-status = Durum
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = şu
color-rules-is-not = şu değil
# Between "Subject" and words in it.
color-rules-contains = şunu içeriyor
color-rules-contains-not = şunu içermiyor
# After "Attachment": the mail has one, or has none.
color-rules-has = var
color-rules-has-none = yok
# After "Status": the mail is unread, or is read.
color-rules-unread = okunmamış
color-rules-read = okunmuş
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = ad@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Bir etiket seçin
color-rules-no-labels = Henüz etiket yok
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Adresin tamamını yazın, örneğin ad@example.com. Bir alan adındaki herkes için “Gönderenin alan adı” seçeneğini seçin.
# Under a domain that is not one.
color-rules-not-a-domain = Tek bir alan adı yazın, örneğin example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = { $n }. koşulu kaldır
color-rules-add-condition = Koşul ekle
# Over the field for search text, and its name.
color-rules-same-syntax = Aramayla aynı söz dizimi
# Under that field.
color-rules-search-unread = Bu, arama olarak okunamıyor, bu yüzden kaydedilemez.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Arama metni ad ve adreslerin parçalarıyla da eşleşir, bu yüzden formdan daha çok postayı renklendirebilir.
color-rules-search-never = Bunun bir bölümü listeden denetlenemiyor, bu yüzden bu kural hiçbir şeyi renklendirmez.
color-rules-search-later = Bazı satırlar rengini ancak iletileri yüklenince alır.
color-rules-search-partial = Düz sözcükler iletinin tamamında değil, kişilerde, konularda ve önizlemelerde aranır.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Önizleme, zaten listenizde olan postalardan
# In their place when no conversation in the list matches.
color-rules-preview-none = Bu listede henüz eşleşen bir şey yok.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = Bu, aynı postalarla eşleşen başka bir kuralın yerini alır.
color-rules-save = Kuralı kaydet

## Settings › Appearance › Color rules

settings-color-rules = Renk kuralları
# Over the list of rules. The highest is the first in the list.
color-rules-order = Birden çok kural eşleştiğinde en üstteki geçerli olur.
# In place of the list while there are no rules.
color-rules-empty = Postalara, kimin gönderdiğine veya ne hakkında olduğuna göre bir arka plan rengi verin.
color-rules-new = Yeni kural
# The button on a rule in the list, which opens the full form.
color-rules-edit = Düzenle
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Sil…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Bu renk kuralı silinsin mi?
color-rules-delete-confirm = Kuralı sil

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] Gönderenin alan adı { $domain }
       *[later] gönderenin alan adı { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] Gönderenin alan adı { $domain } değil
       *[later] gönderenin alan adı { $domain } değil
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] Gönderen { $address }
       *[later] gönderen { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] Gönderen { $address } değil
       *[later] gönderen { $address } değil
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] Konu “{ $text }” içeriyor
       *[later] konu “{ $text }” içeriyor
    }
color-rules-words-subject-not =
    { $place ->
        [first] Konu “{ $text }” içermiyor
       *[later] konu “{ $text }” içermiyor
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] Etiket { $label }
       *[later] etiket { $label }
    }
color-rules-words-label-not =
    { $place ->
        [first] Etiket { $label } değil
       *[later] etiket { $label } değil
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Eki var
       *[later] eki var
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Eki yok
       *[later] eki yok
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] Okunmamış
       *[later] okunmamış
    }
color-rules-words-read =
    { $place ->
        [first] Okunmuş
       *[later] okunmuş
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } ve { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
