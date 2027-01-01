# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Finalizat
reading-delete = Șterge
reading-mark-done = Marchează ca finalizat
reading-snooze = Amână
reading-star = Adaugă stea
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = Citit
reading-word-unread = Necitit
reading-word-move = Mută
reading-remove-star = Elimină steaua
reading-labels = Etichete
reading-tags = Marcaje
reading-move-to = Mută în
reading-move-to-trash = Mută la coș
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Renunță la ciornă
reading-more-actions = Mai multe acțiuni
reading-back-to-list = Înapoi la listă
reading-toggle-list = Afișează sau ascunde lista de mesaje
reading-edit-draft = Editează ciorna
reading-edit-draft-tip = Deschide această ciornă în editor
reading-previous-thread = Conversația anterioară
reading-next-thread = Conversația următoare

# The bar that finds words in the open conversation.
reading-find-placeholder = Caută în această conversație
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } din { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } din { $total }+
reading-find-none = Niciun rezultat
reading-find-previous = Rezultatul anterior
reading-find-next = Rezultatul următor
reading-find-close = Închide
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = Afișează rezultatele din textul restrâns

## A message's header

reading-reply-to-message = Răspunde la acest mesaj
reading-reply-all-to-message = Răspunde tuturor la acest mesaj
reading-forward-message = Redirecționează acest mesaj
reading-text-size = Mărimea textului
reading-message-actions = Mai multe acțiuni pentru acest mesaj
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Până pe { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = către { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = către { $first }, { $second } și încă { $n }
reading-to-you = către dvs.
reading-to-undisclosed = către destinatari nedezvăluiți
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = mine
# The sender, when it is one of the user's own addresses without a name.
reading-me = Eu

## The details card under a message's header

reading-field-from = De la
reading-field-to = Către
reading-field-cc = Cc
reading-field-reply-to = Răspuns către
reading-field-date = Data
# The header as text, copied by "Copy all": one line each.
reading-copied-from = De la: { $value }
reading-copied-to = Către: { $value }
reading-copied-cc = Cc: { $value }
reading-copied-reply-to = Răspuns către: { $value }
reading-copied-date = Data: { $value }
# A pill beside the user's own address.
reading-you = Dvs.
reading-copied = Copiat
reading-copy-all = Copiază tot
reading-copy-address = Copiază adresa
reading-copy-date = Copiază data
reading-code = Cod de verificare
reading-copy-code = Copiază codul

## Attachments

reading-quick-look = Privire rapidă
reading-show-in-folder = Afișează în dosar
reading-add-to-calendar = Adaugă în calendar
reading-event-all-day = Toată ziua
reading-event-range = { $start } – { $end }
reading-event-cancelled = Anulat
reading-event-join = Alătură-te
reading-event-copy-phone = Copiază numărul
reading-saved = Salvat
reading-save-ask = Salvează…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Salvat în { $folder }
reading-save-to = Salvează în { $folder }
reading-save-all = Salvează tot
reading-save-picked = Salvează { $n }
reading-files-dragged = { $n ->
    [one] 1 fișier
    [few] { $n } fișiere
   *[other] { $n } de fișiere
}
reading-save-all-to = Salvează tot în { $folder }
reading-drag-not-ready = { $name } încă se descarcă. Trage-l din nou peste câteva momente.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = FIȘIER
reading-attachments-need-account = Atașamentele necesită un cont conectat.
reading-preview-failed = Fișierul nu a putut fi previzualizat: { $error }
reading-save-failed = Atașamentul nu a putut fi salvat: { $error }
reading-ask-save-failed = Nu s-a putut întreba unde se salvează: { $error }
reading-download-failed = Atașamentul nu a putut fi obținut: { $error }
reading-image-failed = Imaginea nu a putut fi obținută: { $error }
reading-open-not-what-it-says = Acest atașament nu este ceea ce spune numele său, așa că nu a fost deschis.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } nu există, așa că s-a salvat în Descărcări.

## The thread

reading-remove-label = Elimină eticheta
reading-remove-tag = Elimină marcajul
reading-in-trash-own-server = În coșul de gunoi. Serverul de e-mail îl poate șterge după un timp.
reading-in-trash-gmail = În coșul de gunoi. Gmail îl șterge definitiv după 30 de zile.
reading-restore = Restaurează
reading-in-spam = Acest mesaj este în Spam. Aveți grijă cu linkurile și atașamentele lui.
reading-not-spam = Nu este spam
reading-unsubscribe = Dezabonare
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Deschide { $host } în browser pentru dezabonare
reading-unsubscribe-opens-page = Deschide pagina listei în browser pentru dezabonare
reading-unsubscribe-prepares = Pregătește un e-mail de dezabonare pe care să-l trimiteți
reading-unsubscribe-invalid = Adresa de dezabonare a acestei liste nu este validă.
reading-unsubscribe-busy = Terminați sau închideți ce scrieți, apoi faceți din nou clic pe Dezabonare.
reading-unsubscribe-asks = Cere către { $host } să vă dezaboneze, fără a deschide pagina
reading-unsubscribed = Dezabonat
reading-unsubscribe-sent = Cererea de dezabonare a fost trimisă către { $host }.
reading-unsubscribe-refused = { $host } nu a acceptat cererea. Faceți din nou clic pe Dezabonare pentru a deschide pagina.
reading-expand-all = Extinde tot
reading-collapse-all = Restrânge tot
# The button on a reply's quoted history.
reading-quoted-show = Afișează conținutul ascuns
reading-quoted-hide = Ascunde conținutul extins
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } mesaj care nu e în coșul de gunoi
        [few] { $n } mesaje care nu sunt în coșul de gunoi
       *[other] { $n } de mesaje care nu sunt în coșul de gunoi
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } mesaj care nu e în Spam
        [few] { $n } mesaje care nu sunt în Spam
       *[other] { $n } de mesaje care nu sunt în Spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } mesaj șters
        [few] { $n } mesaje șterse
       *[other] { $n } de mesaje șterse
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } mesaj în Spam
        [few] { $n } mesaje în Spam
       *[other] { $n } de mesaje în Spam
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } mesaj în coșul de gunoi sau în Spam
        [few] { $n } mesaje în coșul de gunoi sau în Spam
       *[other] { $n } de mesaje în coșul de gunoi sau în Spam
    }
reading-aside-show = Afișează
reading-message-deleted = Șters
reading-message-in-spam = În spam
reading-message-draft = Ciornă
reading-aside-hide = Ascunde
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } mesaj ascuns
        [few] { $n } mesaje ascunse
       *[other] { $n } de mesaje ascunse
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = de la { $names }
reading-senders-two = { $a } și { $b }
reading-senders-three = { $a }, { $b } și { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } și încă { $n }
        [few] { $a }, { $b } și încă { $n }
       *[other] { $a }, { $b } și încă { $n }
    }

## A message's body

reading-long-message = Mesajul este lung, așa că restul nu este afișat.
reading-show-whole-message = Afișează tot mesajul
reading-images-hidden = Imaginile externe sunt ascunse pentru a vă proteja confidențialitatea.
reading-load-images = Încarcă imaginile
reading-images-off = Imaginile sunt ascunse în vizualizarea cititor.
reading-show-images = Afișează imaginile
reading-images-shown = Imaginile sunt afișate în vizualizarea cititor.
reading-hide-images = Ascunde imaginile
reading-images-always-from = Mereu de la { $sender }
reading-images-unverified = Nimbra nu a putut verifica acest expeditor.
reading-images-failed = Acest e-mail nu a trecut verificarea expeditorului, așa că imaginile sale nu se vor încărca automat.
# An image that is not shown, with its description.
reading-image-alt = Imagine: { $alt }
reading-no-content = Fără conținut
reading-load-failed = Mesajul nu a putut fi încărcat.
reading-message-gone = Mesajul nu mai este pe server.
reading-show-failed = Mesajul nu a putut fi afișat.
reading-try-again = Încearcă din nou
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Rezumat
reading-brief-from =
    { $n ->
        [one] din { $n } mesaj
        [few] din { $n } mesaje
       *[other] din { $n } de mesaje
    }

## Notices

reading-no-html = Mesajul nu are o versiune HTML de afișat.
reading-original-unavailable = Vizualizarea originală nu este disponibilă pe acest sistem.
reading-still-loading = Mesajul încă se încarcă. Încercați din nou peste câteva momente.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Tipărit din Nimbra pe { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Conversație · { $n } mesaj
        [few] Conversație · { $n } mesaje
       *[other] Conversație · { $n } de mesaje
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Mesajul { $place } din { $n }
reading-print-message = Mesaj
reading-print-no-subject = (fără subiect)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = către { $names }
reading-print-cc = cc { $names }
reading-print-opened-pdf = Acest desktop nu are fereastră de tipărire, așa că s-a deschis ca PDF. Tipăriți-l de acolo.
reading-print-failed = Paginile nu au putut fi pregătite pentru tipărire. Încercați din nou peste câteva momente.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Mesajul este prea mare pentru a fi afișat aici.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Semnat
reading-smime-signed-encrypted = Semnat și criptat
reading-smime-unverified = Semnătură neverificată
reading-smime-mismatch = Semnatarul nu corespunde
reading-smime-invalid = Semnătură nevalidă
reading-smime-encrypted = Criptat
reading-smime-locked = Nu se poate decripta
reading-smime-trusted-detail = Semnătura este validă și certificatul ei este de încredere. Mesajul nu s-a schimbat de când a fost semnat.
reading-smime-unverified-detail = Semnătura este validă, dar certificatul ei provine de la o autoritate în care acest { -device } nu are încredere.
reading-smime-mismatch-detail = Semnătura este validă, dar certificatul ei este pentru altă adresă decât cea a expeditorului.
reading-smime-invalid-detail = Mesajul s-a schimbat după ce a fost semnat sau semnătura este deteriorată.
reading-smime-encrypted-detail = Acest mesaj a fost criptat pentru dvs. și decriptat pe acest { -device }.
reading-smime-locked-detail = Acest mesaj este criptat pentru un certificat care nu se află pe acest { -device }. Importați-l în Setări pentru a-l citi.
reading-openpgp-unverified = Semnat, cheie neverificată
reading-openpgp-trusted-detail = Semnătura este validă și ați verificat această cheie OpenPGP. Mesajul nu s-a schimbat de când a fost semnat.
reading-openpgp-unverified-detail = Semnătura este validă. Ca să fiți sigur că cheia este a expeditorului, comparați amprenta ei împreună cu acesta, apoi marcați-o ca verificată în Setări.
reading-openpgp-mismatch-detail = Semnătura este validă, dar cheia ei OpenPGP este pentru altă adresă decât cea a expeditorului.
reading-openpgp-locked-detail = Acest mesaj este criptat cu OpenPGP. Adăugați cheia dvs. OpenPGP în Setări pentru a-l citi.
reading-openpgp-changed = Cheia OpenPGP pentru { $address } s-a schimbat. Înainte să aveți încredere în ea, verificați cu proprietarul că noua amprentă este a lui.
reading-openpgp-changed-before = Înainte: { $fingerprint }
reading-openpgp-changed-now = Acum: { $fingerprint }
reading-openpgp-attached-key = Acest mesaj are atașată o cheie OpenPGP. Adăugați-o ca să îi puteți scrie criptat proprietarului ei.
reading-openpgp-add-key = Adaugă cheia
reading-openpgp-key-added = A fost adăugată cheia OpenPGP pentru { $address }.
reading-openpgp-key-not-added = Cheia nu a putut fi adăugată.

reading-view-eml = Vezi sursa
reading-source-title = Sursa mesajului
reading-source-tab-full = Mesajul complet
reading-source-tab-headers = Antete
reading-source-copy-eml = Copiază sursa
reading-source-copy-headers = Copiază antetele
reading-source-save-eml = Salvează sursa
reading-source-loading = Se încarcă sursa…
reading-source-unavailable = Sursa nu este disponibilă pentru acest mesaj.
reading-source-failed = Nu s-a putut încărca sursa: { $error }
reading-source-truncated = Se afișează primii 256 KB pentru a păstra vizualizarea rapidă. Folosiți Copiază sursa sau Salvează sursa pentru mesajul complet.
reading-source-too-large = Acest mesaj depășește 10 MB, așa că nu a fost copiat în clipboard. Folosiți Salvează sursa.
reading-source-copied = Sursa a fost copiată
reading-source-saved = Salvat: { $name }
notes-add = Adaugă o notă
notes-edit = Editează nota
notes-placeholder = Scrieți-vă o notă…
notes-save = Salvează nota
notes-delete = Șterge nota
notes-deleted = Notă ștearsă


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = Răspunde mai târziu
reply-later-remove = Elimină din Răspunde mai târziu
reply-later-added = { $n ->
    [one] Adăugată la Răspunde mai târziu
    [few] { $n } adăugate la Răspunde mai târziu
   *[other] { $n } adăugate la Răspunde mai târziu
}
reply-later-removed = { $n ->
    [one] Eliminată din Răspunde mai târziu
    [few] { $n } eliminate din Răspunde mai târziu
   *[other] { $n } eliminate din Răspunde mai târziu
}
# Over the pile's list.
reply-later-count = { $n ->
    [one] 1 de răspuns
    [few] { $n } de răspuns
   *[other] { $n } de răspuns
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = Răspunde la rând
reply-later-skip = Omite
reply-later-stop = Oprește
reply-later-all-answered = Toate au primit răspuns
reply-later-empty-title = Nimic de răspuns
reply-later-empty-line = Conversațiile pe care le puneți în Răspunde mai târziu așteaptă aici.

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = Mesaj de la { $sender }, { $when }
reading-message-draft-a11y = Ciornă de la { $sender }, { $when }
reading-attachments-a11y = Atașamente
reading-more-files = Încă { $n }
reading-more-files-a11y =
    { $n ->
        [one] Arată încă { $n } atașament
        [few] Arată încă { $n } atașamente
       *[other] Arată încă { $n } de atașamente
    }
reading-labels-a11y = Etichete

reading-also-in = Și în { $accounts }

screener-ask = { $name } vă scrie pentru prima dată. Acceptați mesajele?
screener-yes = Acceptă
screener-no = Blochează
screener-yes-tip = Acceptă: mesajele ajung de acum în Inbox
screener-no-tip = Blochează: mesajele ajung de acum la Blocați
screener-let-in = { $name } vă poate scrie acum
screener-offline = Sunteți offline. Blocarea unui expeditor necesită o conexiune.
screener-not-saved = Această setare nu a putut fi modificată.
scam-careful = Aveți grijă cu acest e-mail.
scam-title = Acest mesaj poate fi o înșelătorie
scam-title-company = Este posibil ca mesajul să nu fie de la { $company }
scam-look-alike = Mesajul a venit de la { $domain }, care seamănă cu { $like }, dar este alt site.
scam-name-in-domain = Mesajul a venit de la { $domain }, care folosește numele { $like }, dar este alt site.
scam-other-ending = Mesajul a venit de la { $domain }, nu de la { $like }.
scam-claims-company = Numele expeditorului este „{ $name }”, dar mesajul a venit de la { $domain }.
scam-personal-mailbox = Numele expeditorului este „{ $name }”, dar mesajul a venit dintr-o căsuță personală, { $address }.
scam-unreadable-sender = Numele expeditorului este „{ $name }”, dar adresa lui nu poate fi citită.
scam-hosted-page = Un link duce la { $opens }, un serviciu unde oricine poate crea o pagină.
scam-link-mismatch = Un link arată { $shown }, dar deschide { $opens }.
scam-link-look-alike = Un link arată { $shown }, dar deschide { $opens }, care doar pare același site.
scam-opens-look-alike = Un link deschide { $opens }, făcut să semene cu { $like }.
scam-number-link = Un link deschide o adresă formată doar din numere, { $opens }.
scam-known-name = { $name } scrie de obicei de la { $usual }, nu de la { $address }.
scam-failed-checks = Mesajul pretinde că este de la { $domain }, dar nu a trecut verificările care ar dovedi acest lucru.
scam-address-in-name = Numele expeditorului arată o adresă de e-mail care nu este a lui: { $name }.
scam-risky-file = Fișierul { $name } poate dăuna computerului.
scam-replies-elsewhere = Răspunsurile ajung la altă adresă, { $address }.
scam-first-from-domain = De obicei nu primiți e-mailuri de la { $domain }.
scam-nameless = Mesajul a venit de la { $domain }, dar linkurile lui duc la { $opens }, iar textul nu pomenește niciunul dintre ele.
scam-hidden-text = Mesajul ascunde mult text, un truc pentru a trece de filtrele de spam.
scam-impossible-address = Adresa expeditorului, { $address }, nu poate fi reală.
scam-odd-letters = În „{ $text }” sunt ascunse litere invizibile sau asemănătoare cu altele.
scam-your-name = Numele expeditorului este { $name }, adică al dvs., dar mesajul a venit din altă parte.
scam-mailbox-notice = Mesajul este despre căsuța dvs. poștală, dar nimic nu arată că l-a trimis furnizorul dvs. de e-mail.
scam-greets-by-address = Mesajul vi se adresează cu adresa de e-mail, nu cu numele.
scam-only-picture = Mesajul este doar o imagine și nimic nu dovedește cine l-a trimis.
scam-to-spam = Mută în Spam
scam-trust = Acordă încredere expeditorului
scam-link-title = Acest link duce în altă parte
scam-link-detail = Textul spune { $shown }, dar linkul deschide { $opens }.
scam-link-stay = Nu deschide
scam-link-open = Deschide oricum

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = Istoric cu { $name }
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = Afișează tot
reading-person-none = Nicio altă conversație
reading-person-about = Despre expeditor
reading-person-count =
    { $n ->
        [one] { $n } altă conversație
        [few] { $n } alte conversații
       *[other] { $n } de alte conversații
    }
reading-person-count-over = Peste { $n } de alte conversații
reading-person-show-in = Afișează mereu în
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }: { $text }
