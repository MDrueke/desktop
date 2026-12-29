# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Enviando…
sending-recovery-incomplete = O Nimbra não conseguiu verificar todas as mensagens em espera. Confira Enviados e Rascunhos antes de enviar de novo.
sending-sent = Mensagem enviada.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = “{ $subject }”, que estava esperando, foi enviada.
sending-copy-later = O Nimbra guarda uma cópia e a coloca em Enviados quando o servidor permitir.
sending-copy-unconfirmed = O Nimbra não conseguiu verificar se Enviados tem uma cópia.
sending-copy-no-sent = Esta conta não tem pasta de Enviados, então o Nimbra guarda uma cópia. Escolha uma em Ajustes › Contas e o Nimbra a coloca lá.
sending-choose-sent = Escolher pasta de Enviados

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Os anexos ainda estão indo para a conta que você escolheu. Tente de novo daqui a pouco.
sending-empty = Escreva um assunto ou uma mensagem antes.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = “{ $address }” não é um endereço de e-mail válido.
sending-no-recipient = Adicione pelo menos um destinatário.
sending-too-large = Os anexos podem ter até 25 MB no total.
sending-sample-mode = Modo de amostra: a mensagem não foi enviada.
sending-not-connected = Essa conta não está conectada. Tente de novo daqui a pouco.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Não enviada: { $error }

# Offline
sending-offline-queued = Você está off-line. A mensagem será enviada quando a conexão voltar.
sending-offline-not-kept = Você está off-line e a mensagem não pode ser guardada neste { -device }. Não saia do Nimbra até ela ser enviada.
sending-busy-queued = O servidor de e-mail está ocupado. A mensagem será enviada daqui a pouco.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = On-line de novo.
sending-back-online-kept =
    On-line de novo. “{ $subject }” { $unsure ->
        [yes] talvez já tenha sido enviada: veja em Enviados
       *[no] não pôde ser enviada
    }. { $saved ->
        [yes] Ela está em Rascunhos.
       *[no] Ela está guardada neste { -device }.
    }
sending-back-online-sent =
    { $n ->
        [one] On-line de novo. { $n } mensagem que esperava foi enviada.
       *[other] On-line de novo. { $n } mensagens que esperavam foram enviadas.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] On-line de novo. { $n } alteração não pôde ser feita no servidor.
       *[other] On-line de novo. { $n } alterações não puderam ser feitas no servidor.
    }

# A message that could not be sent.
sending-maybe-sent = “{ $subject }” talvez já tenha sido enviada: veja em Enviados antes de enviar de novo.
sending-not-sent = “{ $subject }” não foi enviada.
sending-forwarded-gone = “{ $subject }” não foi enviada: a mensagem encaminhada não está mais no servidor, então os anexos dela foram removidos.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Ela está em Rascunhos.
sending-why-kept = { $why } Ela está guardada neste { -device }.
sending-why-lost = { $why } Não foi possível salvá-la em lugar nenhum, então sair do Nimbra a perde.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } O que você estava escrevendo estará em Rascunhos quando você entrar.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] A mensagem não será enviada. Ela vai para Rascunhos quando a conexão voltar.
       *[other] As mensagens não serão enviadas. Elas vão para Rascunhos quando a conexão voltar.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Uma mensagem
sending-quoted-subject = “{ $subject }”
sending-quit-writing = { $what } ficou inacabada.
sending-quit-unscheduled = { $what } não foi programada antes de o Nimbra ser encerrado.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Ela está salva localmente e vai para Rascunhos assim que o servidor responder.
