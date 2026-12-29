# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = A enviar…
sending-recovery-incomplete = O Nimbra não conseguiu verificar todas as mensagens em espera. Veja Enviados e Rascunhos antes de enviar de novo.
sending-sent = Mensagem enviada.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = “{ $subject }”, que estava em espera, foi enviada.
sending-copy-later = O Nimbra guarda uma cópia e coloca-a em Enviados quando o servidor o permitir.
sending-copy-unconfirmed = O Nimbra não conseguiu verificar se Enviados tem uma cópia.
sending-copy-no-sent = Esta conta não tem pasta de Enviados, por isso o Nimbra guarda uma cópia. Escolha uma em Definições › Contas e o Nimbra coloca-a lá.
sending-choose-sent = Escolher pasta de Enviados

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Os anexos ainda estão a passar para a conta escolhida. Tente novamente daqui a pouco.
sending-empty = Escreva primeiro um assunto ou uma mensagem.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = “{ $address }” não é um endereço de e-mail válido.
sending-no-recipient = Adicione pelo menos um destinatário.
sending-too-large = Os anexos podem ter 25 MB no total.
sending-sample-mode = Modo de exemplo: a mensagem não foi enviada.
sending-not-connected = Essa conta não está ligada. Tente novamente daqui a pouco.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = Não enviada: { $error }

# Offline
sending-offline-queued = Sem ligação. A mensagem será enviada quando a ligação voltar.
sending-offline-not-kept = Sem ligação, e não é possível guardar a mensagem neste { -device }. Não saia até ela ser enviada.
sending-busy-queued = O servidor de correio está ocupado. A mensagem será enviada dentro de momentos.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Ligação restabelecida.
sending-back-online-kept =
    Ligação restabelecida. “{ $subject }” { $unsure ->
        [yes] pode já ter sido enviada: veja em Enviados
       *[no] não pôde ser enviada
    }. { $saved ->
        [yes] Está em Rascunhos.
       *[no] Está guardada neste { -device }.
    }
sending-back-online-sent =
    { $n ->
        [one] Ligação restabelecida. Foi enviada { $n } mensagem em espera.
       *[other] Ligação restabelecida. Foram enviadas { $n } mensagens em espera.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] Ligação restabelecida. Não foi possível aplicar uma alteração no servidor.
       *[other] Ligação restabelecida. Não foi possível aplicar { $n } alterações no servidor.
    }

# A message that could not be sent.
sending-maybe-sent = “{ $subject }” pode já ter sido enviada: veja em Enviados antes de a enviar de novo.
sending-not-sent = “{ $subject }” não foi enviada.
sending-forwarded-gone = “{ $subject }” não foi enviada: a mensagem reencaminhada já não está no servidor, por isso os respetivos anexos foram removidos.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Está em Rascunhos.
sending-why-kept = { $why } Está guardada neste { -device }.
sending-why-lost = { $why } Não foi possível guardá-la em lado nenhum, por isso perde-se ao sair.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } O que estava a escrever estará em Rascunhos quando iniciar sessão.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] A mensagem não será enviada. Vai para Rascunhos quando a ligação voltar.
       *[other] As mensagens não serão enviadas. Vão para Rascunhos quando a ligação voltar.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Uma mensagem
sending-quoted-subject = “{ $subject }”
sending-quit-writing = { $what } ficou por acabar.
sending-quit-unscheduled = { $what } não foi agendada antes de o Nimbra fechar.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Está guardada localmente e vai para Rascunhos assim que o servidor responder.
