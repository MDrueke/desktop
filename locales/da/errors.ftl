# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Du er offline. Nimbra indhenter det, når forbindelsen er tilbage.
errors-no-answer = { $host } var for længe om at svare. Prøv igen om lidt.
errors-signed-out = Dit login er udløbet
errors-rate-limited = Gmail har travlt lige nu (for mange forespørgsler). Prøv igen om et minut.
errors-busy = Mailserveren har travlt. Prøv igen om lidt.
errors-other-mailbox = Mail kan endnu ikke flyttes mellem en delt postkasse og en anden postkasse.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Denne mail har intet Message-ID og kan derfor ikke lægges i en anden konto.
errors-not-kept = Serveren tog imod denne mail, men den er ikke i den mappe.
errors-all-mail-hidden = Gmail kan ikke tage mail ud af en postkasse, mens Alle mails er skjult i IMAP. Slå Vis i IMAP til for Alle mails under Etiketter i Gmails indstillinger.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft lod dig ikke åbne { $address }. Tjek, at du har fuld adgang til den, og at IMAP er slået til for den (din administrator kan tjekke begge dele). En ny tilladelse kan tage op til en time om at virke.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Det er ikke en mailadresse.
errors-shared-mailbox-own-address = Det er kontoens egen adresse. Tilføj en postkasse, der er delt med den.
errors-shared-mailbox-already-there = Den delte postkasse er der allerede.
errors-shared-mailbox-not-microsoft = Kun en Microsoft-konto kan åbne en delt postkasse på denne måde.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = En konto kan højst åbne { $most } delte postkasser.
errors-shared-mailbox-no-id = Nimbra kunne ikke tilføje den. Prøv igen.
errors-may-have-arrived = Gmails svar kom ikke frem. Tjek din forbindelse.
errors-too-large = Denne samtale er for stor til at blive åbnet i Nimbra.
errors-draft-gone = Den kladde findes ikke længere i Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud kræver en app-specifik adgangskode her, ikke adgangskoden til din Apple-konto.
       *[other] { $name } kræver en app-adgangskode her, ikke kontoens egen adgangskode.
    }
errors-auth-failed = Serveren godtog ikke brugernavnet eller adgangskoden.
errors-smtp-turned-off = Log ind hos Microsoft igen for at sende kontoens mail: dens organisation har slået afsendelse via SMTP fra.
errors-needs-full-access = Permanent sletning kræver én tilladelse mere fra Google.
errors-needs-consent = Log ind hos Microsoft igen for at vise kontoens billede.
errors-alias-not-an-address = Det er ikke en e-mailadresse.
errors-alias-own-address = Det er kontoens egen adresse.
errors-alias-already-there = Den adresse er der allerede.
# A background request stopped because what started it was paused.
errors-held = en baggrundsforespørgsel veg pladsen
