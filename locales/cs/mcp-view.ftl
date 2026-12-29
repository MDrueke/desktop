# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Procházení pošty…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Archivovat vše
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Otevřít { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others =
    { $n ->
        [one] { $n } další zpráva:
        [few] { $n } další zprávy:
        [many] { $n } další zprávy:
       *[other] { $n } dalších zpráv:
    }
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Schránka
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Noví odesílatelé
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
        [one] a { $n } další zpráva
        [few] a { $n } další zprávy
        [many] a { $n } další zprávy
       *[other] a { $n } dalších zpráv
    }
# { $name } is a person or a company.
mcp-view-blocked = Zablokováno: { $name }
mcp-view-left-list = Odběr odhlášen: { $name }
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Odpověz v okně Nimbry.
# The user said no there.
mcp-view-nothing-changed = Nic se nezměnilo.
mcp-view-mailbox-empty = V této schránce už nic nezbývá.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Vše hotovo
mcp-view-nothing-left = Nic už tu nezbývá.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
        [one] { $n } zpráva se vrátí později.
        [few] { $n } zprávy se vrátí později.
        [many] { $n } zprávy se vrátí později.
       *[other] { $n } zpráv se vrátí později.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Archivováno: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } se vrátí: { $when }
mcp-view-archived-all =
    { $n ->
        [one] Archivována { $n } zpráva
        [few] Archivovány { $n } zprávy
        [many] Archivováno { $n } zprávy
       *[other] Archivováno { $n } zpráv
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Některé zprávy nešlo archivovat.
mcp-view-file-opened = Soubor { $file } je otevřený na tvém počítači.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Odpověz na zprávu, kterou mám vybranou v seznamu Nimbry
# The assistant's app can't take that message.
mcp-view-ask-yourself = O odpověď na tuto zprávu požádej v konverzaci.
mcp-view-opening = Otevírání…
mcp-view-cut = Zbytek této zprávy je v Nimbře.

## The draft

mcp-view-writing = Psaní konceptu…
mcp-view-no-subject = Bez předmětu
# For screen readers: the text field.
mcp-view-draft-text = Text konceptu
# { $address } is the account it is sent from.
mcp-view-from = Od { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Odstranit { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Otevřít v Nimbře
mcp-view-opened-in-nimbra = Otevřeno v okně psaní Nimbry.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Upravit tady
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = Podpis a citovaná zpráva se přidají níže.
mcp-view-signed = Podpis se přidá níže.
mcp-view-quoted = Citovaná zpráva se přidá níže.
# What became of the draft.
mcp-view-made = Koncept vytvořen, najdeš ho v Nimbře.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Koncept vytvořen, odešleš ho z Nimbry.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Koncept vytvořen, odešleš ho z Nimbry na počítači.
mcp-view-edits = Tvé změny se odešlou se zprávou. Když ji otevřeš, zůstanou v Nimbře.
mcp-view-edited = Změněno tady
mcp-view-confirm-there = Čeká se na tvé potvrzení v Nimbře…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Potvrzeno: Nimbra zprávu odesílá.
mcp-view-sent = Odesláno.
mcp-view-not-sent = Neodesláno.
mcp-view-deleted = Koncept smazán.
mcp-view-gone = Tento koncept byl odeslán, smazán nebo převzat v Nimbře.
mcp-view-scheduled = Naplánováno v Nimbře: chceš-li něco změnit, zruš tam plán.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Tento koncept se mezitím změnil jinde.
mcp-view-see-theirs = Zobrazit novou verzi
mcp-view-keep-mine = Ponechat mou

## When something doesn't work

mcp-view-failed = Nepovedlo se to. Zkus to za chvíli znovu, nebo to udělej v Nimbře.
mcp-view-error-level = Tento účet to nedovoluje. Změnit to můžeš v Nastavení › Asistenti MCP.
mcp-view-error-busy = Nimbra je zaneprázdněná. Zkus to znovu za chvíli.
mcp-view-error-too-many = Příliš mnoho požadavků najednou. Zkus to znovu za minutu.
mcp-view-error-asking = Nimbra se tě ptá na něco jiného. Nejdřív odpověz na to.
mcp-view-error-open = V Nimbře je otevřené něco jiného. Nejdřív to dokonči nebo zavři.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Na odpověď už tam nikdo nečeká.
