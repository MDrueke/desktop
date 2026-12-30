# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Você está off-line. O Nimbra vai se atualizar quando a conexão voltar.
errors-no-answer = { $host } demorou demais para responder. Tente de novo daqui a pouco.
errors-signed-out = Seu login expirou
errors-rate-limited = O Gmail está ocupado agora (solicitações demais). Tente de novo daqui a um minuto.
errors-busy = O servidor de e-mail está ocupado. Tente de novo daqui a pouco.
errors-other-mailbox = Ainda não é possível mover e-mails entre uma caixa de correio compartilhada e outra caixa de correio.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Esta mensagem não tem Message-ID, então não pode ser colocada em outra conta.
errors-not-kept = O servidor aceitou esta mensagem, mas ela não está nessa pasta.
errors-all-mail-hidden = O Gmail não consegue tirar e-mails de uma caixa enquanto Todos os e-mails estiver oculto no IMAP. Nas configurações do Gmail, em Marcadores, ative Mostrar no IMAP para Todos os e-mails.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = A Microsoft não deixou você abrir { $address }. Verifique se você tem Acesso Total a ela e se o IMAP está ativado para ela (seu administrador pode verificar as duas coisas). Uma nova permissão pode levar até uma hora para funcionar.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Isso não é um endereço de e-mail.
errors-shared-mailbox-own-address = Esse é o próprio endereço desta conta. Adicione uma caixa de correio compartilhada com ela.
errors-shared-mailbox-already-there = Essa caixa de correio compartilhada já está lá.
errors-shared-mailbox-not-microsoft = Só uma conta Microsoft pode abrir uma caixa de correio compartilhada desta forma.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Uma conta pode abrir no máximo { $most } caixas de correio compartilhadas.
errors-shared-mailbox-no-id = O Nimbra não conseguiu adicioná-la. Tente de novo.
errors-may-have-arrived = A resposta do Gmail não chegou. Verifique sua conexão.
errors-too-large = Esta conversa é grande demais para ser aberta no Nimbra.
errors-draft-gone = Esse rascunho não está mais no Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] Aqui o iCloud precisa de uma senha específica de app, não da senha da sua Conta Apple.
       *[other] Aqui o { $name } precisa de uma senha de app, não da senha da própria conta.
    }
errors-auth-failed = O servidor não aceitou o nome de usuário ou a senha.
errors-smtp-turned-off = Entre na Microsoft de novo para enviar os e-mails desta conta: a organização dela desativou o envio por SMTP.
errors-needs-full-access = Excluir permanentemente exige mais uma permissão do Google.
errors-needs-consent = Entre na Microsoft de novo para mostrar a foto da conta.
errors-alias-not-an-address = Isso não é um endereço de e-mail.
errors-alias-own-address = Esse é o próprio endereço da conta.
errors-alias-already-there = Esse endereço já está lá.
# A background request stopped because what started it was paused.
errors-held = uma solicitação em segundo plano foi interrompida
