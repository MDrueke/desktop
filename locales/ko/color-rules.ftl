# Color rules: conversations tinted in the message list by who wrote them, their subject and so on.

## A tinted conversation, for a screen reader

# Said last of a tinted conversation. { $color } is the color's name ("red"), from the list below.
color-rules-row-a11y = 색상: { $color }

## The colors

color-rules-red = 빨간색
color-rules-orange = 주황색
color-rules-yellow = 노란색
color-rules-green = 초록색
color-rules-teal = 청록색
color-rules-blue = 파란색
color-rules-purple = 보라색
color-rules-pink = 분홍색

## Making a rule from a conversation

# In a row's right-click menu, in the command palette and in Settings › Shortcuts.
shortcuts-action-color-mail = 이런 메일에 색상 지정…
# The title of the small sheet it opens, and of the full form "More options…" opens from it.
color-rules-mail = 메일에 색상 지정
# The choice of which mail a rule colors, for a screen reader.
color-rules-which-a11y = 색상을 지정할 메일
# The choices. { $address } is the sender's email address, { $domain } what is after its @.
color-rules-from-address = { $address }에서 온 메일
color-rules-from-domain = { $domain }의 모든 사람이 보낸 메일
# Opens a field with the subject, to shorten or change.
color-rules-with-subject = 이 제목의 메일…
# The name of that field, and its hint while it is empty.
color-rules-subject = 제목에 포함된 단어
# Over the eight colors.
color-rules-color = 색상
# Opens the full form for a rule.
color-rules-more = 추가 옵션…
color-rules-add = 규칙 추가
# In place of "Add rule" when there is a rule for the same mail already, with the note.
color-rules-update = 규칙 업데이트
color-rules-update-note = 이미 있는 규칙을 업데이트하고 켠 다음 맨 위로 옮깁니다.

## The full form for a rule

# Its first choice, for a screen reader: with the form, or with search text.
color-rules-how-a11y = 메일을 고르는 방법
color-rules-form = 양식
# The form's title when Settings opens it: for a new rule ("New rule"), and for one in the list
# ("Edit").
color-rules-title-new = 새로운 색상 규칙
color-rules-title-edit = 색상 규칙 편집
# The same words and signs as in Nimbra's search, like from:dana.
color-rules-search = 검색 구문
# Over the conditions: mail has to meet every one of them.
color-rules-all = 다음 조건에 모두 일치
# One condition with its controls, for a screen reader. { $n } is its number, from 1.
color-rules-condition-a11y = 조건 { $n }
# The names of a condition's first two lists, for a screen reader. The first picks one of the
# six below it, the second "is" or "is not" and so on.
color-rules-field-a11y = 확인할 항목
color-rules-match-a11y = 일치 방식
# What a condition looks at. The domain is what is after the @ in the sender's address.
color-rules-field-domain = 발신자 도메인
color-rules-field-sender = 발신자
color-rules-field-subject = 제목
color-rules-field-label = 라벨
color-rules-field-attachment = 첨부 파일
# Whether the mail is unread or read.
color-rules-field-status = 상태
# How a condition matches. The first two come between "Sender domain", "Sender" or "Label"
# and what was typed or chosen: "Sender domain is example.com".
color-rules-is = 다음과 같음
color-rules-is-not = 다음과 다름
# Between "Subject" and words in it.
color-rules-contains = 다음을 포함
color-rules-contains-not = 다음을 포함하지 않음
# After "Attachment": the mail has one, or has none.
color-rules-has = 있음
color-rules-has-none = 없음
# After "Status": the mail is unread, or is read.
color-rules-unread = 읽지 않음
color-rules-read = 읽음
# Examples, in the empty fields for a domain and an address. Keep them as valid ones.
color-rules-domain-hint = example.com
color-rules-sender-hint = name@example.com
# In the list of labels before one is picked, and when there are none to pick.
color-rules-choose-label = 라벨 선택
color-rules-no-labels = 아직 라벨 없음
# Under a sender that is not an address. "Sender domain" is color-rules-field-domain.
color-rules-not-an-address = name@example.com처럼 주소 전체를 입력하십시오. 도메인의 모든 사람을 대상으로 하려면 ‘발신자 도메인’을 선택하십시오.
# Under a domain that is not one.
color-rules-not-a-domain = example.com처럼 도메인 하나를 입력하십시오.
# The button on a condition, for a screen reader and as its tooltip. { $n } is its number.
color-rules-remove = 조건 { $n } 제거
color-rules-add-condition = 조건 추가
# Over the field for search text, and its name.
color-rules-same-syntax = 검색과 같은 구문
# Under that field.
color-rules-search-unread = 검색으로 읽을 수 없어 저장할 수 없습니다.
# When the search text was written from the form. It finds "notexample.com" for "example.com".
color-rules-search-looser = 검색 텍스트는 이름과 주소의 일부와도 일치하므로 양식보다 더 많은 메일에 색상이 지정될 수 있습니다.
color-rules-search-never = 일부는 목록에서 확인할 수 없으므로 이 규칙은 아무 메일에도 색상을 지정하지 않습니다.
color-rules-search-later = 일부 행은 메시지를 불러온 뒤에야 색상이 표시됩니다.
color-rules-search-partial = 일반 단어는 메시지 전체가 아니라 사람, 제목 및 미리보기에서 찾습니다.
# Over up to three conversations from the list, in the color chosen.
color-rules-preview = 이미 목록에 있는 메일로 미리보기
# In their place when no conversation in the list matches.
color-rules-preview-none = 이 목록에는 아직 일치하는 메일이 없습니다.
# When another rule matches the same mail as the one being edited. Saving leaves only this one.
color-rules-replace-note = 같은 메일과 일치하는 다른 규칙을 대체합니다.
color-rules-save = 규칙 저장

## Settings › Appearance › Color rules

settings-color-rules = 색상 규칙
# Over the list of rules. The highest is the first in the list.
color-rules-order = 여러 규칙이 일치하면 가장 위에 있는 규칙이 적용됩니다.
# In place of the list while there are no rules.
color-rules-empty = 발신자나 내용에 따라 메일에 배경색을 지정하십시오.
color-rules-new = 새로운 규칙
# The button on a rule in the list, which opens the full form.
color-rules-edit = 편집
# In a rule's menu, after "Move up" and "Move down". It asks first, with the dialog below.
color-rules-delete = 삭제…
# The dialog's title, over the rule in words, and its button.
color-rules-delete-title = 이 색상 규칙을 삭제하겠습니까?
color-rules-delete-confirm = 규칙 삭제

# A rule in words: each of its conditions is one of the messages below, in the order they were
# set up. $place is "first" for the condition the words start with and "later" for one after
# it: "Sender domain is example.com and subject contains “invoice”". Where a language needs no
# difference (no capital at the start, say), keep only the *[later] line. The names are those
# of the full form above, and may go anywhere in the message.
# { $domain } is what is after the @ in the sender's address.
color-rules-words-domain =
    { $place ->
       *[later] 발신자 도메인: { $domain }
    }
color-rules-words-domain-not =
    { $place ->
       *[later] 발신자 도메인이 { $domain }이(가) 아님
    }
# { $address } is an email address.
color-rules-words-sender =
    { $place ->
       *[later] 발신자: { $address }
    }
color-rules-words-sender-not =
    { $place ->
       *[later] 발신자가 { $address }이(가) 아님
    }
# { $text } is what was typed to look for in the subject.
color-rules-words-subject =
    { $place ->
       *[later] 제목에 “{ $text }” 포함
    }
color-rules-words-subject-not =
    { $place ->
       *[later] 제목에 “{ $text }” 포함되지 않음
    }
# { $label } is a label's name.
color-rules-words-label =
    { $place ->
       *[later] 라벨: { $label }
    }
color-rules-words-label-not =
    { $place ->
       *[later] 라벨이 { $label }이(가) 아님
    }
# The mail has a file attached, or has none.
color-rules-words-attachment =
    { $place ->
       *[later] 첨부 파일 있음
    }
color-rules-words-attachment-not =
    { $place ->
       *[later] 첨부 파일 없음
    }
# The mail is unread, or is read.
color-rules-words-unread =
    { $place ->
       *[later] 읽지 않음
    }
color-rules-words-read =
    { $place ->
       *[later] 읽음
    }
# Several conditions, which mail has to meet all of: { $rest } is all but the last, joined by
# the separator below ("a, b and c").
color-rules-words-list = { $rest }, 그리고 { $last }
# What joins all but the last: a comma and a space in English, "、" in Japanese, "，" in Chinese.
# Quoted, to keep its space.
color-rules-words-separator = {", "}
