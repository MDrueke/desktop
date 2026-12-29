# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Przeglądanie poczty…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Archiwizuj wszystkie
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Otwórz { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others =
    { $n ->
        [one] { $n } inna wiadomość:
        [few] { $n } inne wiadomości:
        [many] { $n } innych wiadomości:
       *[other] { $n } innej wiadomości:
    }
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Skrzynka
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Nowi nadawcy
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
        [one] i jeszcze { $n } wiadomość
        [few] i jeszcze { $n } wiadomości
        [many] i jeszcze { $n } wiadomości
       *[other] i jeszcze { $n } wiadomości
    }
# { $name } is a person or a company.
mcp-view-blocked = Zablokowano: { $name }
mcp-view-left-list = Wypisano z listy: { $name }
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Odpowiedz w oknie Nimbry.
# The user said no there.
mcp-view-nothing-changed = Nic nie zostało zmienione.
mcp-view-mailbox-empty = W tej skrzynce nic już nie zostało.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Wszystko gotowe
mcp-view-nothing-left = Nic tu już nie zostało.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
        [one] { $n } wiadomość wróci później.
        [few] { $n } wiadomości wrócą później.
        [many] { $n } wiadomości wróci później.
       *[other] { $n } wiadomości wróci później.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Zarchiwizowano: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } wróci: { $when }
mcp-view-archived-all =
    { $n ->
        [one] Zarchiwizowano { $n } wiadomość
        [few] Zarchiwizowano { $n } wiadomości
        [many] Zarchiwizowano { $n } wiadomości
       *[other] Zarchiwizowano { $n } wiadomości
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Niektórych wiadomości nie udało się zarchiwizować.
mcp-view-file-opened = Plik { $file } jest otwarty na komputerze.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Odpowiedz na wiadomość wybraną przeze mnie na liście Nimbry
# The assistant's app can't take that message.
mcp-view-ask-yourself = Poproś w rozmowie o odpowiedź na tę wiadomość.
mcp-view-opening = Otwieranie…
mcp-view-cut = Dalszy ciąg tej wiadomości jest w Nimbrze.

## The draft

mcp-view-writing = Pisanie wersji roboczej…
mcp-view-no-subject = Bez tematu
# For screen readers: the text field.
mcp-view-draft-text = Treść wersji roboczej
# { $address } is the account it is sent from.
mcp-view-from = Od { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Usuń { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Otwórz w Nimbrze
mcp-view-opened-in-nimbra = Otwarto w edytorze Nimbry.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Edytuj tutaj
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = Poniżej znajdą się podpis i cytowana wiadomość.
mcp-view-signed = Poniżej znajdzie się podpis.
mcp-view-quoted = Poniżej znajdzie się cytowana wiadomość.
# What became of the draft.
mcp-view-made = Utworzono wersję roboczą, jest dostępna w Nimbrze.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Utworzono wersję roboczą, do wysłania z Nimbry.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Utworzono wersję roboczą, do wysłania z Nimbry na komputerze.
mcp-view-edits = Twoje zmiany zostaną wysłane z wiadomością. Otwarcie jej zachowa je w Nimbrze.
mcp-view-edited = Zmieniono tutaj
mcp-view-confirm-there = Oczekiwanie na twoje potwierdzenie w Nimbrze…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Potwierdzono: Nimbra wysyła wiadomość.
mcp-view-sent = Wysłano.
mcp-view-not-sent = Nie wysłano.
mcp-view-deleted = Usunięto wersję roboczą.
mcp-view-gone = Ta wersja robocza została wysłana, usunięta lub przejęta w Nimbrze.
mcp-view-scheduled = Zaplanowano w Nimbrze: aby coś zmienić, anuluj tam harmonogram.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Ta wersja robocza zmieniła się w międzyczasie w innym miejscu.
mcp-view-see-theirs = Pokaż nową
mcp-view-keep-mine = Zachowaj moją

## When something doesn't work

mcp-view-failed = Nie udało się. Spróbuj ponownie za chwilę albo zrób to w Nimbrze.
mcp-view-error-level = To konto na to nie pozwala. Możesz to zmienić w Ustawienia › Asystenci MCP.
mcp-view-error-busy = Nimbra jest zajęta. Spróbuj ponownie za chwilę.
mcp-view-error-too-many = Zbyt wiele żądań naraz. Spróbuj ponownie za minutę.
mcp-view-error-asking = Nimbra pyta cię o coś innego. Najpierw na to odpowiedz.
mcp-view-error-open = W Nimbrze jest otwarte coś innego. Najpierw to dokończ lub zamknij.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Nikt już tam nie czeka na odpowiedź.
