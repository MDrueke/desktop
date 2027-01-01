# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Je bent offline. Nimbra haalt alles in zodra de verbinding terug is.
errors-no-answer = { $host } deed te lang over een antwoord. Probeer het zo opnieuw.
errors-signed-out = Je inlog is verlopen
errors-rate-limited = Gmail is nu even druk (te veel verzoeken). Probeer het over een minuut opnieuw.
errors-busy = De mailserver is even druk. Probeer het zo opnieuw.
errors-other-mailbox = E-mail kan nog niet worden verplaatst tussen een gedeelde mailbox en een andere mailbox.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Dit bericht heeft geen Message-ID en kan dus niet in een ander account worden gezet.
errors-not-kept = De server heeft dit bericht aangenomen, maar het staat niet in die map.
errors-all-mail-hidden = Gmail kan geen e-mail uit een mailbox halen zolang Alle berichten verborgen is in IMAP. Zet in de Gmail-instellingen onder Labels Weergeven in IMAP aan voor Alle berichten.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft liet je { $address } niet openen. Controleer of je er volledige toegang toe hebt en of IMAP ervoor aanstaat (je beheerder kan beide controleren). Een nieuwe machtiging kan tot een uur nodig hebben voordat ze werkt.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Dat is geen e-mailadres.
errors-shared-mailbox-own-address = Dat is het eigen adres van dit account. Voeg een mailbox toe die ermee gedeeld is.
errors-shared-mailbox-already-there = Die gedeelde mailbox staat er al.
errors-shared-mailbox-not-microsoft = Alleen een Microsoft-account kan op deze manier een gedeelde mailbox openen.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Een account kan hoogstens { $most } gedeelde mailboxen openen.
errors-shared-mailbox-no-id = Nimbra kon hem niet toevoegen. Probeer het opnieuw.
errors-may-have-arrived = Het antwoord van Gmail kwam niet aan. Controleer je verbinding.
errors-too-large = Dit gesprek is te groot om in Nimbra te openen.
errors-draft-gone = Dat concept staat niet meer in Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud heeft hier een appspecifiek wachtwoord nodig, niet het wachtwoord van je Apple Account.
       *[other] { $name } heeft hier een appwachtwoord nodig, niet het wachtwoord van het account zelf.
    }
errors-auth-failed = De server accepteerde de gebruikersnaam of het wachtwoord niet.
errors-smtp-turned-off = Log opnieuw in bij Microsoft om de mail van dit account te versturen: de organisatie heeft versturen via SMTP uitgezet.
errors-needs-full-access = Definitief verwijderen vraagt nog één toestemming van Google.
errors-needs-consent = Log opnieuw in bij Microsoft om de foto van het account te tonen.
errors-alias-not-an-address = Dat is geen e-mailadres.
errors-alias-own-address = Dat is het eigen adres van het account.
errors-alias-already-there = Dat adres staat er al.
# A background request stopped because what started it was paused.
errors-held = een verzoek op de achtergrond maakte plaats
