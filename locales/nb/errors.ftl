# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Du er frakoblet. Nimbra tar det igjen når tilkoblingen er tilbake.
errors-no-answer = { $host } brukte for lang tid på å svare. Prøv igjen om litt.
errors-signed-out = Påloggingen din er utløpt
errors-rate-limited = Gmail er opptatt akkurat nå (for mange forespørsler). Prøv igjen om et minutt.
errors-busy = E-postserveren er opptatt. Prøv igjen om litt.
errors-other-mailbox = E-post kan ikke flyttes mellom en felles postboks og en annen postboks ennå.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Denne meldingen har ingen Message-ID og kan derfor ikke legges i en annen konto.
errors-not-kept = Serveren tok imot denne meldingen, men den er ikke i den mappen.
errors-all-mail-hidden = Gmail kan ikke ta e-post ut av en postboks mens All e-post er skjult i IMAP. Slå på Vis i IMAP for All e-post under Etiketter i Gmail-innstillingene.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft lot deg ikke åpne { $address }. Sjekk at du har full tilgang til den, og at IMAP er slått på for den (administratoren din kan sjekke begge deler). En ny tillatelse kan bruke opptil en time på å virke.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Det er ikke en e-postadresse.
errors-shared-mailbox-own-address = Det er kontoens egen adresse. Legg til en postboks som er delt med den.
errors-shared-mailbox-already-there = Den felles postboksen er der allerede.
errors-shared-mailbox-not-microsoft = Bare en Microsoft-konto kan åpne en felles postboks på denne måten.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = En konto kan åpne høyst { $most } felles postbokser.
errors-shared-mailbox-no-id = Nimbra kunne ikke legge den til. Prøv igjen.
errors-may-have-arrived = Svaret fra Gmail kom ikke frem. Sjekk tilkoblingen.
errors-too-large = Denne samtalen er for stor til å åpnes i Nimbra.
errors-draft-gone = Det utkastet finnes ikke lenger i Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud trenger et appspesifikt passord her, ikke passordet til Apple-kontoen din.
       *[other] { $name } trenger et app-passord her, ikke kontoens eget passord.
    }
errors-auth-failed = Tjeneren godtok ikke brukernavnet eller passordet.
errors-smtp-turned-off = Logg på Microsoft igjen for å sende e-post fra kontoen: organisasjonen har slått av sending via SMTP.
errors-needs-full-access = Permanent sletting krever én tillatelse til fra Google.
errors-needs-consent = Logg på Microsoft igjen for å vise bildet til kontoen.
errors-alias-not-an-address = Det er ikke en e-postadresse.
errors-alias-own-address = Det er kontoens egen adresse.
errors-alias-already-there = Den adressen er der allerede.
# A background request stopped because what started it was paused.
errors-held = en bakgrunnsforespørsel ga plass
