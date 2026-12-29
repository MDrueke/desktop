# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = 顏色：{ $color }

## The colors

color-rules-red = 紅色
color-rules-orange = 橙色
color-rules-yellow = 黃色
color-rules-green = 綠色
color-rules-teal = 藍綠色
color-rules-blue = 藍色
color-rules-purple = 紫色
color-rules-pink = 粉紅色

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = 為這類郵件上色…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = 為郵件上色
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = 要上色的郵件
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = 來自 { $address }
color-rules-from-domain = 來自 { $domain } 的任何人
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = 包含此主旨…
# The name of that field, and its hint while it is empty.
color-rules-subject = 主旨中的字詞
# Over the eight colors.
color-rules-color = 顏色
# Opens the full form for a rule.
color-rules-more = 更多選項…
color-rules-add = 加入規則
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = 更新規則
color-rules-update-note = 這會更新你已有的規則，將它開啟並移到最上方。

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = 選擇郵件的方式
color-rules-form = 表單
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = 新增顏色規則
color-rules-title-edit = 編輯顏色規則
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = 搜尋語法
# Over the conditions: mail has to meet every one of them.
color-rules-all = 符合以下所有條件
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = 條件 { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = 檢查項目
color-rules-match-a11y = 比對方式
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = 寄件人網域
color-rules-field-sender = 寄件人
color-rules-field-subject = 主旨
color-rules-field-label = 標籤
color-rules-field-attachment = 附件
# Whether the mail is unread or read.
color-rules-field-status = 狀態
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = 是
color-rules-is-not = 不是
# Between "Subject" and words in it.
color-rules-contains = 包含
color-rules-contains-not = 不包含
# After "Attachment": the mail has one, or has none.
color-rules-has = 有
color-rules-has-none = 沒有
# After "Status": the mail is unread, or is read.
color-rules-unread = 未讀
color-rules-read = 已讀
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = name@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = 選擇標籤
color-rules-no-labels = 還沒有標籤
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = 請輸入完整的地址，例如 name@example.com。若要包括某個網域的所有人，請選擇「寄件人網域」。
# Under a domain that is not one.
color-rules-not-a-domain = 請輸入一個網域，例如 example.com。
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = 移除條件 { $n }
color-rules-add-condition = 加入條件
# Over the field for search text, and its name.
color-rules-same-syntax = 與搜尋的語法相同
# Under that field.
color-rules-search-unread = 無法將它讀成搜尋，因此無法儲存。
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = 搜尋文字會符合名稱和地址的一部分，因此上色的郵件可能比表單更多。
color-rules-search-never = 其中一部分無法從列表檢查，因此這條規則不會為任何郵件上色。
color-rules-search-later = 有些列要等郵件載入後才會顯示顏色。
color-rules-search-partial = 一般字詞只在寄件人、收件人、主旨和預覽中尋找，不會在整封郵件中尋找。
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = 預覽，使用列表中已有的郵件
# In their place when no conversation in the list matches.
color-rules-preview-none = 此列表中還沒有符合的郵件。
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = 這會取代符合相同郵件的另一條規則。
color-rules-save = 儲存規則

## Settings › Appearance › Color rules

settings-color-rules = 顏色規則
# Over the list of rules. The highest is the first in the list.
color-rules-order = 有多條規則符合時，以最上方的規則為準。
# In place of the list while there are no rules.
color-rules-empty = 依寄件人或郵件內容，為郵件設定背景顏色。
color-rules-new = 新增規則
# The button on a rule in the list, which opens the full form.
color-rules-edit = 編輯
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = 刪除…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = 要刪除此顏色規則嗎？
color-rules-delete-confirm = 刪除規則

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
       *[later] 寄件人網域是 { $domain }
    }
color-rules-words-domain-not =
    { $place ->
       *[later] 寄件人網域不是 { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
       *[later] 寄件人是 { $address }
    }
color-rules-words-sender-not =
    { $place ->
       *[later] 寄件人不是 { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
       *[later] 主旨包含「{ $text }」
    }
color-rules-words-subject-not =
    { $place ->
       *[later] 主旨不包含「{ $text }」
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
       *[later] 標籤是「{ $label }」
    }
color-rules-words-label-not =
    { $place ->
       *[later] 標籤不是「{ $label }」
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
       *[later] 有附件
    }
color-rules-words-attachment-not =
    { $place ->
       *[later] 沒有附件
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
       *[later] 未讀
    }
color-rules-words-read =
    { $place ->
       *[later] 已讀
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest }，且{ $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = ，
