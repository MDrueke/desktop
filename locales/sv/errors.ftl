# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Du är offline. Nimbra kommer ikapp när anslutningen är tillbaka.
errors-no-answer = { $host } tog för lång tid på sig att svara. Försök igen om en stund.
errors-signed-out = Din inloggning har gått ut
errors-rate-limited = Gmail är upptaget just nu (för många förfrågningar). Försök igen om en minut.
errors-busy = E-postservern är upptagen. Försök igen om en stund.
errors-other-mailbox = E-post kan inte flyttas mellan en gemensam brevlåda och en annan brevlåda ännu.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Meddelandet har inget Message-ID och kan därför inte läggas i ett annat konto.
errors-not-kept = Servern tog emot meddelandet, men det finns inte i den mappen.
errors-all-mail-hidden = Gmail kan inte ta ut e-post ur en brevlåda medan Alla mejl är dolt i IMAP. Slå på Visa i IMAP för Alla mejl under Etiketter i Gmails inställningar.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft lät dig inte öppna { $address }. Kontrollera att du har fullständig åtkomst till den och att IMAP är på för den (din administratör kan kontrollera båda). En ny behörighet kan ta upp till en timme innan den fungerar.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Det är ingen e-postadress.
errors-shared-mailbox-own-address = Det är kontots egen adress. Lägg till en brevlåda som delas med det.
errors-shared-mailbox-already-there = Den gemensamma brevlådan finns redan.
errors-shared-mailbox-not-microsoft = Bara ett Microsoft-konto kan öppna en gemensam brevlåda på det här sättet.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Ett konto kan öppna högst { $most } gemensamma brevlådor.
errors-shared-mailbox-no-id = Nimbra kunde inte lägga till den. Försök igen.
errors-may-have-arrived = Gmails svar kom inte fram. Kontrollera anslutningen.
errors-too-large = Den här konversationen är för stor för att öppnas i Nimbra.
errors-draft-gone = Utkastet finns inte längre i Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud behöver ett appspecifikt lösenord här, inte lösenordet till ditt Apple-konto.
       *[other] { $name } behöver ett applösenord här, inte kontots eget lösenord.
    }
errors-auth-failed = Servern godtog inte användarnamnet eller lösenordet.
errors-smtp-turned-off = Logga in på Microsoft igen för att skicka kontots e-post: dess organisation har stängt av sändning via SMTP.
errors-needs-full-access = Att radera permanent kräver ytterligare en behörighet från Google.
errors-needs-consent = Logga in på Microsoft igen för att visa kontots bild.
errors-alias-not-an-address = Det är ingen e-postadress.
errors-alias-own-address = Det är kontots egen adress.
errors-alias-already-there = Den adressen finns redan.
# A background request stopped because what started it was paused.
errors-held = en bakgrundsförfrågan fick vänta
