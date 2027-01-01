# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Jeni jashtë linje. Nimbra do të përditësohet kur të kthehet lidhja.
errors-no-answer = { $host } vonoi shumë të përgjigjet. Provoni përsëri pas pak.
errors-signed-out = Hyrja juaj ka skaduar
errors-rate-limited = Gmail është i zënë tani (shumë kërkesa). Provoni përsëri pas një minute.
errors-busy = Serveri i postës është i zënë. Provoni përsëri pas pak.
errors-other-mailbox = Posta nuk mund të zhvendoset ende mes një kutie postare të përbashkët dhe një kutie tjetër.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Ky mesazh nuk ka Message-ID, prandaj nuk mund të vendoset në një llogari tjetër.
errors-not-kept = Serveri e pranoi këtë mesazh, por ai nuk është në atë dosje.
errors-all-mail-hidden = Gmail nuk mund të nxjerrë postë nga një kuti postare ndërsa All Mail është i fshehur nga IMAP. Te cilësimet e Gmail, te Etiketat, aktivizo Shfaq në IMAP për All Mail.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft nuk ju la të hapni { $address }. Kontrolloni që keni Qasje të Plotë në të dhe që IMAP është i aktivizuar për të (administratori juaj mund t’i kontrollojë të dyja). Një leje e re mund të dojë deri në një orë që të funksionojë.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Kjo nuk është adresë email-i.
errors-shared-mailbox-own-address = Kjo është vetë adresa e kësaj llogarie. Shtoni një kuti postare të ndarë me të.
errors-shared-mailbox-already-there = Kjo kuti postare e përbashkët është tashmë aty.
errors-shared-mailbox-not-microsoft = Vetëm një llogari Microsoft mund të hapë një kuti postare të përbashkët në këtë mënyrë.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Një llogari mund të hapë deri në { $most } kuti postare të përbashkëta.
errors-shared-mailbox-no-id = Nimbra nuk arriti ta shtonte. Provoni përsëri.
errors-may-have-arrived = Përgjigjja e Gmail nuk mbërriti. Kontrolloni lidhjen.
errors-too-large = Kjo bisedë është shumë e madhe për t’u hapur në Nimbra.
errors-draft-gone = Ajo skicë nuk është më në Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud kërkon këtu një fjalëkalim specifik për aplikacionin, jo fjalëkalimin e Llogarisë Apple.
       *[other] { $name } kërkon këtu një fjalëkalim aplikacioni, jo fjalëkalimin e vetë llogarisë.
    }
errors-auth-failed = Serveri nuk e pranoi emrin e përdoruesit ose fjalëkalimin.
errors-smtp-turned-off = Hyni përsëri në Microsoft për të dërguar postën e kësaj llogarie: organizata e saj e ka çaktivizuar dërgimin përmes SMTP-së.
errors-needs-full-access = Fshirja përgjithmonë kërkon edhe një leje nga Google.
errors-needs-consent = Hyni përsëri në Microsoft për të shfaqur foton e llogarisë.
errors-alias-not-an-address = Kjo nuk është adresë emaili.
errors-alias-own-address = Kjo është vetë adresa e llogarisë.
errors-alias-already-there = Kjo adresë është tashmë aty.
# A background request stopped because what started it was paused.
errors-held = një kërkesë në sfond u ndal
