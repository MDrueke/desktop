# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Vezi
app-cancel = Anulează
app-settings-window = Setări

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra nu a putut citi datele de conectare din { -secrets }. Nu s-a șters nimic și sunteți în continuare conectat. Încercați din nou și permiteți accesul dacă { $os ->
        [linux] desktopul
       *[other] { -os }
    } vă cere.
app-keychain-waiting = { $os ->
        [linux] Desktopul
       *[other] { -os }
    } poate vă cere parola sau permisiunea, poate în spatele altei ferestre. Nimbra continuă imediat ce primește un răspuns.
app-store-unavailable = Nimbra nu a putut deschide ce păstrează pe acest { -device }. Nu s-a șters nimic. Permiteți accesul la { $os ->
        [macos] portchei
        [windows] Managerul de acreditări
       *[linux] inelul de chei
    } și redeschideți Nimbra.
app-keyring-unavailable = Nimbra nu poate păstra sau citi autentificarea dumneavoastră: inelul de chei nu a pornit. Instalați sau porniți unul care oferă Secret Service, de exemplu GNOME Keyring, KWallet sau KeePassXC, apoi încercați din nou.

## Mailbox names, as titles.

app-view-all-inboxes = Toate inboxurile
app-view-inbox = Inbox
app-view-primary = Persoane
app-view-updates = Notificări
app-view-promotions = Buletine informative
app-view-social = Social
app-view-other = Altele
app-view-starred = Cu stea
app-view-snoozed = Amânate
app-view-reminders = Mementouri
app-view-screener = Gatekeeper
app-view-scheduled = Programate
app-view-files = Fișiere
app-view-drafts = Ciorne
app-view-sent = Trimise
app-view-done = Finalizate
app-view-all-mail = Toate mesajele
app-view-archive = Arhivă
app-view-important = Importante
app-view-spam = Spam
app-view-trash = Coș de gunoi
# Settings › Appearance › Mailbox names: what Apple Mail (junk) and Outlook (the others) call
# Spam, Sent and Trash. Use the words those apps have in your language.
app-view-junk = Nedorite
app-view-junk-email = E-mail nedorit
app-view-sent-items = Elemente trimise
app-view-deleted-items = Elemente șterse
app-view-search = Căutare
# A label whose name is not known yet.
app-view-label = Etichetă
app-view-blocked = Blocați

## Search fields.

app-search-placeholder = Caută în e-mailuri
app-finder-placeholder = Caută e-mailuri, persoane și subiecte
app-palette-placeholder = Scrieți o comandă, o căsuță sau cuvinte de căutat
app-label-name = Numele etichetei

## Notices.

app-list-changed = Lista s-a schimbat între timp, așa că nu s-a făcut nimic.
# { $whose } is the account’s address.
app-other-sign-in-expired = Conectarea pentru { $whose } a expirat. Treceți la acel cont pentru a vă reconecta.
app-another-sign-in-expired = Conectarea pentru alt cont a expirat. Treceți la acel cont pentru a vă reconecta.
app-portable-unguarded = Nimbra nu a putut face folderele sale de pe această unitate private. Alte persoane care folosesc acest PC le pot deschide și modifica.
app-microsoft-expired = Conectarea la Microsoft a expirat. Conectați-vă din nou pentru a continua.
app-password-refused = Serverul nu mai acceptă parola acestui cont. Conectați-vă din nou pentru a continua.
app-token-refused = Serverul nu mai acceptă tokenul API al acestui cont. Conectați-vă din nou pentru a continua.
app-google-expired = Conectarea la Google a expirat. Reconectați-vă pentru a continua.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Ștergeți definitiv?
        [few] Ștergeți definitiv { $n } conversații?
       *[other] Ștergeți definitiv { $n } de conversații?
    }
app-delete-forever-body = Sunt șterse definitiv de pe server. Acțiunea nu poate fi anulată.
app-delete-forever = Șterge definitiv
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Permiteți { $name }?
app-allow-assistant-body = { $name } vrea să folosească instrumentele Nimbra pentru asistenți. Poate accesa doar conturile pe care le activați în Setări › Asistenți MCP, iar Nimbra vă întreabă înainte de a trimite orice. E-mailurile pe care le citește ajung la furnizorul acelui asistent.
app-allow-assistant = Permite
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Trimiteți pentru { $name }?
app-assistant-send-body = { $name } a scris acest mesaj de la { $account }. Trimiteți-l așa cum este sau editați-l mai întâi. După trimitere, îl mai puteți anula câteva secunde.
app-assistant-send = Trimite
app-assistant-edit = Editează
app-assistant-send-new = nou
app-assistant-send-from = De la
app-assistant-send-to = Către
app-assistant-send-cc = Cc
app-assistant-send-bcc = Bcc
app-assistant-send-subject = Subiect
app-assistant-send-files = Fișiere
app-assistant-delete-title = Ștergeți această ciornă?
app-assistant-send-unknown = Nu ați scris niciodată la { $people }.
app-assistant-send-in = Se trimite în { $n } s
app-assistant-sending = Se trimite pentru { $name }…
app-assistant-unsent = Nu a fost trimis. Ciorna este încă în Ciorne.
app-assistant-edit-busy = Terminați sau închideți mai întâi ce este deschis în Nimbra, apoi editați acest mesaj.
app-assistant-edit-changed = Între timp, această ciornă s-a modificat. Iat-o așa cum este acum, fără modificările făcute de dvs. în conversație.
app-assistant-answer = Răspunde la întrebarea asistentului
app-assistant-send-people =
    { $n ->
        [one] { $n } destinatar
        [few] { $n } destinatari
       *[other] { $n } de destinatari
    }
app-assistant-filter-title = Permiteți ca { $name } să adauge un filtru?
app-assistant-filter-body = { $name } vrea să adauge acest filtru la { $account }. De acum înainte va sorta acolo e-mailurile noi. Îl puteți modifica în Setări › Filtre.
app-assistant-filter-delete-title = Permiteți ca { $name } să șteargă un filtru?
app-assistant-filter-delete-body = { $name } vrea să șteargă acest filtru din { $account }. E-mailurile deja sortate rămân unde sunt.
# An assistant asks to set up a smart mailbox or change a setting, which is shown below.
# { $name } is the assistant.
app-assistant-smart-title = Permiteți ca { $name } să adauge o căsuță poștală inteligentă?
app-assistant-smart-body = { $name } vrea să adauge această căsuță poștală inteligentă în bara laterală. Ea doar listează e-mailuri și nu mută nimic.
app-assistant-smart-add = Adaugă căsuța poștală inteligentă
app-assistant-smart-change-title = Permiteți ca { $name } să modifice o căsuță poștală inteligentă?
# { $mailbox } is the name it has now.
app-assistant-smart-change-body = { $name } vrea să modifice „{ $mailbox }” astfel.
app-assistant-smart-delete-title = Permiteți ca { $name } să șteargă o căsuță poștală inteligentă?
app-assistant-smart-delete-body = { $name } vrea să șteargă această căsuță poștală inteligentă. E-mailurile pe care le listează rămân unde sunt.
# Before what else a smart mailbox lists: "Include messages from Trash".
app-assistant-smart-also = De asemenea
app-assistant-change = Modifică
app-assistant-setting-title = Permiteți ca { $name } să modifice o setare?
app-assistant-setting-body = { $name } vrea să modifice această setare. O puteți schimba la loc în Setări.
app-assistant-setting = Setare
app-assistant-setting-now = Acum
# Before the value the setting would have.
app-assistant-setting-then = Devine
app-assistant-setting-on = Activat
app-assistant-setting-off = Dezactivat
app-assistant-suggest-title = Permiteți ca { $name } să sugereze modificări în această ciornă?
app-assistant-suggest-body = { $name } vrea să sugereze modificări în „{ $subject }” din { $account }. Le acceptați sau le respingeți în mesaj. Până închideți Nimbra, poate citi ce scrieți în această ciornă și poate sugera din nou.
app-assistant-settings-title = { $n ->
        [1] Permiteți ca { $name } să modifice o setare?
        [few] Permiteți ca { $name } să modifice { $n } setări?
       *[other] Permiteți ca { $name } să modifice { $n } de setări?
    }
app-assistant-settings-body = { $n ->
        [1] { $name } vrea să modifice această setare. O puteți schimba la loc în Setări.
       *[other] { $name } vrea să modifice aceste setări, toate odată. Le puteți schimba la loc în Setări.
    }
# A setting's value now, then the one an assistant would give it: "Off → On".
app-assistant-settings-change = { $from } → { $to }
# In place of a value: there is none, such as an action with no keys.
app-assistant-settings-none = Nimic
# A keyboard shortcut an assistant would change. $action is what it does ("Archive").
app-assistant-settings-shortcut = Scurtătură: { $action }
app-assistant-settings-hide-sidebar = Ascunde bara laterală
app-assistant-settings-hidden-mailboxes = Căsuțe ascunse
app-full-access-title = Încă o permisiune
app-full-access-body = Ștergerea definitivă necesită acces complet la e-mail de la Google, pe care Nimbra nu îl cere decât când e nevoie. Google se deschide în browser pentru a-l permite; nu se șterge nimic până nu o faceți.
app-full-access-continue = Continuă în browser
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Goliți Spam?
       *[trash] Goliți coșul de gunoi?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Tot ce este în Spam se șterge definitiv de pe server. Acțiunea nu poate fi anulată.
            [few] Tot ce este în Spam se șterge definitiv de pe server, în toate cele { $n } conturi. Acțiunea nu poate fi anulată.
           *[other] Tot ce este în Spam se șterge definitiv de pe server, în toate cele { $n } de conturi. Acțiunea nu poate fi anulată.
        }
       *[trash] { $n ->
            [one] Tot ce este în coșul de gunoi se șterge definitiv de pe server. Acțiunea nu poate fi anulată.
            [few] Tot ce este în coșul de gunoi se șterge definitiv de pe server, în toate cele { $n } conturi. Acțiunea nu poate fi anulată.
           *[other] Tot ce este în coșul de gunoi se șterge definitiv de pe server, în toate cele { $n } de conturi. Acțiunea nu poate fi anulată.
        }
    }
app-empty-bin = { $bin ->
        [spam] Golește Spam
       *[trash] Golește coșul de gunoi
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Ștergeți „{ $name }”?
app-delete-folder-body = Este un dosar de pe serverul acestui cont: se șterge împreună cu mesajele din el.
app-delete-label-body = Eticheta este eliminată din Gmail. Mesajele care o aveau rămân unde sunt.
# A label of a JMAP account (Fastmail): its server, not Gmail. “Done” is app-view-done.
app-delete-jmap-label-body = Eticheta este eliminată de pe serverul de e-mail. Mesajele care sunt doar în ea trec în Finalizate; celelalte rămân unde sunt.
app-delete-proton-label-body = Eticheta este eliminată din Proton Mail. Mesajele care o aveau rămân unde sunt.
app-delete-proton-folder-body = Dosarul este eliminat din Proton Mail. Mesajele din el rămân în „Toate mesajele”.
# A tag of an IMAP account (a keyword on its messages).
app-delete-tag-body = Marcajul este eliminat de pe mesaje, pe serverul de e-mail. Mesajele rămân unde sunt.
app-delete-folder = Șterge dosarul
app-delete-label = Șterge eticheta
app-delete-tag = Șterge marcajul
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Este eliminată din acest cont:
        [few] { $n } conturi o au. Alegeți din care să fie eliminată:
       *[other] { $n } de conturi o au. Alegeți din care să fie eliminată:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Conectați-vă din nou
app-status-sign-in = Conectare
app-status-microsoft-ended = Microsoft a încheiat conectarea acestui cont. Nimbra deschide Microsoft în browser pentru reconectare.
app-status-waiting-microsoft = Se așteaptă Microsoft
app-status-waiting-google = Se așteaptă Google
app-status-finish-in-browser = Finalizați conectarea în browser, apoi reveniți aici.
app-status-google-app-password = Google nu mai acceptă parola de aplicație a acestui cont. Conectați-vă din nou cu una nouă.
app-status-jmap-password = Serverul nu mai acceptă parola acestui cont. Conectați-vă din nou sau folosiți o parolă de aplicație ori o cheie API, dacă serverul le oferă.
app-status-jmap-token = Serverul nu mai acceptă tokenul API al acestui cont. Conectați-vă din nou cu unul nou.
app-status-own-servers = Serverul de e-mail nu mai acceptă parola acestui cont. Conectați-vă din nou sau folosiți o parolă de aplicație, dacă contul are conectare în doi pași.
app-status-connect = Conectați inboxul
app-status-first-gmail = Adăugați Gmail cu o parolă de aplicație din contul Google, sau orice altă adresă. E-mailurile rămân pe acest { -device }, criptate.
app-status-add-gmail = Adaugă Gmail
app-status-google = Nimbra deschide Google în browser pentru conectare. Poate citi și arhiva e-mailurile și poate trimite ce scrieți. Pentru ștergerea definitivă, Google vă cere mai întâi permisiunea.
app-status-connect-gmail = Conectează Gmail
app-status-failed = Ceva nu a mers bine
app-status-try-again = Încearcă din nou
app-status-waiting-secrets = { $os ->
        [macos] Se așteaptă portcheiul
        [windows] Se așteaptă Managerul de acreditări
       *[linux] Se așteaptă inelul de chei
    }
app-status-fetching = Se descarcă inboxul
app-status-few-seconds = Durează câteva secunde.
app-welcome-private = Nimbra se conectează prin furnizorul dvs. E-mailurile rămân pe acest { -device }, criptate.
app-status-other-address = Folosiți altă adresă
app-google-before = V-ați conectat înainte cu Google?
app-use-google-sign-in = Folosiți conectarea cu Google
app-google-stuck = Blocat pe pagina Google?
app-use-app-password = Folosiți o parolă de aplicație

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Notificările funcționează.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] Încă { $n } mesaj nou
        [few] Încă { $n } mesaje noi
       *[other] Încă { $n } de mesaje noi
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Încă niciun răspuns
app-mailbox-back-from-snooze = Revenită după amânare
# An account whose server has stopped answering, or several ("Work, Home +1"); { $time }
# is when it last answered: "9:41 PM", with the date when not today.
app-mailbox-last-updated = { $account }: ultima actualizare { $time }
# The same, when it has not answered since Nimbra started.
app-mailbox-not-checked = { $account }: nu s-au putut verifica e-mailurile noi
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Ciorna nu a fost ștearsă: { $error }
app-mailbox-account-offline = Contul este offline. Modificarea se face când revine.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Adăugați un cont din care să trimiteți sau copiați raportul.
app-diagnostics-composing = Terminați sau închideți mesajul pe care îl scrieți, apoi încercați din nou.
app-diagnostics-not-opened = Mesajul nu a putut fi deschis. Copiați raportul.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Ce s-a întâmplat și ce făceați?{"\u000A"}{"\u000A"}{"\u000A"}Raportul de diagnosticare este atașat. Nu conține e-mailuri, adrese sau parole.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Sugerează adrese, găsește persoane în căutare și le afișează pozele, din contactele de pe acest Mac. Nu se trimite nimic nicăieri.
app-contacts-restricted = Aplicația Contacte nu este disponibilă pe acest Mac.
app-contacts-denied = Nimbra nu are voie să citească contactele. Puteți permite asta în Configurări sistem.
app-contacts-not-asked = Nimbra are nevoie de permisiunea dvs. pentru a citi contactele.
app-contacts-waiting = Se așteaptă ca macOS să vă ceară accesul.
app-contacts-not-read = Contactele nu au putut fi citite.
app-contacts-reading = Se citesc contactele.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Niciun contact cu adresă de e-mail pe acest Mac.
        [one] { $count } contact cu adresă de e-mail.
        [few] { $count } contacte cu adresă de e-mail.
       *[other] { $count } de contacte cu adresă de e-mail.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Păstrate din { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Se numără e-mailurile: { $count } conversație până acum
        [few] Se numără e-mailurile: { $count } conversații până acum
       *[other] Se numără e-mailurile: { $count } de conversații până acum
    }
# With conversations off, after the conversations: their messages one by one, listed
# before they download. { $n } is the count, for the plural; { $count } is the same
# count as shown ("12,350").
app-kept-listing-messages = { $n ->
        [one] Se listează mesajele: { $count } mesaj până acum
        [few] Se listează mesajele: { $count } mesaje până acum
       *[other] Se listează mesajele: { $count } de mesaje până acum
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Se descarcă e-mailurile: a mai rămas { $count } conversație
        [few] Se descarcă e-mailurile: au mai rămas { $count } conversații
       *[other] Se descarcă e-mailurile: au mai rămas { $count } de conversații
    }
app-kept-paused-offline = Sunteți offline
app-kept-paused-signed-out = Deconectat. Conectați-vă din nou pentru a continua
app-kept-paused-slow-down = Serverul a cerut încetinirea
app-kept-paused-no-answer = Serverul nu răspunde
app-kept-paused-daily-limit = Limita zilnică de descărcare a fost atinsă
app-kept-paused-retry = { $why }. Nouă încercare la { $time }
app-kept-paused-retry-day = { $why }. Nouă încercare { $when }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Descărcări

## The loading screen, while the first load waits for the server.

app-loading-slow = Serverul de e-mail răspunde greu: o căsuță mare poate dura câteva minute prima dată. Nimbra reîncearcă singură; nu trebuie să faceți nimic.
app-loading-rate-limited = Serviciul de e-mail a cerut o scurtă pauză. Nimbra reîncearcă singură; nu trebuie să faceți nimic.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit), under app-cooldown-title. { $account } is its
# address.
app-cooldown-card = Limita serviciului de e-mail a fost atinsă: { $account }
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Reîncercare în { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Se reîncearcă…
# The card's title, and the notification when that starts.
app-cooldown-title = Sincronizare întreruptă
app-cooldown-body = { $account } a atins limita serviciului său de e-mail. Nimbra reîncearcă singură în { $time }.

## For screen readers: the main window's panes.

# The list of conversations beside the sidebar.
app-list-a11y = Conversații
app-file-window-failed = Fereastra de fișiere nu a putut fi deschisă: { $error }
