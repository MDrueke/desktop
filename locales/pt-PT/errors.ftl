# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Sem ligação. O Nimbra atualiza tudo quando a ligação voltar.
errors-no-answer = { $host } demorou demasiado a responder. Tente novamente dentro de momentos.
errors-signed-out = A sessão expirou
errors-rate-limited = O Gmail está ocupado (demasiados pedidos). Tente novamente dentro de um minuto.
errors-busy = O servidor de correio está ocupado. Tente novamente dentro de momentos.
errors-other-mailbox = Ainda não é possível mover correio entre uma caixa de correio partilhada e outra caixa de correio.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Esta mensagem não tem Message-ID, por isso não pode ser colocada noutra conta.
errors-not-kept = O servidor aceitou esta mensagem, mas ela não está nessa pasta.
errors-all-mail-hidden = O Gmail não consegue tirar correio de uma caixa enquanto Todo o correio estiver oculto no IMAP. Nas definições do Gmail, em Etiquetas, ative Mostrar no IMAP para Todo o correio.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = A Microsoft não o deixou abrir { $address }. Verifique se tem Acesso Total a ela e se o IMAP está ativado para ela (o seu administrador pode verificar ambos). Uma nova permissão pode demorar até uma hora a funcionar.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Isso não é um endereço de e-mail.
errors-shared-mailbox-own-address = Esse é o endereço da própria conta. Adicione uma caixa de correio partilhada com ela.
errors-shared-mailbox-already-there = Essa caixa de correio partilhada já existe.
errors-shared-mailbox-not-microsoft = Só uma conta Microsoft pode abrir uma caixa de correio partilhada desta forma.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Uma conta pode abrir no máximo { $most } caixas de correio partilhadas.
errors-shared-mailbox-no-id = O Nimbra não conseguiu adicioná-la. Tente novamente.
errors-may-have-arrived = A resposta do Gmail não chegou. Verifique a ligação.
errors-too-large = Esta conversa é demasiado grande para ser aberta no Nimbra.
errors-draft-gone = Esse rascunho já não está no Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] O iCloud precisa aqui de uma palavra-passe específica da app, não da palavra-passe da Conta Apple.
       *[other] { $name } precisa aqui de uma palavra-passe de app, não da palavra-passe da conta.
    }
errors-auth-failed = O servidor não aceitou o nome de utilizador ou a palavra-passe.
errors-smtp-turned-off = Inicie sessão na Microsoft novamente para enviar o correio desta conta: a organização desativou o envio por SMTP.
errors-needs-full-access = Eliminar permanentemente precisa de mais uma permissão da Google.
errors-needs-consent = Inicie sessão na Microsoft novamente para mostrar a fotografia da conta.
errors-alias-not-an-address = Isso não é um endereço de e-mail.
errors-alias-own-address = Esse é o endereço da própria conta.
errors-alias-already-there = Esse endereço já existe.
# A background request stopped because what started it was paused.
errors-held = um pedido em segundo plano foi interrompido
