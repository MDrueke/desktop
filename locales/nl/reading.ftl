# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Klaar
reading-delete = Verwijder
reading-mark-done = Markeer als klaar
reading-snooze = Stel uit
reading-star = Markeer met ster
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = Gelezen
reading-word-unread = Ongelezen
reading-word-move = Verplaats
reading-remove-star = Verwijder ster
reading-labels = Labels
reading-tags = Tags
reading-move-to = Verplaats naar
reading-move-to-trash = Verplaats naar prullenmand
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Gooi concept weg
reading-more-actions = Meer acties
reading-back-to-list = Terug naar lijst
reading-toggle-list = Toon of verberg berichtenlijst
reading-edit-draft = Wijzig concept
reading-edit-draft-tip = Open dit concept in de editor
reading-previous-thread = Vorig gesprek
reading-next-thread = Volgend gesprek

# The bar that finds words in the open conversation.
reading-find-placeholder = Zoek in dit gesprek
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } van { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } van { $total }+
reading-find-none = Geen overeenkomsten
reading-find-previous = Vorige overeenkomst
reading-find-next = Volgende overeenkomst
reading-find-close = Sluit
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = Toon overeenkomsten in ingeklapte tekst

## A message's header

reading-reply-to-message = Beantwoord dit bericht
reading-reply-all-to-message = Beantwoord dit bericht aan allen
reading-forward-message = Stuur dit bericht door
reading-text-size = Tekstgrootte
reading-message-actions = Meer acties voor dit bericht
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Tot { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = aan { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = aan { $first }, { $second } en nog { $n }
reading-to-you = aan jou
reading-to-undisclosed = aan verborgen ontvangers
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = mij
# The sender, when it is one of the user's own addresses without a name.
reading-me = Ik

## The details card under a message's header

reading-field-from = Van
reading-field-to = Aan
reading-field-cc = Cc
reading-field-reply-to = Antwoord aan
reading-field-date = Datum
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Van: { $value }
reading-copied-to = Aan: { $value }
reading-copied-cc = Cc: { $value }
reading-copied-reply-to = Antwoord aan: { $value }
reading-copied-date = Datum: { $value }
# A pill beside the user's own address.
reading-you = Jij
reading-copied = Gekopieerd
reading-copy-all = Kopieer alles
reading-copy-address = Kopieer adres
reading-copy-date = Kopieer datum
reading-code = Verificatiecode
reading-copy-code = Kopieer code

## Attachments

reading-quick-look = Snel bekijken
reading-show-in-folder = Toon in map
reading-add-to-calendar = Aan agenda toevoegen
reading-event-all-day = Hele dag
reading-event-range = { $start } – { $end }
reading-event-cancelled = Geannuleerd
reading-event-join = Deelnemen
reading-event-copy-phone = Nummer kopiëren
reading-saved = Bewaard
reading-save-ask = Bewaar…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Bewaard in { $folder }
reading-save-to = Bewaar in { $folder }
reading-save-all = Alles bewaren
reading-save-picked = { $n } bewaren
reading-files-dragged = { $n ->
    [one] 1 bestand
   *[other] { $n } bestanden
}
reading-save-all-to = Alles bewaren in { $folder }
reading-drag-not-ready = { $name } wordt nog gedownload. Sleep het zo meteen opnieuw.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = BESTAND
reading-attachments-need-account = Bijlagen hebben een verbonden account nodig.
reading-preview-failed = Kan het bestand niet weergeven: { $error }
reading-save-failed = Kan de bijlage niet bewaren: { $error }
reading-ask-save-failed = Kan niet vragen waar het bewaard moet worden: { $error }
reading-download-failed = Kan de bijlage niet ophalen: { $error }
reading-image-failed = Kan de afbeelding niet ophalen: { $error }
reading-open-not-what-it-says = Deze bijlage is niet wat de naam zegt, dus is ze niet geopend.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } bestaat niet, dus het is bewaard in Downloads.

## The thread

reading-remove-label = Verwijder label
reading-remove-tag = Verwijder tag
reading-in-trash-own-server = In de prullenmand. Je mailserver kan het na een tijd verwijderen.
reading-in-trash-gmail = In de prullenmand. Gmail verwijdert het na 30 dagen definitief.
reading-restore = Zet terug
reading-in-spam = Dit bericht staat in Spam. Wees voorzichtig met de links en bijlagen.
reading-not-spam = Geen spam
reading-unsubscribe = Meld af
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Opent { $host } in je browser om je af te melden
reading-unsubscribe-opens-page = Opent de pagina van de lijst in je browser om je af te melden
reading-unsubscribe-prepares = Maakt een afmeldbericht klaar dat je kunt versturen
reading-unsubscribe-invalid = Het afmeldadres van deze lijst is niet geldig.
reading-unsubscribe-busy = Maak af of sluit wat je schrijft, en klik dan opnieuw op Meld af.
reading-unsubscribe-asks = Vraagt { $host } om je af te melden, zonder de pagina te openen
reading-unsubscribed = Afgemeld
reading-unsubscribe-sent = { $host } is gevraagd je af te melden.
reading-unsubscribe-refused = { $host } heeft het verzoek niet geaccepteerd. Klik opnieuw op Meld af om de pagina te openen.
reading-expand-all = Vouw alles uit
reading-collapse-all = Vouw alles in
# The button on a reply's quoted history.
reading-quoted-show = Toon ingekorte inhoud
reading-quoted-hide = Verberg uitgevouwen inhoud
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } bericht niet in de prullenmand
       *[other] { $n } berichten niet in de prullenmand
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } bericht niet in Spam
       *[other] { $n } berichten niet in Spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } verwijderd bericht
       *[other] { $n } verwijderde berichten
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } bericht in Spam
       *[other] { $n } berichten in Spam
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } bericht in prullenmand of Spam
       *[other] { $n } berichten in prullenmand of Spam
    }
reading-aside-show = Toon
reading-message-deleted = Verwijderd
reading-message-in-spam = In spam
reading-message-draft = Concept
reading-aside-hide = Verberg
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } verborgen bericht
       *[other] { $n } verborgen berichten
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = van { $names }
reading-senders-two = { $a } en { $b }
reading-senders-three = { $a }, { $b } en { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } en { $n } ander
       *[other] { $a }, { $b } en { $n } anderen
    }

## A message's body

reading-long-message = Dit bericht is lang, dus de rest wordt niet getoond.
reading-show-whole-message = Toon het hele bericht
reading-images-hidden = Externe afbeeldingen zijn verborgen om je privacy te beschermen.
reading-load-images = Laad afbeeldingen
reading-images-off = Afbeeldingen zijn verborgen in de lezerweergave.
reading-show-images = Toon afbeeldingen
reading-images-shown = Afbeeldingen worden getoond in de lezerweergave.
reading-hide-images = Verberg afbeeldingen
reading-images-always-from = Altijd van { $sender }
reading-images-unverified = Nimbra kon deze afzender niet verifiëren.
reading-images-failed = Deze e-mail is niet door de controle van de afzender gekomen, dus de afbeeldingen worden niet automatisch geladen.
# An image that is not shown, with its description.
reading-image-alt = Afbeelding: { $alt }
reading-no-content = Geen inhoud
reading-load-failed = Dit bericht kon niet worden geladen.
reading-message-gone = Dit bericht staat niet meer op de server.
reading-show-failed = Dit bericht kon niet worden getoond.
reading-try-again = Probeer opnieuw
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Samenvatting
reading-brief-from =
    { $n ->
        [one] uit { $n } bericht
       *[other] uit { $n } berichten
    }

## Notices

reading-no-html = Dit bericht heeft geen HTML-versie om te tonen.
reading-original-unavailable = De originele weergave is niet beschikbaar op dit systeem.
reading-still-loading = Het bericht wordt nog geladen. Probeer het zo opnieuw.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Afgedrukt vanuit Nimbra op { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Gesprek · { $n } bericht
       *[other] Gesprek · { $n } berichten
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Bericht { $place } van { $n }
reading-print-message = Bericht
reading-print-no-subject = (geen onderwerp)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = aan { $names }
reading-print-cc = cc { $names }
reading-print-opened-pdf = Dit bureaublad heeft geen afdrukvenster, dus het is als pdf geopend. Druk het daar af.
reading-print-failed = De pagina’s konden niet klaargemaakt worden om af te drukken. Probeer het zo opnieuw.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Dit bericht is te groot om hier te tonen.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } kB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Ondertekend
reading-smime-signed-encrypted = Ondertekend en versleuteld
reading-smime-unverified = Handtekening niet geverifieerd
reading-smime-mismatch = Ondertekenaar klopt niet
reading-smime-invalid = Handtekening ongeldig
reading-smime-encrypted = Versleuteld
reading-smime-locked = Kan niet ontsleutelen
reading-smime-trusted-detail = De handtekening is geldig en het certificaat wordt vertrouwd. Het bericht is niet veranderd sinds het is ondertekend.
reading-smime-unverified-detail = De handtekening is geldig, maar het certificaat komt van een instantie die deze { -device } niet vertrouwt.
reading-smime-mismatch-detail = De handtekening is geldig, maar het certificaat is voor een ander adres dan dat van de afzender.
reading-smime-invalid-detail = Het bericht is veranderd nadat het is ondertekend, of de handtekening is beschadigd.
reading-smime-encrypted-detail = Dit bericht is voor jou versleuteld en op deze { -device } ontsleuteld.
reading-smime-locked-detail = Dit bericht is versleuteld voor een certificaat dat niet op deze { -device } staat. Importeer het in Instellingen om het te lezen.
reading-openpgp-unverified = Ondertekend, sleutel niet geverifieerd
reading-openpgp-trusted-detail = De handtekening is geldig en je hebt deze OpenPGP-sleutel geverifieerd. Het bericht is niet veranderd sinds het is ondertekend.
reading-openpgp-unverified-detail = De handtekening is geldig. Vergelijk de vingerafdruk met de afzender om zeker te weten dat de sleutel van hen is, en markeer hem daarna als geverifieerd in Instellingen.
reading-openpgp-mismatch-detail = De handtekening is geldig, maar de OpenPGP-sleutel is voor een ander adres dan dat van de afzender.
reading-openpgp-locked-detail = Dit bericht is versleuteld met OpenPGP. Voeg je OpenPGP-sleutel toe in Instellingen om het te lezen.
reading-openpgp-changed = De OpenPGP-sleutel van { $address } is veranderd. Controleer met hen of de nieuwe vingerafdruk van hen is voordat je hem vertrouwt.
reading-openpgp-changed-before = Voorheen: { $fingerprint }
reading-openpgp-changed-now = Nu: { $fingerprint }
reading-openpgp-attached-key = Bij dit bericht zit een OpenPGP-sleutel. Voeg hem toe om de eigenaar versleuteld te schrijven.
reading-openpgp-add-key = Voeg sleutel toe
reading-openpgp-key-added = OpenPGP-sleutel van { $address } toegevoegd.
reading-openpgp-key-not-added = Die sleutel kon niet worden toegevoegd.

reading-view-eml = Bron weergeven
reading-source-title = Bron van bericht
reading-source-tab-full = Volledig bericht
reading-source-tab-headers = Kopregels
reading-source-copy-eml = Bron kopiëren
reading-source-copy-headers = Kopregels kopiëren
reading-source-save-eml = Bron opslaan
reading-source-loading = Bron laden…
reading-source-unavailable = De bron is niet beschikbaar voor dit bericht.
reading-source-failed = Kan bron niet laden: { $error }
reading-source-truncated = De eerste 256 KB worden getoond om de weergave soepel te houden. Gebruik Bron kopiëren of Bron opslaan voor het volledige bericht.
reading-source-too-large = Dit bericht is groter dan 10 MB en is daarom niet naar het klembord gekopieerd. Gebruik Bron opslaan.
reading-source-copied = Bron gekopieerd
reading-source-saved = { $name } opgeslagen
notes-add = Notitie toevoegen
notes-edit = Notitie bewerken
notes-placeholder = Schrijf een notitie voor jezelf…
notes-save = Notitie bewaren
notes-delete = Notitie verwijderen
notes-deleted = Notitie verwijderd


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = Later beantwoorden
reply-later-remove = Verwijder uit Later beantwoorden
reply-later-added = { $n ->
    [one] Toegevoegd aan Later beantwoorden
   *[other] { $n } toegevoegd aan Later beantwoorden
}
reply-later-removed = { $n ->
    [one] Verwijderd uit Later beantwoorden
   *[other] { $n } verwijderd uit Later beantwoorden
}
# Over the pile's list.
reply-later-count = { $n ->
    [one] 1 om te beantwoorden
   *[other] { $n } om te beantwoorden
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = Achter elkaar beantwoorden
reply-later-skip = Sla over
reply-later-stop = Stop
reply-later-all-answered = Alles beantwoord
reply-later-empty-title = Niets om te beantwoorden
reply-later-empty-line = Gesprekken die je in Later beantwoorden zet, wachten hier.

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = Bericht van { $sender }, { $when }
reading-message-draft-a11y = Concept van { $sender }, { $when }
reading-attachments-a11y = Bijlagen
reading-more-files = +{ $n } meer
reading-more-files-a11y =
    { $n ->
        [one] Nog { $n } bijlage tonen
       *[other] Nog { $n } bijlagen tonen
    }
reading-labels-a11y = Labels

reading-also-in = Ook in { $accounts }

screener-ask = { $name } schrijft je voor het eerst. E-mail accepteren?
screener-yes = Accepteren
screener-no = Blokkeren
screener-yes-tip = Accepteren: e-mail gaat voortaan naar je inbox
screener-no-tip = Blokkeren: e-mail gaat voortaan naar Geblokkeerd
screener-let-in = { $name } kan je nu schrijven
screener-offline = Je bent offline. Een afzender blokkeren vraagt om een verbinding.
screener-not-saved = Deze instelling kon niet worden gewijzigd.
scam-careful = Wees voorzichtig met deze e-mail.
scam-title = Dit bericht is mogelijk oplichting
scam-title-company = Dit is misschien niet van { $company }
scam-look-alike = Het bericht kwam van { $domain }, dat op { $like } lijkt maar een andere site is.
scam-name-in-domain = Het bericht kwam van { $domain }, dat de naam van { $like } gebruikt maar een andere site is.
scam-other-ending = Het bericht kwam van { $domain }, niet van { $like }.
scam-claims-company = De naam van de afzender is ‘{ $name }’, maar het bericht kwam van { $domain }.
scam-personal-mailbox = De naam van de afzender is ‘{ $name }’, maar het bericht kwam van een persoonlijke mailbox, { $address }.
scam-unreadable-sender = De naam van de afzender is ‘{ $name }’, maar het adres is niet te lezen.
scam-hosted-page = Een link gaat naar { $opens }, een dienst waar iedereen een pagina kan maken.
scam-link-mismatch = Een link toont { $shown } maar opent { $opens }.
scam-link-look-alike = Een link toont { $shown } maar opent { $opens }, dat alleen op dezelfde site lijkt.
scam-opens-look-alike = Een link opent { $opens }, gemaakt om op { $like } te lijken.
scam-number-link = Een link opent een kaal nummeradres, { $opens }.
scam-known-name = { $name } schrijft meestal vanaf { $usual }, niet vanaf { $address }.
scam-failed-checks = Het bericht zegt van { $domain } te komen, maar doorstond de controles niet die dat zouden bewijzen.
scam-address-in-name = De naam van de afzender toont een e-mailadres dat niet van de afzender is: { $name }.
scam-risky-file = Het bestand { $name } kan je computer beschadigen.
scam-replies-elsewhere = Antwoorden gaan naar een ander adres, { $address }.
scam-first-from-domain = Je krijgt meestal geen e-mail van { $domain }.
scam-nameless = Het bericht kwam van { $domain }, maar de links gaan naar { $opens } en de tekst noemt geen van beide.
scam-hidden-text = Het bericht verbergt veel tekst, een truc om langs spamfilters te komen.
scam-impossible-address = Het adres van de afzender, { $address }, kan niet echt zijn.
scam-odd-letters = In ‘{ $text }’ zitten onzichtbare of sterk lijkende letters verborgen.
scam-your-name = De naam van de afzender is { $name }, die van jou, maar het bericht kwam ergens anders vandaan.
scam-mailbox-notice = Het bericht gaat over je mailbox, maar niets laat zien dat je e-mailprovider het heeft gestuurd.
scam-greets-by-address = Het bericht spreekt je aan met je e-mailadres, niet met je naam.
scam-only-picture = Het bericht is alleen een afbeelding en niets bewijst wie het heeft gestuurd.
scam-to-spam = Naar Spam verplaatsen
scam-trust = Deze afzender vertrouwen
scam-link-title = Deze link gaat ergens anders heen
scam-link-detail = In de tekst staat { $shown }, maar de link opent { $opens }.
scam-link-stay = Niet openen
scam-link-open = Toch openen

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = Geschiedenis met { $name }
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = Alles tonen
reading-person-none = Geen andere gesprekken
reading-person-about = Over de afzender
reading-person-count =
    { $n ->
        [one] { $n } ander gesprek
       *[other] { $n } andere gesprekken
    }
reading-person-count-over = Meer dan { $n } andere gesprekken
reading-person-show-in = Altijd tonen in
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }: { $text }
