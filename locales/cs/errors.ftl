# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Jsi offline. Nimbra vše dožene, až bude připojení zpět.
errors-no-answer = { $host } neodpověděl včas. Zkus to znovu za chvíli.
errors-signed-out = Tvé přihlášení vypršelo
errors-rate-limited = Gmail je teď zaneprázdněný (příliš mnoho požadavků). Zkus to znovu za minutu.
errors-busy = Poštovní server je teď zaneprázdněný. Zkus to znovu za chvíli.
errors-other-mailbox = Poštu zatím nelze přesouvat mezi sdílenou schránkou a jinou schránkou.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Tato zpráva nemá Message-ID, takže ji nelze vložit do jiného účtu.
errors-not-kept = Server tuto zprávu přijal, ale v dané složce není.
errors-all-mail-hidden = Gmail nemůže vyjmout poštu ze schránky, dokud je Všechny zprávy skrytá v IMAP. V nastavení Gmailu v části Štítky zapněte u Všech zpráv Zobrazit v IMAP.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft ti nedovolil otevřít { $address }. Zkontroluj, že k ní máš úplný přístup a že je pro ni zapnutý IMAP (správce může ověřit obojí). Nové oprávnění může začít fungovat až za hodinu.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = To není e-mailová adresa.
errors-shared-mailbox-own-address = To je vlastní adresa tohoto účtu. Přidej schránku, která je s ním sdílená.
errors-shared-mailbox-already-there = Tato sdílená schránka už tu je.
errors-shared-mailbox-not-microsoft = Sdílenou schránku takto může otevřít jen účet Microsoft.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Účet může otevřít nejvýše { $most } sdílených schránek.
errors-shared-mailbox-no-id = Nimbra ji nemohla přidat. Zkus to znovu.
errors-may-have-arrived = Odpověď od Gmailu nedorazila. Zkontroluj připojení.
errors-too-large = Tato konverzace je příliš velká, Nimbra ji nemůže otevřít.
errors-draft-gone = Tento koncept už v Gmailu není.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud tu vyžaduje heslo pro konkrétní aplikaci, ne heslo k Apple účtu.
       *[other] { $name } tu vyžaduje heslo aplikace, ne vlastní heslo účtu.
    }
errors-auth-failed = Server nepřijal uživatelské jméno nebo heslo.
errors-smtp-turned-off = Přihlas se znovu k Microsoftu, aby šlo odesílat poštu tohoto účtu: jeho organizace vypnula odesílání přes SMTP.
errors-needs-full-access = Trvalé mazání vyžaduje od Googlu ještě jedno oprávnění.
errors-needs-consent = Přihlas se znovu k Microsoftu, aby se zobrazila fotka účtu.
errors-alias-not-an-address = To není e-mailová adresa.
errors-alias-own-address = To je vlastní adresa účtu.
errors-alias-already-there = Tato adresa už tu je.
# A background request stopped because what started it was paused.
errors-held = požadavek na pozadí ustoupil
