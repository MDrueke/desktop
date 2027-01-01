# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Ferdig
reading-delete = Slett
reading-mark-done = Marker som ferdig
reading-snooze = Slumre
reading-star = Stjernemerk
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = Lest
reading-word-unread = Ulest
reading-word-move = Flytt
reading-remove-star = Fjern stjerne
reading-labels = Etiketter
reading-tags = Stikkord
reading-move-to = Flytt til
reading-move-to-trash = Flytt til papirkurven
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Forkast utkast
reading-more-actions = Flere handlinger
reading-back-to-list = Tilbake til listen
reading-toggle-list = Vis eller skjul meldingslisten
reading-edit-draft = Rediger utkast
reading-edit-draft-tip = Åpne dette utkastet i redigeringsprogrammet
reading-previous-thread = Forrige samtale
reading-next-thread = Neste samtale

# The bar that finds words in the open conversation.
reading-find-placeholder = Finn i denne samtalen
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } av { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } av { $total }+
reading-find-none = Ingen treff
reading-find-previous = Forrige treff
reading-find-next = Neste treff
reading-find-close = Lukk
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = Vis treff i sammenfoldet tekst

## A message's header

reading-reply-to-message = Svar på denne meldingen
reading-reply-all-to-message = Svar alle på denne meldingen
reading-forward-message = Videresend denne meldingen
reading-text-size = Tekststørrelse
reading-message-actions = Flere handlinger for denne meldingen
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Til { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = til { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = til { $first }, { $second } og { $n } til
reading-to-you = til deg
reading-to-undisclosed = til skjulte mottakere
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = meg
# The sender, when it is one of the user's own addresses without a name.
reading-me = Meg

## The details card under a message's header

reading-field-from = Fra
reading-field-to = Til
reading-field-cc = Kopi
reading-field-reply-to = Svar til
reading-field-date = Dato
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Fra: { $value }
reading-copied-to = Til: { $value }
reading-copied-cc = Kopi: { $value }
reading-copied-reply-to = Svar til: { $value }
reading-copied-date = Dato: { $value }
# A pill beside the user's own address.
reading-you = Deg
reading-copied = Kopiert
reading-copy-all = Kopier alt
reading-copy-address = Kopier adresse
reading-copy-date = Kopier dato
reading-code = Bekreftelseskode
reading-copy-code = Kopier kode

## Attachments

reading-quick-look = Hurtigvisning
reading-show-in-folder = Vis i mappe
reading-add-to-calendar = Legg til i kalender
reading-event-all-day = Hele dagen
reading-event-range = { $start } – { $end }
reading-event-cancelled = Avlyst
reading-event-join = Bli med
reading-event-copy-phone = Kopier nummer
reading-saved = Lagret
reading-save-ask = Lagre…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Lagret i { $folder }
reading-save-to = Lagre i { $folder }
reading-save-all = Lagre alle
reading-save-picked = Lagre { $n }
reading-files-dragged = { $n ->
    [one] 1 fil
   *[other] { $n } filer
}
reading-save-all-to = Lagre alle i { $folder }
reading-drag-not-ready = { $name } lastes fortsatt ned. Dra den ut igjen om litt.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = FIL
reading-attachments-need-account = Vedlegg krever en tilkoblet konto.
reading-preview-failed = Kunne ikke forhåndsvise filen: { $error }
reading-save-failed = Kunne ikke lagre vedlegget: { $error }
reading-ask-save-failed = Kunne ikke spørre hvor det skal lagres: { $error }
reading-download-failed = Kunne ikke hente vedlegget: { $error }
reading-image-failed = Kunne ikke hente bildet: { $error }
reading-open-not-what-it-says = Dette vedlegget er ikke det navnet sier, så det ble ikke åpnet.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } finnes ikke, så det ble lagret i Nedlastinger.

## The thread

reading-remove-label = Fjern etikett
reading-remove-tag = Fjern stikkord
reading-in-trash-own-server = I papirkurven. E-posttjeneren din kan slette den etter en stund.
reading-in-trash-gmail = I papirkurven. Gmail sletter den for godt etter 30 dager.
reading-restore = Gjenopprett
reading-in-spam = Denne meldingen er i Søppelpost. Vær forsiktig med lenkene og vedleggene.
reading-not-spam = Ikke søppelpost
reading-unsubscribe = Avslutt abonnement
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Åpner { $host } i nettleseren for å avslutte abonnementet
reading-unsubscribe-opens-page = Åpner listens side i nettleseren for å avslutte abonnementet
reading-unsubscribe-prepares = Klargjør en avmeldings-e-post som du kan sende
reading-unsubscribe-invalid = Avmeldingsadressen til denne listen er ikke gyldig.
reading-unsubscribe-busy = Fullfør eller lukk det du skriver, og klikk så på Avslutt abonnement igjen.
reading-unsubscribe-asks = Ber { $host } om å avslutte abonnementet ditt, uten å åpne siden
reading-unsubscribed = Abonnement avsluttet
reading-unsubscribe-sent = { $host } er bedt om å avslutte abonnementet ditt.
reading-unsubscribe-refused = { $host } godtok ikke forespørselen. Klikk på Avslutt abonnement igjen for å åpne siden.
reading-expand-all = Utvid alle
reading-collapse-all = Skjul alle
# The button on a reply's quoted history.
reading-quoted-show = Vis forkortet innhold
reading-quoted-hide = Skjul utvidet innhold
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } melding som ikke er i Papirkurv
       *[other] { $n } meldinger som ikke er i Papirkurv
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } melding som ikke er i Søppelpost
       *[other] { $n } meldinger som ikke er i Søppelpost
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } slettet melding
       *[other] { $n } slettede meldinger
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } melding i Søppelpost
       *[other] { $n } meldinger i Søppelpost
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } melding i Papirkurv eller Søppelpost
       *[other] { $n } meldinger i Papirkurv eller Søppelpost
    }
reading-aside-show = Vis
reading-message-deleted = Slettet
reading-message-in-spam = I søppelpost
reading-message-draft = Utkast
reading-aside-hide = Skjul
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } skjult melding
       *[other] { $n } skjulte meldinger
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = fra { $names }
reading-senders-two = { $a } og { $b }
reading-senders-three = { $a }, { $b } og { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } og { $n } annen
       *[other] { $a }, { $b } og { $n } andre
    }

## A message's body

reading-long-message = Denne meldingen er lang, så resten av den vises ikke.
reading-show-whole-message = Vis hele meldingen
reading-images-hidden = Eksterne bilder er skjult for å beskytte personvernet ditt.
reading-load-images = Last inn bilder
reading-images-off = Bilder er skjult i lesevisning.
reading-show-images = Vis bilder
reading-images-shown = Bilder vises i lesevisning.
reading-hide-images = Skjul bilder
reading-images-always-from = Alltid fra { $sender }
reading-images-unverified = Nimbra kunne ikke bekrefte denne avsenderen.
reading-images-failed = Denne e-posten besto ikke avsenderens kontroll, så bildene lastes ikke inn automatisk.
# An image that is not shown, with its description.
reading-image-alt = Bilde: { $alt }
reading-no-content = Uten innhold
reading-load-failed = Denne meldingen kunne ikke lastes inn.
reading-message-gone = Denne meldingen finnes ikke lenger på serveren.
reading-show-failed = Denne meldingen kunne ikke vises.
reading-try-again = Prøv igjen
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Sammendrag
reading-brief-from =
    { $n ->
        [one] fra { $n } melding
       *[other] fra { $n } meldinger
    }

## Notices

reading-no-html = Denne meldingen har ingen HTML-versjon å vise.
reading-original-unavailable = Originalvisningen er ikke tilgjengelig på dette systemet.
reading-still-loading = Meldingen lastes fortsatt inn. Prøv igjen om et øyeblikk.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Skrevet ut fra Nimbra { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Samtale · { $n } melding
       *[other] Samtale · { $n } meldinger
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Melding { $place } av { $n }
reading-print-message = Melding
reading-print-no-subject = (uten emne)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = til { $names }
reading-print-cc = kopi { $names }
reading-print-opened-pdf = Skrivebordet har ingen utskriftsdialog, så det ble åpnet som PDF. Skriv det ut derfra.
reading-print-failed = Sidene kunne ikke gjøres klare for utskrift. Prøv igjen om et øyeblikk.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Denne meldingen er for stor til å vises her.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } kB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Signert
reading-smime-signed-encrypted = Signert og kryptert
reading-smime-unverified = Signaturen er ikke bekreftet
reading-smime-mismatch = Underskriver stemmer ikke
reading-smime-invalid = Ugyldig signatur
reading-smime-encrypted = Kryptert
reading-smime-locked = Kan ikke dekrypteres
reading-smime-trusted-detail = Signaturen er gyldig, og sertifikatet er klarert. Meldingen er ikke endret siden den ble signert.
reading-smime-unverified-detail = Signaturen er gyldig, men sertifikatet kommer fra en utsteder som ikke er klarert på denne { -device }.
reading-smime-mismatch-detail = Signaturen er gyldig, men sertifikatet gjelder en annen adresse enn avsenderens.
reading-smime-invalid-detail = Meldingen er endret etter at den ble signert, eller signaturen er skadet.
reading-smime-encrypted-detail = Denne meldingen ble kryptert for deg og dekryptert på denne { -device }.
reading-smime-locked-detail = Denne meldingen er kryptert for et sertifikat som ikke finnes på denne { -device }. Importer det i Innstillinger for å lese den.
reading-openpgp-unverified = Signert, nøkkelen er ikke bekreftet
reading-openpgp-trusted-detail = Signaturen er gyldig, og du har bekreftet denne OpenPGP-nøkkelen. Meldingen er ikke endret siden den ble signert.
reading-openpgp-unverified-detail = Signaturen er gyldig. For å være sikker på at nøkkelen tilhører avsenderen, sammenlign fingeravtrykket med vedkommende, og marker den deretter som bekreftet i Innstillinger.
reading-openpgp-mismatch-detail = Signaturen er gyldig, men OpenPGP-nøkkelen gjelder en annen adresse enn avsenderens.
reading-openpgp-locked-detail = Denne meldingen er kryptert med OpenPGP. Legg til OpenPGP-nøkkelen din i Innstillinger for å lese den.
reading-openpgp-changed = OpenPGP-nøkkelen for { $address } er endret. Før du stoler på den, bør du sjekke med vedkommende at det nye fingeravtrykket er deres.
reading-openpgp-changed-before = Før: { $fingerprint }
reading-openpgp-changed-now = Nå: { $fingerprint }
reading-openpgp-attached-key = Denne meldingen har en OpenPGP-nøkkel vedlagt. Legg den til for å skrive kryptert til eieren.
reading-openpgp-add-key = Legg til nøkkel
reading-openpgp-key-added = La til OpenPGP-nøkkelen for { $address }.
reading-openpgp-key-not-added = Nøkkelen kunne ikke legges til.

reading-view-eml = Vis kildekode
reading-source-title = Meldingens kildekode
reading-source-tab-full = Hele meldingen
reading-source-tab-headers = Hoder
reading-source-copy-eml = Kopier kildekode
reading-source-copy-headers = Kopier hoder
reading-source-save-eml = Lagre kildekode
reading-source-loading = Laster kildekode…
reading-source-unavailable = Kildekoden er ikke tilgjengelig for denne meldingen.
reading-source-failed = Kunne ikke laste kildekoden: { $error }
reading-source-truncated = Viser de første 256 KB for å holde visningen rask. Bruk Kopier kildekode eller Lagre kildekode for hele meldingen.
reading-source-too-large = Denne meldingen er større enn 10 MB, så den ble ikke kopiert til utklippstavlen. Bruk Lagre kildekode i stedet.
reading-source-copied = Kildekode kopiert
reading-source-saved = Lagret { $name }
notes-add = Legg til notat
notes-edit = Rediger notat
notes-placeholder = Skriv et notat til deg selv …
notes-save = Lagre notat
notes-delete = Slett notat
notes-deleted = Notat slettet


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = Svar senere
reply-later-remove = Fjern fra Svar senere
reply-later-added = { $n ->
    [one] Lagt til i Svar senere
   *[other] { $n } lagt til i Svar senere
}
reply-later-removed = { $n ->
    [one] Fjernet fra Svar senere
   *[other] { $n } fjernet fra Svar senere
}
# Over the pile's list.
reply-later-count = { $n ->
    [one] 1 å svare på
   *[other] { $n } å svare på
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = Svar på rad
reply-later-skip = Hopp over
reply-later-stop = Stopp
reply-later-all-answered = Alle besvart
reply-later-empty-title = Ingenting å svare på
reply-later-empty-line = Samtaler du legger i Svar senere, venter her.

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = Melding fra { $sender }, { $when }
reading-message-draft-a11y = Utkast fra { $sender }, { $when }
reading-attachments-a11y = Vedlegg
reading-more-files = +{ $n } til
reading-more-files-a11y =
    { $n ->
        [one] Vis { $n } vedlegg til
       *[other] Vis { $n } vedlegg til
    }
reading-labels-a11y = Etiketter

reading-also-in = Også i { $accounts }

screener-ask = { $name } skriver til deg for første gang. Vil du godta e-posten?
screener-yes = Godta
screener-no = Blokker
screener-yes-tip = Godta: e-posten går til innboksen fra nå av
screener-no-tip = Blokker: e-posten går til Blokkert fra nå av
screener-let-in = { $name } kan nå skrive til deg
screener-offline = Du er frakoblet. Å blokkere en avsender krever tilkobling.
screener-not-saved = Innstillingen kunne ikke endres.
scam-careful = Vær forsiktig med denne e-posten.
scam-title = Denne meldingen kan være svindel
scam-title-company = Dette er kanskje ikke fra { $company }
scam-look-alike = Meldingen kom fra { $domain }, som ligner { $like }, men er et annet nettsted.
scam-name-in-domain = Meldingen kom fra { $domain }, som bruker navnet til { $like }, men er et annet nettsted.
scam-other-ending = Meldingen kom fra { $domain }, ikke { $like }.
scam-claims-company = Avsendernavnet er «{ $name }», men meldingen kom fra { $domain }.
scam-personal-mailbox = Avsendernavnet er «{ $name }», men meldingen kom fra en privat postkasse, { $address }.
scam-unreadable-sender = Avsendernavnet er «{ $name }», men adressen kan ikke leses.
scam-hosted-page = En lenke går til { $opens }, en tjeneste der hvem som helst kan lage en side.
scam-link-mismatch = En lenke viser { $shown }, men åpner { $opens }.
scam-link-look-alike = En lenke viser { $shown }, men åpner { $opens }, som bare ligner på samme nettsted.
scam-opens-look-alike = En lenke åpner { $opens }, laget for å ligne { $like }.
scam-number-link = En lenke åpner en ren talladresse, { $opens }.
scam-known-name = { $name } skriver vanligvis fra { $usual }, ikke { $address }.
scam-failed-checks = Meldingen sier at den er fra { $domain }, men besto ikke kontrollene som ville bevist det.
scam-address-in-name = Avsendernavnet viser en e-postadresse som ikke er avsenderens: { $name }.
scam-risky-file = Filen { $name } kan skade datamaskinen din.
scam-replies-elsewhere = Svar går til en annen adresse, { $address }.
scam-first-from-domain = Du får vanligvis ikke e-post fra { $domain }.
scam-nameless = Meldingen kom fra { $domain }, men lenkene går til { $opens }, og teksten nevner ingen av dem.
scam-hidden-text = Meldingen skjuler mye tekst, et triks for å komme forbi søppelpostfiltre.
scam-impossible-address = Avsenderadressen { $address } kan ikke være ekte.
scam-odd-letters = Usynlige bokstaver eller bokstaver som ligner andre, er skjult i «{ $text }».
scam-your-name = Avsendernavnet viser { $name }, som er ditt, men meldingen kom fra et annet sted.
scam-mailbox-notice = Meldingen handler om postkassen din, men ingenting viser at e-postleverandøren din har sendt den.
scam-greets-by-address = Meldingen hilser deg med e-postadressen din, ikke navnet ditt.
scam-only-picture = Meldingen er bare et bilde, og ingenting beviser hvem som har sendt den.
scam-to-spam = Flytt til Søppelpost
scam-trust = Stol på denne avsenderen
scam-link-title = Denne lenken går et annet sted
scam-link-detail = Teksten sier { $shown }, men lenken åpner { $opens }.
scam-link-stay = Ikke åpne
scam-link-open = Åpne likevel

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = Historikk med { $name }
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = Vis alle
reading-person-none = Ingen andre samtaler
reading-person-about = Om avsenderen
reading-person-count =
    { $n ->
        [one] { $n } annen samtale
       *[other] { $n } andre samtaler
    }
reading-person-count-over = Mer enn { $n } andre samtaler
reading-person-show-in = Vis alltid i
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }: { $text }
