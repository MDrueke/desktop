# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Sei offline. Nimbra si aggiornerà quando torna la connessione.
errors-no-answer = { $host } ha impiegato troppo a rispondere. Riprova tra un momento.
errors-signed-out = Il tuo accesso è scaduto
errors-rate-limited = Gmail è occupato in questo momento (troppe richieste). Riprova tra un minuto.
errors-busy = Il server di posta è occupato. Riprova tra un momento.
errors-other-mailbox = Non è ancora possibile spostare la posta tra una casella condivisa e un’altra casella.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Questo messaggio non ha un Message-ID, quindi non può essere messo in un altro account.
errors-not-kept = Il server ha accettato questo messaggio, ma non è in quella cartella.
errors-all-mail-hidden = Gmail non può togliere la posta da una casella finché Tutti i messaggi è nascosto in IMAP. Nelle impostazioni di Gmail, in Etichette, attiva Mostra in IMAP per Tutti i messaggi.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft non ti ha permesso di aprire { $address }. Verifica di avere accesso completo alla casella e che IMAP sia attivo per essa (il tuo amministratore può verificare entrambe le cose). Un nuovo permesso può richiedere fino a un’ora per funzionare.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Questo non è un indirizzo email.
errors-shared-mailbox-own-address = Questo è l’indirizzo dell’account stesso. Aggiungi una casella condivisa con esso.
errors-shared-mailbox-already-there = Questa casella condivisa c’è già.
errors-shared-mailbox-not-microsoft = Solo un account Microsoft può aprire una casella condivisa in questo modo.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Un account può aprire al massimo { $most } caselle condivise.
errors-shared-mailbox-no-id = Nimbra non è riuscito ad aggiungerla. Riprova.
errors-may-have-arrived = La risposta di Gmail non è arrivata. Controlla la connessione.
errors-too-large = Questa conversazione è troppo grande per essere aperta in Nimbra.
errors-draft-gone = Quella bozza non è più in Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] Qui iCloud richiede una password specifica per l’app, non la password dell’Account Apple.
       *[other] Qui { $name } richiede una password per le app, non la password dell’account.
    }
errors-auth-failed = Il server non ha accettato il nome utente o la password.
errors-smtp-turned-off = Accedi di nuovo a Microsoft per inviare la posta di questo account: la sua organizzazione ha disattivato l’invio tramite SMTP.
errors-needs-full-access = Per eliminare definitivamente serve un’altra autorizzazione da Google.
errors-needs-consent = Accedi di nuovo a Microsoft per mostrare la foto dell’account.
errors-alias-not-an-address = Questo non è un indirizzo email.
errors-alias-own-address = Questo è l’indirizzo dell’account stesso.
errors-alias-already-there = Questo indirizzo c’è già.
# A background request stopped because what started it was paused.
errors-held = una richiesta in background ha ceduto il passo
