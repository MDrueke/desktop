# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Sunteți offline. Nimbra recuperează când revine conexiunea.
errors-no-answer = { $host } a răspuns prea greu. Încercați din nou peste câteva momente.
errors-signed-out = Autentificarea a expirat
errors-rate-limited = Gmail e ocupat acum (prea multe cereri). Încercați din nou peste un minut.
errors-busy = Serverul de e-mail este ocupat. Încercați din nou peste câteva momente.
errors-other-mailbox = Mesajele nu pot fi mutate încă între o cutie poștală partajată și o altă cutie poștală.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Acest mesaj nu are Message-ID, așa că nu poate fi pus în alt cont.
errors-not-kept = Serverul a acceptat acest mesaj, dar nu se află în acel dosar.
errors-all-mail-hidden = Gmail nu poate scoate mesaje dintr-o cutie poștală cât timp Toate mesajele este ascuns din IMAP. În setările Gmail, la Etichete, activați Afișați în IMAP pentru Toate mesajele.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft nu v-a lăsat să deschideți { $address }. Verificați că aveți Acces deplin la ea și că IMAP este activat pentru ea (administratorul poate verifica ambele). O permisiune nouă poate avea nevoie de până la o oră ca să funcționeze.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Aceasta nu este o adresă de e-mail.
errors-shared-mailbox-own-address = Aceasta este chiar adresa acestui cont. Adăugați o cutie poștală partajată cu el.
errors-shared-mailbox-already-there = Cutia poștală partajată există deja.
errors-shared-mailbox-not-microsoft = Doar un cont Microsoft poate deschide astfel o cutie poștală partajată.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Un cont poate deschide cel mult { $most } cutii poștale partajate.
errors-shared-mailbox-no-id = Nimbra nu a putut s-o adauge. Încercați din nou.
errors-may-have-arrived = Răspunsul de la Gmail nu a sosit. Verificați conexiunea.
errors-too-large = Această conversație este prea mare pentru a fi deschisă în Nimbra.
errors-draft-gone = Ciorna nu mai este în Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud cere aici o parolă specifică aplicației, nu parola contului Apple.
       *[other] { $name } cere aici o parolă de aplicație, nu parola contului.
    }
errors-auth-failed = Serverul nu a acceptat numele de utilizator sau parola.
errors-smtp-turned-off = Conectați-vă din nou la Microsoft pentru a trimite e-mailurile acestui cont: organizația sa a dezactivat trimiterea prin SMTP.
errors-needs-full-access = Ștergerea definitivă cere încă o permisiune de la Google.
errors-needs-consent = Conectați-vă din nou la Microsoft pentru a afișa poza contului.
errors-alias-not-an-address = Aceasta nu este o adresă de e-mail.
errors-alias-own-address = Aceasta este chiar adresa contului.
errors-alias-already-there = Adresa există deja.
# A background request stopped because what started it was paused.
errors-held = o cerere în fundal a cedat locul
