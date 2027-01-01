# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Du bist offline. Nimbra holt alles nach, sobald die Verbindung wieder da ist.
errors-no-answer = { $host } hat zu lange nicht geantwortet. Versuch es gleich noch einmal.
errors-signed-out = Deine Anmeldung ist abgelaufen
errors-rate-limited = Gmail ist gerade ausgelastet (zu viele Anfragen). Versuch es in einer Minute erneut.
errors-busy = Der Mailserver ist gerade ausgelastet. Versuch es gleich noch einmal.
errors-other-mailbox = E-Mails können noch nicht zwischen einem freigegebenen Postfach und einem anderen Postfach verschoben werden.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Diese Nachricht hat keine Message-ID und kann deshalb nicht in ein anderes Konto gelegt werden.
errors-not-kept = Der Server hat diese Nachricht angenommen, aber sie ist nicht in diesem Ordner.
errors-all-mail-hidden = Gmail kann E-Mails nicht aus einem Postfach nehmen, solange Alle Nachrichten in IMAP ausgeblendet ist. Aktiviere in den Gmail-Einstellungen unter Labels „In IMAP anzeigen“ für Alle Nachrichten.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft hat dich { $address } nicht öffnen lassen. Prüfe, ob du Vollzugriff darauf hast und IMAP dafür aktiviert ist (dein Admin kann beides prüfen). Eine neue Berechtigung kann bis zu einer Stunde brauchen, bis sie wirkt.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Das ist keine E-Mail-Adresse.
errors-shared-mailbox-own-address = Das ist die eigene Adresse dieses Kontos. Füge ein Postfach hinzu, das für es freigegeben ist.
errors-shared-mailbox-already-there = Dieses freigegebene Postfach ist schon vorhanden.
errors-shared-mailbox-not-microsoft = Nur ein Microsoft-Konto kann ein freigegebenes Postfach auf diese Weise öffnen.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Ein Konto kann höchstens { $most } freigegebene Postfächer öffnen.
errors-shared-mailbox-no-id = Nimbra konnte es nicht hinzufügen. Versuch es noch einmal.
errors-may-have-arrived = Die Antwort von Gmail ist nicht angekommen. Prüfe deine Verbindung.
errors-too-large = Diese Konversation ist zu groß, um sie in Nimbra zu öffnen.
errors-draft-gone = Dieser Entwurf ist nicht mehr in Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud braucht hier ein app-spezifisches Passwort, nicht das Passwort deines Apple Accounts.
       *[other] { $name } braucht hier ein App-Passwort, nicht das eigentliche Passwort des Kontos.
    }
errors-auth-failed = Der Server hat den Benutzernamen oder das Passwort nicht akzeptiert.
errors-smtp-turned-off = Melde dich erneut bei Microsoft an, um die Mails dieses Kontos zu senden: Seine Organisation hat das Senden über SMTP deaktiviert.
errors-needs-full-access = Zum endgültigen Löschen braucht es noch eine Berechtigung von Google.
errors-needs-consent = Melde dich erneut bei Microsoft an, um das Foto des Kontos anzuzeigen.
errors-alias-not-an-address = Das ist keine E-Mail-Adresse.
errors-alias-own-address = Das ist die eigene Adresse des Kontos.
errors-alias-already-there = Diese Adresse ist schon vorhanden.
# A background request stopped because what started it was paused.
errors-held = eine Hintergrundanfrage hat Platz gemacht
