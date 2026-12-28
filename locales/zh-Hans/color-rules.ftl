# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = 颜色：{ $color }

## The colors

color-rules-red = 红色
color-rules-orange = 橙色
color-rules-yellow = 黄色
color-rules-green = 绿色
color-rules-teal = 蓝绿色
color-rules-blue = 蓝色
color-rules-purple = 紫色
color-rules-pink = 粉色

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = 为此类邮件着色…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = 为邮件着色
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = 要着色的邮件
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = 来自 { $address }
color-rules-from-domain = 来自 { $domain } 的任何人
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = 包含此主题…
# The name of that field, and its hint while it is empty.
color-rules-subject = 主题中的字词
# Over the eight colors.
color-rules-color = 颜色
# Opens the full form for a rule.
color-rules-more = 更多选项…
color-rules-add = 添加规则
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = 更新规则
color-rules-update-note = 这会更新你已有的一条规则，将其打开并移到最上方。

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = 选择邮件的方式
color-rules-form = 表单
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = 新建颜色规则
color-rules-title-edit = 编辑颜色规则
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = 搜索语法
# Over the conditions: mail has to meet every one of them.
color-rules-all = 符合以下所有条件
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = 条件 { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = 检查内容
color-rules-match-a11y = 匹配方式
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = 发件人域名
color-rules-field-sender = 发件人
color-rules-field-subject = 主题
color-rules-field-label = 标签
color-rules-field-attachment = 附件
# Whether the mail is unread or read.
color-rules-field-status = 状态
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = 是
color-rules-is-not = 不是
# Between "Subject" and words in it.
color-rules-contains = 包含
color-rules-contains-not = 不包含
# After "Attachment": the mail has one, or has none.
color-rules-has = 有
color-rules-has-none = 没有
# After "Status": the mail is unread, or is read.
color-rules-unread = 未读
color-rules-read = 已读
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = name@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = 选取标签
color-rules-no-labels = 还没有标签
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = 请输入完整的地址，例如 name@example.com。要包括某个域名下的所有人，请选择“发件人域名”。
# Under a domain that is not one.
color-rules-not-a-domain = 请输入一个域名，例如 example.com。
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = 移除条件 { $n }
color-rules-add-condition = 添加条件
# Over the field for search text, and its name.
color-rules-same-syntax = 与搜索的语法相同
# Under that field.
color-rules-search-unread = 无法将其识别为搜索，因此无法存储。
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = 搜索文本会匹配名称和地址的一部分，因此着色的邮件可能比表单更多。
color-rules-search-never = 其中一部分无法在列表中检查，因此这条规则不会为任何邮件着色。
color-rules-search-later = 某些行要等邮件载入后才会显示颜色。
color-rules-search-partial = 普通字词只在发件人、收件人、主题和预览中查找，而不是在整封邮件中查找。
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = 预览，使用列表中已有的邮件
# In their place when no conversation in the list matches.
color-rules-preview-none = 此列表中还没有匹配的邮件。
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = 这会替换匹配相同邮件的另一条规则。
color-rules-save = 存储规则

## Settings › Appearance › Color rules

settings-color-rules = 颜色规则
# Over the list of rules. The highest is the first in the list.
color-rules-order = 有多条规则匹配时，以最上方的规则为准。
# In place of the list while there are no rules.
color-rules-empty = 根据发件人或邮件内容，为邮件设定背景颜色。
color-rules-new = 新建规则
# The button on a rule in the list, which opens the full form.
color-rules-edit = 编辑
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = 删除…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = 要删除此颜色规则吗？
color-rules-delete-confirm = 删除规则

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
       *[later] 发件人域名是 { $domain }
    }
color-rules-words-domain-not =
    { $place ->
       *[later] 发件人域名不是 { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
       *[later] 发件人是 { $address }
    }
color-rules-words-sender-not =
    { $place ->
       *[later] 发件人不是 { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
       *[later] 主题包含“{ $text }”
    }
color-rules-words-subject-not =
    { $place ->
       *[later] 主题不包含“{ $text }”
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
       *[later] 标签是“{ $label }”
    }
color-rules-words-label-not =
    { $place ->
       *[later] 标签不是“{ $label }”
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
       *[later] 有附件
    }
color-rules-words-attachment-not =
    { $place ->
       *[later] 没有附件
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
       *[later] 未读
    }
color-rules-words-read =
    { $place ->
       *[later] 已读
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest }，且{ $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = ，
