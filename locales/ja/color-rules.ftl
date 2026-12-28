# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = カラーは{ $color }

## The colors

color-rules-red = レッド
color-rules-orange = オレンジ
color-rules-yellow = イエロー
color-rules-green = グリーン
color-rules-teal = ティール
color-rules-blue = ブルー
color-rules-purple = パープル
color-rules-pink = ピンク

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = このようなメールに色を付ける…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = メールに色を付ける
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = 色を付けるメール
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = { $address } から
color-rules-from-domain = { $domain } の全員から
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = この件名を含む…
# The name of that field, and its hint while it is empty.
color-rules-subject = 件名に含まれる言葉
# Over the eight colors.
color-rules-color = カラー
# Opens the full form for a rule.
color-rules-more = その他のオプション…
color-rules-add = ルールを追加
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = ルールを更新
color-rules-update-note = すでにあるルールを更新してオンにし、一番上へ移動します。

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = メールの選び方
color-rules-form = フォーム
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = 新規カラールール
color-rules-title-edit = カラールールを編集
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = 検索構文
# Over the conditions: mail has to meet every one of them.
color-rules-all = 次のすべてに一致
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = 条件{ $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = 確認する項目
color-rules-match-a11y = 一致のしかた
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = 送信者のドメイン
color-rules-field-sender = 送信者
color-rules-field-subject = 件名
color-rules-field-label = ラベル
color-rules-field-attachment = 添付ファイル
# Whether the mail is unread or read.
color-rules-field-status = 状態
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = が次と一致
color-rules-is-not = が次と一致しない
# Between "Subject" and words in it.
color-rules-contains = が次を含む
color-rules-contains-not = が次を含まない
# After "Attachment": the mail has one, or has none.
color-rules-has = あり
color-rules-has-none = なし
# After "Status": the mail is unread, or is read.
color-rules-unread = 未読
color-rules-read = 既読
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = name@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = ラベルを選択
color-rules-no-labels = ラベルはまだありません
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = name@example.com のように、アドレス全体を入力してください。ドメインの全員を対象にするには「送信者のドメイン」を選びます。
# Under a domain that is not one.
color-rules-not-a-domain = example.com のように、ドメインを1つ入力してください。
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = 条件{ $n }を削除
color-rules-add-condition = 条件を追加
# Over the field for search text, and its name.
color-rules-same-syntax = 検索と同じ構文
# Under that field.
color-rules-search-unread = 検索として読み取れないため、保存できません。
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = 検索テキストは名前やアドレスの一部にも一致するため、フォームより多くのメールに色が付くことがあります。
color-rules-search-never = リストからは確認できない部分があるため、このルールでは何にも色が付きません。
color-rules-search-later = 一部の行には、メッセージが読み込まれてから色が付きます。
color-rules-search-partial = 通常の言葉は、メッセージ全体ではなく、人、件名、プレビューから検索します。
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = リストにあるメールでのプレビュー
# In their place when no conversation in the list matches.
color-rules-preview-none = このリストに一致するものはまだありません。
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = 同じメールに一致する別のルールを置き換えます。
color-rules-save = ルールを保存

## Settings › Appearance › Color rules

settings-color-rules = カラールール
# Over the list of rules. The highest is the first in the list.
color-rules-order = 複数のルールに一致する場合は、一番上のルールが優先されます。
# In place of the list while there are no rules.
color-rules-empty = 送信者や内容に応じて、メールに背景色を付けます。
color-rules-new = 新規ルール
# The button on a rule in the list, which opens the full form.
color-rules-edit = 編集
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = 削除…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = このカラールールを削除しますか？
color-rules-delete-confirm = ルールを削除

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
       *[later] 送信者のドメインが { $domain }
    }
color-rules-words-domain-not =
    { $place ->
       *[later] 送信者のドメインが { $domain } ではない
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
       *[later] 送信者が { $address }
    }
color-rules-words-sender-not =
    { $place ->
       *[later] 送信者が { $address } ではない
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
       *[later] 件名に「{ $text }」を含む
    }
color-rules-words-subject-not =
    { $place ->
       *[later] 件名に「{ $text }」を含まない
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
       *[later] ラベルが「{ $label }」
    }
color-rules-words-label-not =
    { $place ->
       *[later] ラベルが「{ $label }」ではない
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
       *[later] 添付ファイルあり
    }
color-rules-words-attachment-not =
    { $place ->
       *[later] 添付ファイルなし
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
       *[later] 未読
    }
color-rules-words-read =
    { $place ->
       *[later] 既読
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest }、かつ{ $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = 、
