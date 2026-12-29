# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Postalarınız inceleniyor…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Tümünü arşivle
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Aç: { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others = { $n } tane daha:
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Posta kutusu
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Yeni gönderenler
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails = ve { $n } e-posta daha
# { $name } is a person or a company.
mcp-view-blocked = Engellendi: { $name }
mcp-view-left-list = Abonelikten çıkıldı: { $name }
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Nimbra’nın penceresinde yanıtlayın.
# The user said no there.
mcp-view-nothing-changed = Hiçbir şey değiştirilmedi.
mcp-view-mailbox-empty = Bu posta kutusunda bir şey kalmadı.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Hepsi bitti
mcp-view-nothing-left = Burada bir şey kalmadı.
# The line instead, when some were snoozed.
mcp-view-come-back = { $n } e-posta daha sonra geri gelecek.
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Arşivlendi: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } geri gelecek: { $when }
mcp-view-archived-all = { $n } e-posta arşivlendi
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Bazı e-postalar arşivlenemedi.
mcp-view-file-opened = { $file } bilgisayarınızda açık.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Nimbra listesinde seçtiğim e-postayı yanıtla
# The assistant's app can't take that message.
mcp-view-ask-yourself = Bu e-postanın yanıtlanmasını sohbette isteyin.
mcp-view-opening = Açılıyor…
mcp-view-cut = Bu e-postanın devamı Nimbra’da.

## The draft

mcp-view-writing = Taslak yazılıyor…
mcp-view-no-subject = Konu yok
# For screen readers: the text field.
mcp-view-draft-text = Taslağın metni
# { $address } is the account it is sent from.
mcp-view-from = Gönderen: { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Kaldır: { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Nimbra’da aç
mcp-view-opened-in-nimbra = Nimbra’nın düzenleyicisinde açık.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Burada düzenle
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = İmza ve alıntılanan ileti aşağıya eklenir.
mcp-view-signed = İmza aşağıya eklenir.
mcp-view-quoted = Alıntılanan ileti aşağıya eklenir.
# What became of the draft.
mcp-view-made = Taslak oluşturuldu, Nimbra’da bulabilirsiniz.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Taslak oluşturuldu. Nimbra’dan gönderin.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Taslak oluşturuldu. Bilgisayarınızdaki Nimbra’dan gönderin.
mcp-view-edits = Değişiklikleriniz iletiyle birlikte gider. İletiyi açarsanız Nimbra’da korunur.
mcp-view-edited = Burada değiştirildi
mcp-view-confirm-there = Nimbra’da onayınız bekleniyor…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Onaylandı: Nimbra gönderiyor.
mcp-view-sent = Gönderildi.
mcp-view-not-sent = Gönderilmedi.
mcp-view-deleted = Taslak silindi.
mcp-view-gone = Bu taslak gönderildi, silindi ya da Nimbra’da açıldı.
mcp-view-scheduled = Nimbra’da planlandı: değiştirmek için orada iptal edin.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Bu taslak bu arada başka bir yerde değişti.
mcp-view-see-theirs = Yenisini gör
mcp-view-keep-mine = Benimkini koru

## When something doesn't work

mcp-view-failed = Olmadı. Biraz sonra yeniden deneyin ya da bunu Nimbra’da yapın.
mcp-view-error-level = Bu hesap buna izin vermiyor. Ayarlar › MCP asistanları bölümünden değiştirebilirsiniz.
mcp-view-error-busy = Nimbra meşgul. Biraz sonra yeniden deneyin.
mcp-view-error-too-many = Aynı anda çok fazla istek var. Bir dakika sonra yeniden deneyin.
mcp-view-error-asking = Nimbra size başka bir şey soruyor. Önce onu yanıtlayın.
mcp-view-error-open = Nimbra’da başka bir şey açık. Önce onu bitirin ya da kapatın.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Orada artık yanıt bekleyen kimse yok.
