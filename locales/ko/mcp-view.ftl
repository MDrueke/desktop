# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = 메일을 살펴보는 중…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = 모두 보관
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = { $file } 열기
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others =
    { $n ->
       *[other] 그 외 { $n }개:
    }
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = 메일함
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = 새 발신자
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
       *[other] 외 메일 { $n }개
    }
# { $name } is a person or a company.
mcp-view-blocked = { $name } 차단됨
mcp-view-left-list = { $name } 구독 취소됨
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Nimbra 윈도우에서 답하십시오.
# The user said no there.
mcp-view-nothing-changed = 변경된 내용이 없습니다.
mcp-view-mailbox-empty = 이 메일함에 남은 메일이 없습니다.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = 모두 완료
mcp-view-nothing-left = 여기에 남은 메일이 없습니다.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
       *[other] 메일 { $n }개가 나중에 돌아옵니다.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = 보관됨: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } 메일이 { $when }에 돌아옴
mcp-view-archived-all =
    { $n ->
       *[other] 메일 { $n }개 보관됨
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = 일부 메일을 보관할 수 없습니다.
mcp-view-file-opened = 컴퓨터에서 { $file } 파일을 열었습니다.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Nimbra 목록에서 내가 고른 메일에 답장해 줘
# The assistant's app can't take that message.
mcp-view-ask-yourself = 이 메일에 답장하려면 대화에서 요청하십시오.
mcp-view-opening = 여는 중…
mcp-view-cut = 이 메일의 나머지 부분은 Nimbra에 있습니다.

## The draft

mcp-view-writing = 임시 저장 메일을 작성하는 중…
mcp-view-no-subject = 제목 없음
# For screen readers: the text field.
mcp-view-draft-text = 임시 저장 메일 본문
# { $address } is the account it is sent from.
mcp-view-from = 보낸 사람: { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = { $name } 제거
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Nimbra에서 열기
mcp-view-opened-in-nimbra = Nimbra 작성기에서 열려 있습니다.
# A button: goes on in the conversation after all.
mcp-view-edit-here = 여기서 편집
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = 아래에 서명과 인용된 메시지가 들어갑니다.
mcp-view-signed = 아래에 서명이 들어갑니다.
mcp-view-quoted = 아래에 인용된 메시지가 들어갑니다.
# What became of the draft.
mcp-view-made = 임시 저장 메일을 만들었습니다. Nimbra에서 볼 수 있습니다.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = 임시 저장 메일을 만들었습니다. Nimbra에서 보내십시오.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = 임시 저장 메일을 만들었습니다. 컴퓨터의 Nimbra에서 보내십시오.
mcp-view-edits = 변경 사항은 메시지와 함께 전송됩니다. 메시지를 열면 변경 사항이 Nimbra에 저장됩니다.
mcp-view-edited = 여기서 변경됨
mcp-view-confirm-there = Nimbra에서 확인을 기다리는 중…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = 확인됨: Nimbra에서 보내는 중입니다.
mcp-view-sent = 보냈습니다.
mcp-view-not-sent = 보내지 않았습니다.
mcp-view-deleted = 임시 저장 메일을 삭제했습니다.
mcp-view-gone = 이 임시 저장 메일은 이미 전송 또는 삭제되었거나 Nimbra에서 이어서 작성 중입니다.
mcp-view-scheduled = Nimbra에서 예약되었습니다. 변경하려면 Nimbra에서 예약을 취소하십시오.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = 그사이 다른 곳에서 이 임시 저장 메일이 변경되었습니다.
mcp-view-see-theirs = 새 버전 보기
mcp-view-keep-mine = 내 버전 유지

## When something doesn't work

mcp-view-failed = 완료하지 못했습니다. 잠시 후 다시 시도하거나 Nimbra에서 직접 하십시오.
mcp-view-error-level = 이 계정에서는 허용되지 않습니다. 설정 › MCP 어시스턴트에서 변경할 수 있습니다.
mcp-view-error-busy = Nimbra가 다른 작업을 처리하는 중입니다. 잠시 후 다시 시도하십시오.
mcp-view-error-too-many = 한 번에 요청이 너무 많습니다. 1분 후 다시 시도하십시오.
mcp-view-error-asking = Nimbra에서 다른 질문을 하고 있습니다. 먼저 그 질문에 답하십시오.
mcp-view-error-open = Nimbra에 다른 항목이 열려 있습니다. 먼저 마치거나 닫으십시오.
# Someone new was accepted or blocked already.
mcp-view-error-answered = 더 이상 답을 기다리는 사람이 없습니다.
