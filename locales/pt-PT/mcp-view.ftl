# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = A procurar no seu correio…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Arquivar tudo
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Abrir { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others = Mais { $n }:
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Caixa de correio
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Novos remetentes
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
        [one] e mais { $n } e-mail
       *[other] e mais { $n } e-mails
    }
# { $name } is a person or a company.
mcp-view-blocked = Bloqueado: { $name }
mcp-view-left-list = Subscrição de { $name } cancelada
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Responda na janela do Nimbra.
# The user said no there.
mcp-view-nothing-changed = Nada foi alterado.
mcp-view-mailbox-empty = Não resta nada nesta caixa de correio.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Tudo tratado
mcp-view-nothing-left = Não resta nada aqui.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
        [one] { $n } e-mail volta mais tarde.
       *[other] { $n } e-mails voltam mais tarde.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Arquivado: { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } volta { $when }
mcp-view-archived-all =
    { $n ->
        [one] { $n } e-mail arquivado
       *[other] { $n } e-mails arquivados
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Não foi possível arquivar alguns e-mails.
mcp-view-file-opened = { $file } está aberto no seu computador.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Responda ao e-mail que escolhi na lista do Nimbra
# The assistant's app can't take that message.
mcp-view-ask-yourself = Peça na conversa para responder a este e-mail.
mcp-view-opening = A abrir…
mcp-view-cut = O fim deste e-mail está no Nimbra.

## The draft

mcp-view-writing = A escrever o rascunho…
mcp-view-no-subject = Sem assunto
# For screen readers: the text field.
mcp-view-draft-text = Texto do rascunho
# { $address } is the account it is sent from.
mcp-view-from = De { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Remover { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Abrir no Nimbra
mcp-view-opened-in-nimbra = Aberto no editor do Nimbra.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Editar aqui
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = A assinatura e a mensagem citada ficam abaixo.
mcp-view-signed = A assinatura fica abaixo.
mcp-view-quoted = A mensagem citada fica abaixo.
# What became of the draft.
mcp-view-made = Rascunho criado, disponível no Nimbra.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Rascunho criado, para enviar a partir do Nimbra.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Rascunho criado, para enviar a partir do Nimbra no seu computador.
mcp-view-edits = As suas alterações seguem com a mensagem. Ao abri-la, ficam guardadas no Nimbra.
mcp-view-edited = Alterado aqui
mcp-view-confirm-there = A aguardar a sua confirmação no Nimbra…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Confirmado: o Nimbra está a enviar.
mcp-view-sent = Enviado.
mcp-view-not-sent = Não enviado.
mcp-view-deleted = Rascunho eliminado.
mcp-view-gone = Este rascunho foi enviado, eliminado ou retomado no Nimbra.
mcp-view-scheduled = Agendado no Nimbra: cancele lá o agendamento para o alterar.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Entretanto, este rascunho mudou noutro lado.
mcp-view-see-theirs = Ver a nova versão
mcp-view-keep-mine = Manter a minha

## When something doesn't work

mcp-view-failed = Não funcionou. Tente novamente dentro de momentos ou faça-o no Nimbra.
mcp-view-error-level = Esta conta não o permite. Pode alterá-lo em Definições › Assistentes MCP.
mcp-view-error-busy = O Nimbra está ocupado. Tente novamente dentro de momentos.
mcp-view-error-too-many = Demasiados pedidos ao mesmo tempo. Tente novamente dentro de um minuto.
mcp-view-error-asking = O Nimbra está a perguntar-lhe outra coisa. Responda-lhe primeiro.
mcp-view-error-open = Há outra coisa aberta no Nimbra. Termine-a ou feche-a primeiro.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Já ninguém está à espera de resposta aí.
