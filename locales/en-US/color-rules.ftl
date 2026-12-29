# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = Colored { $color }

## The colors

color-rules-red = red
color-rules-orange = orange
color-rules-yellow = yellow
color-rules-green = green
color-rules-teal = teal
color-rules-blue = blue
color-rules-purple = purple
color-rules-pink = pink

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = Color mail like this…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = Color mail
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = Which mail to color
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = From { $address }
color-rules-from-domain = From anyone at { $domain }
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = With this subject…
# The name of that field, and its hint while it is empty.
color-rules-subject = Words in the subject
# Over the eight colors.
color-rules-color = Color
# Opens the full form for a rule.
color-rules-more = More options…
color-rules-add = Add rule
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = Update rule
color-rules-update-note = This updates a rule you already have, turns it on and moves it to the top.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = How to choose the mail
color-rules-form = Form
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = New color rule
color-rules-title-edit = Edit color rule
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = Search syntax
# Over the conditions: mail has to meet every one of them.
color-rules-all = Match all of these
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = Condition { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = What to check
color-rules-match-a11y = How it has to match
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = Sender domain
color-rules-field-sender = Sender
color-rules-field-subject = Subject
color-rules-field-label = Label
color-rules-field-attachment = Attachment
# Whether the mail is unread or read.
color-rules-field-status = Status
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = is
color-rules-is-not = is not
# Between "Subject" and words in it.
color-rules-contains = contains
color-rules-contains-not = does not contain
# After "Attachment": the mail has one, or has none.
color-rules-has = has
color-rules-has-none = has none
# After "Status": the mail is unread, or is read.
color-rules-unread = unread
color-rules-read = read
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = name@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = Choose a label
color-rules-no-labels = No labels yet
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = Enter a whole address, like name@example.com. For everyone at a domain, choose Sender domain.
# Under a domain that is not one.
color-rules-not-a-domain = Enter one domain, like example.com.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = Remove condition { $n }
color-rules-add-condition = Add condition
# Over the field for search text, and its name.
color-rules-same-syntax = Same syntax as search
# Under that field.
color-rules-search-unread = This can't be read as a search, so it can't be saved.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = Search text matches parts of names and addresses, so it can color more mail than the form.
color-rules-search-never = Part of this can't be checked from the list, so this rule won't color anything.
color-rules-search-later = Some rows get their color only once their messages are loaded.
color-rules-search-partial = Plain words are looked for in people, subjects and previews, not in the whole message.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = Preview, from mail already in your list
# In their place when no conversation in the list matches.
color-rules-preview-none = Nothing in this list matches yet.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = This replaces another rule that matches the same mail.
color-rules-save = Save rule

## Settings › Appearance › Color rules

settings-color-rules = Color rules
# Over the list of rules. The highest is the first in the list.
color-rules-order = When several rules match, the highest one wins.
# Under "Color rules" on Appearance, and in place of the list while there are no rules.
color-rules-empty = Give mail a background color by who sent it or what it is about.
color-rules-new = New rule
# The button on a rule in the list, which opens the full form.
color-rules-edit = Edit
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = Delete…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = Delete this color rule?
color-rules-delete-confirm = Delete rule

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
        [first] Sender domain is { $domain }
       *[later] sender domain is { $domain }
    }
color-rules-words-domain-not =
    { $place ->
        [first] Sender domain is not { $domain }
       *[later] sender domain is not { $domain }
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
        [first] Sender is { $address }
       *[later] sender is { $address }
    }
color-rules-words-sender-not =
    { $place ->
        [first] Sender is not { $address }
       *[later] sender is not { $address }
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
        [first] Subject contains “{ $text }”
       *[later] subject contains “{ $text }”
    }
color-rules-words-subject-not =
    { $place ->
        [first] Subject does not contain “{ $text }”
       *[later] subject does not contain “{ $text }”
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
        [first] Label is { $label }
       *[later] label is { $label }
    }
color-rules-words-label-not =
    { $place ->
        [first] Label is not { $label }
       *[later] label is not { $label }
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
        [first] Has an attachment
       *[later] has an attachment
    }
color-rules-words-attachment-not =
    { $place ->
        [first] Has no attachment
       *[later] has no attachment
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
        [first] Is unread
       *[later] is unread
    }
color-rules-words-read =
    { $place ->
        [first] Is read
       *[later] is read
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest } and { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
