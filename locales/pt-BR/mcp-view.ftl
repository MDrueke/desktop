# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Procurando nos seus e-mails…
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
mcp-view-left-list = Inscrição em { $name } cancelada
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Responda na janela do Nimbra.
# The user said no there.
mcp-view-nothing-changed = Nada foi alterado.
mcp-view-mailbox-empty = Não resta nada nesta caixa de correio.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Tudo pronto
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
mcp-view-opening = Abrindo…
mcp-view-cut = O final deste e-mail está no Nimbra.

## The draft

mcp-view-writing = Escrevendo o rascunho…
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
mcp-view-send-from-nimbra = Rascunho criado, para enviar pelo Nimbra.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Rascunho criado, para enviar pelo Nimbra no seu computador.
mcp-view-edits = Suas alterações vão com a mensagem. Ao abri-la, elas ficam guardadas no Nimbra.
mcp-view-edited = Alterado aqui
mcp-view-confirm-there = Aguardando sua confirmação no Nimbra…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Confirmado: o Nimbra está enviando.
mcp-view-sent = Enviado.
mcp-view-not-sent = Não enviado.
mcp-view-deleted = Rascunho excluído.
mcp-view-gone = Este rascunho foi enviado, excluído ou retomado no Nimbra.
mcp-view-scheduled = Programado no Nimbra: cancele a programação lá para alterá-lo.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Este rascunho mudou em outro lugar nesse meio-tempo.
mcp-view-see-theirs = Ver a nova versão
mcp-view-keep-mine = Manter a minha

## When something doesn't work

mcp-view-failed = Não funcionou. Tente de novo daqui a pouco ou faça isso no Nimbra.
mcp-view-error-level = Esta conta não permite isso. Você pode mudar em Ajustes › Assistentes MCP.
mcp-view-error-busy = O Nimbra está ocupado. Tente de novo daqui a pouco.
mcp-view-error-too-many = Solicitações demais ao mesmo tempo. Tente de novo daqui a um minuto.
mcp-view-error-asking = O Nimbra está perguntando outra coisa a você. Responda a ela primeiro.
mcp-view-error-open = Há outra coisa aberta no Nimbra. Termine ou feche primeiro.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Ninguém mais está esperando uma resposta ali.
