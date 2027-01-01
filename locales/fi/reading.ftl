# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Valmis
reading-delete = Poista
reading-mark-done = Merkitse valmiiksi
reading-snooze = Torkuta
reading-star = Lisää tähti
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = Luettu
reading-word-unread = Lukematon
reading-word-move = Siirrä
reading-remove-star = Poista tähti
reading-labels = Tunnisteet
reading-tags = Avainsanat
reading-move-to = Siirrä
reading-move-to-trash = Siirrä roskakoriin
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Hylkää luonnos
reading-more-actions = Lisää toimintoja
reading-back-to-list = Takaisin listaan
reading-toggle-list = Näytä tai piilota viestilista
reading-edit-draft = Muokkaa luonnosta
reading-edit-draft-tip = Avaa tämä luonnos editoriin
reading-previous-thread = Edellinen keskustelu
reading-next-thread = Seuraava keskustelu

# The bar that finds words in the open conversation.
reading-find-placeholder = Etsi tästä keskustelusta
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at }/{ $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at }/{ $total }+
reading-find-none = Ei osumia
reading-find-previous = Edellinen osuma
reading-find-next = Seuraava osuma
reading-find-close = Sulje
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = Näytä osumat tiivistetyssä tekstissä

## A message's header

reading-reply-to-message = Vastaa tähän viestiin
reading-reply-all-to-message = Vastaa kaikille tähän viestiin
reading-forward-message = Välitä tämä viesti
reading-text-size = Tekstin koko
reading-message-actions = Lisää toimintoja tälle viestille
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Palaa { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = vastaanottaja: { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = vastaanottaja: { $first }, { $second } ja { $n } muuta
reading-to-you = vastaanottaja: sinä
reading-to-undisclosed = julkistamattomat vastaanottajat
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = minä
# The sender, when it is one of the user's own addresses without a name.
reading-me = Minä

## The details card under a message's header

reading-field-from = Lähettäjä
reading-field-to = Vastaanottaja
reading-field-cc = Kopio
reading-field-reply-to = Vastausosoite
reading-field-date = Päivämäärä
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Lähettäjä: { $value }
reading-copied-to = Vastaanottaja: { $value }
reading-copied-cc = Kopio: { $value }
reading-copied-reply-to = Vastausosoite: { $value }
reading-copied-date = Päivämäärä: { $value }
# A pill beside the user's own address.
reading-you = Sinä
reading-copied = Kopioitu
reading-copy-all = Kopioi kaikki
reading-copy-address = Kopioi osoite
reading-copy-date = Kopioi päivämäärä
reading-code = Vahvistuskoodi
reading-copy-code = Kopioi koodi

## Attachments

reading-quick-look = Pikakatselu
reading-show-in-folder = Näytä kansiossa
reading-add-to-calendar = Lisää kalenteriin
reading-event-all-day = Koko päivä
reading-event-range = { $start } – { $end }
reading-event-cancelled = Peruttu
reading-event-join = Liity
reading-event-copy-phone = Kopioi numero
reading-saved = Tallennettu
reading-save-ask = Tallenna…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Tallennettu kansioon { $folder }
reading-save-to = Tallenna kansioon { $folder }
reading-save-all = Tallenna kaikki
reading-save-picked = Tallenna { $n }
reading-files-dragged = { $n ->
    [one] 1 tiedosto
   *[other] { $n } tiedostoa
}
reading-save-all-to = Tallenna kaikki kansioon { $folder }
reading-drag-not-ready = { $name } latautuu vielä. Vedä se ulos uudelleen hetken päästä.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = TIEDOSTO
reading-attachments-need-account = Liitteet vaativat yhdistetyn tilin.
reading-preview-failed = Tiedostoa ei voitu esikatsella: { $error }
reading-save-failed = Liitettä ei voitu tallentaa: { $error }
reading-ask-save-failed = Tallennuspaikkaa ei voitu kysyä: { $error }
reading-download-failed = Liitettä ei voitu hakea: { $error }
reading-image-failed = Kuvaa ei voitu hakea: { $error }
reading-open-not-what-it-says = Tämä liite ei ole sitä, mitä sen nimi kertoo, joten sitä ei avattu.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = Kansiota { $folder } ei löydy, joten liite tallennettiin Latauksiin.

## The thread

reading-remove-label = Poista tunniste
reading-remove-tag = Poista avainsana
reading-in-trash-own-server = Roskakorissa. Sähköpostipalvelimesi saattaa poistaa sen jonkin ajan kuluttua.
reading-in-trash-gmail = Roskakorissa. Gmail poistaa sen lopullisesti 30 päivän kuluttua.
reading-restore = Palauta
reading-in-spam = Tämä viesti on roskapostissa. Ole varovainen sen linkkien ja liitteiden kanssa.
reading-not-spam = Ei roskapostia
reading-unsubscribe = Peru tilaus
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Avaa sivuston { $host } selaimessa tilauksen perumista varten
reading-unsubscribe-opens-page = Avaa listan sivun selaimessa tilauksen perumista varten
reading-unsubscribe-prepares = Valmistelee tilauksen peruvan viestin, jonka voit lähettää
reading-unsubscribe-invalid = Tämän listan perumisosoite ei ole kelvollinen.
reading-unsubscribe-busy = Viimeistele tai sulje kirjoittamasi viesti ja valitse sitten Peru tilaus uudelleen.
reading-unsubscribe-asks = Pyytää sivustoa { $host } perumaan tilauksesi avaamatta sivua
reading-unsubscribed = Tilaus peruttu
reading-unsubscribe-sent = Sivustoa { $host } pyydettiin perumaan tilauksesi.
reading-unsubscribe-refused = { $host } ei hyväksynyt pyyntöä. Avaa sivu valitsemalla Peru tilaus uudelleen.
reading-expand-all = Laajenna kaikki
reading-collapse-all = Tiivistä kaikki
# The button on a reply's quoted history.
reading-quoted-show = Näytä lyhennetty sisältö
reading-quoted-hide = Piilota laajennettu sisältö
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } viesti ei roskakorissa
       *[other] { $n } viestiä ei roskakorissa
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } viesti ei roskapostissa
       *[other] { $n } viestiä ei roskapostissa
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } poistettu viesti
       *[other] { $n } poistettua viestiä
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } viesti roskapostissa
       *[other] { $n } viestiä roskapostissa
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } viesti roskakorissa tai roskapostissa
       *[other] { $n } viestiä roskakorissa tai roskapostissa
    }
reading-aside-show = Näytä
reading-message-deleted = Poistettu
reading-message-in-spam = Roskapostissa
reading-message-draft = Luonnos
reading-aside-hide = Piilota
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } piilotettu viesti
       *[other] { $n } piilotettua viestiä
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = lähettäjä: { $names }
reading-senders-two = { $a } ja { $b }
reading-senders-three = { $a }, { $b } ja { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } ja { $n } muu
       *[other] { $a }, { $b } ja { $n } muuta
    }

## A message's body

reading-long-message = Tämä viesti on pitkä, joten loppua ei näytetä.
reading-show-whole-message = Näytä koko viesti
reading-images-hidden = Etäkuvat on piilotettu yksityisyytesi suojaamiseksi.
reading-load-images = Lataa kuvat
reading-images-off = Kuvat on piilotettu lukunäkymässä.
reading-show-images = Näytä kuvat
reading-images-shown = Kuvat näytetään lukunäkymässä.
reading-hide-images = Piilota kuvat
reading-images-always-from = Aina lähettäjältä { $sender }
reading-images-unverified = Nimbra ei voinut vahvistaa tätä lähettäjää.
reading-images-failed = Tämä sähköposti ei läpäissyt lähettäjänsä tarkistusta, joten sen kuvia ei ladata automaattisesti.
# An image that is not shown, with its description.
reading-image-alt = Kuva: { $alt }
reading-no-content = Ei sisältöä
reading-load-failed = Tätä viestiä ei voitu ladata.
reading-message-gone = Tätä viestiä ei ole enää palvelimella.
reading-show-failed = Tätä viestiä ei voitu näyttää.
reading-try-again = Yritä uudelleen
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Tiivistelmä
reading-brief-from =
    { $n ->
        [one] { $n } viestistä
       *[other] { $n } viestistä
    }

## Notices

reading-no-html = Tällä viestillä ei ole näytettävää HTML-versiota.
reading-original-unavailable = Alkuperäinen näkymä ei ole käytettävissä tässä järjestelmässä.
reading-still-loading = Viesti latautuu vielä. Yritä hetken päästä uudelleen.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Tulostettu Nimbrasta { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Keskustelu · { $n } viesti
       *[other] Keskustelu · { $n } viestiä
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Viesti { $place }/{ $n }
reading-print-message = Viesti
reading-print-no-subject = (ei aihetta)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = vastaanottaja: { $names }
reading-print-cc = kopio: { $names }
reading-print-opened-pdf = Tällä työpöydällä ei ole tulostusikkunaa, joten se avautui PDF-tiedostona. Tulosta se sieltä.
reading-print-failed = Sivuja ei saatu valmiiksi tulostusta varten. Yritä hetken päästä uudelleen.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Tämä viesti on liian suuri näytettäväksi tässä.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } t
reading-size-kb = { $size } kt
reading-size-mb = { $size } Mt
reading-size-gb = { $size } Gt
reading-size-tb = { $size } Tt
reading-smime-signed = Allekirjoitettu
reading-smime-signed-encrypted = Allekirjoitettu ja salattu
reading-smime-unverified = Allekirjoitusta ei vahvistettu
reading-smime-mismatch = Allekirjoittaja ei täsmää
reading-smime-invalid = Virheellinen allekirjoitus
reading-smime-encrypted = Salattu
reading-smime-locked = Salausta ei voi purkaa
reading-smime-trusted-detail = Allekirjoitus on kelvollinen ja sen varmenne on luotettu. Viesti ei ole muuttunut allekirjoittamisen jälkeen.
reading-smime-unverified-detail = Allekirjoitus on kelvollinen, mutta sen varmenteen myöntäjää ei pidetä luotettavana tässä { -device }.
reading-smime-mismatch-detail = Allekirjoitus on kelvollinen, mutta sen varmenne on eri osoitteelle kuin lähettäjän.
reading-smime-invalid-detail = Viesti on muuttunut allekirjoittamisen jälkeen, tai allekirjoitus on vahingoittunut.
reading-smime-encrypted-detail = Tämä viesti salattiin sinulle, ja sen salaus purettiin tässä { -device }.
reading-smime-locked-detail = Tämä viesti on salattu varmenteelle, jota ei ole tässä { -device }. Tuo se Asetuksissa, niin voit lukea viestin.
reading-openpgp-unverified = Allekirjoitettu, avainta ei vahvistettu
reading-openpgp-trusted-detail = Allekirjoitus on kelvollinen, ja olet vahvistanut tämän OpenPGP-avaimen. Viesti ei ole muuttunut allekirjoittamisen jälkeen.
reading-openpgp-unverified-detail = Allekirjoitus on kelvollinen. Jotta voit olla varma, että avain on lähettäjän, vertaa sen sormenjälkeä lähettäjän kanssa ja merkitse se sitten vahvistetuksi Asetuksissa.
reading-openpgp-mismatch-detail = Allekirjoitus on kelvollinen, mutta sen OpenPGP-avain on eri osoitteelle kuin lähettäjän.
reading-openpgp-locked-detail = Tämä viesti on salattu OpenPGP:llä. Lisää OpenPGP-avaimesi Asetuksissa, niin voit lukea viestin.
reading-openpgp-changed = Osoitteen { $address } OpenPGP-avain vaihtui. Ennen kuin luotat siihen, tarkista omistajalta, että uusi sormenjälki on hänen.
reading-openpgp-changed-before = Ennen: { $fingerprint }
reading-openpgp-changed-now = Nyt: { $fingerprint }
reading-openpgp-attached-key = Tähän viestiin on liitetty OpenPGP-avain. Lisää se, niin voit kirjoittaa sen omistajalle salattuna.
reading-openpgp-add-key = Lisää avain
reading-openpgp-key-added = Osoitteen { $address } OpenPGP-avain lisättiin.
reading-openpgp-key-not-added = Avainta ei voitu lisätä.

reading-view-eml = Näytä lähdekoodi
reading-source-title = Viestin lähdekoodi
reading-source-tab-full = Koko viesti
reading-source-tab-headers = Otsakkeet
reading-source-copy-eml = Kopioi lähdekoodi
reading-source-copy-headers = Kopioi otsakkeet
reading-source-save-eml = Tallenna lähdekoodi
reading-source-loading = Ladataan lähdekoodia…
reading-source-unavailable = Tämän viestin lähdekoodi ei ole saatavilla.
reading-source-failed = Lähdekoodia ei voitu ladata: { $error }
reading-source-truncated = Näytetään ensimmäiset 256 KB sujuvuuden säilyttämiseksi. Käytä Kopioi lähdekoodi tai Tallenna lähdekoodi koko viestiä varten.
reading-source-too-large = Tämä viesti on yli 10 MB, joten sitä ei kopioitu leikepöydälle. Käytä sen sijaan Tallenna lähdekoodi.
reading-source-copied = Lähdekoodi kopioitu
reading-source-saved = Tallennettu: { $name }
notes-add = Lisää muistiinpano
notes-edit = Muokkaa muistiinpanoa
notes-placeholder = Kirjoita itsellesi muistiinpano…
notes-save = Tallenna muistiinpano
notes-delete = Poista muistiinpano
notes-deleted = Muistiinpano poistettu


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = Vastaa myöhemmin
reply-later-remove = Poista Vastaa myöhemmin -listalta
reply-later-added = { $n ->
    [one] Lisätty Vastaa myöhemmin -listalle
   *[other] { $n } lisätty Vastaa myöhemmin -listalle
}
reply-later-removed = { $n ->
    [one] Poistettu Vastaa myöhemmin -listalta
   *[other] { $n } poistettu Vastaa myöhemmin -listalta
}
# Over the pile's list.
reply-later-count = { $n ->
    [one] 1 odottaa vastausta
   *[other] { $n } odottaa vastausta
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = Vastaa peräkkäin
reply-later-skip = Ohita
reply-later-stop = Lopeta
reply-later-all-answered = Kaikkiin vastattu
reply-later-empty-title = Ei vastattavaa
reply-later-empty-line = Vastaa myöhemmin -listalle laittamasi keskustelut odottavat täällä.

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = Viesti lähettäjältä { $sender }, { $when }
reading-message-draft-a11y = Luonnos käyttäjältä { $sender }, { $when }
reading-attachments-a11y = Liitteet
reading-more-files = +{ $n } lisää
reading-more-files-a11y =
    { $n ->
        [one] Näytä { $n } liite lisää
       *[other] Näytä { $n } liitettä lisää
    }
reading-labels-a11y = Tunnisteet

reading-also-in = Myös tilillä { $accounts }

screener-ask = { $name } kirjoittaa sinulle ensimmäistä kertaa. Hyväksytäänkö viestit?
screener-yes = Hyväksy
screener-no = Estä
screener-yes-tip = Hyväksy: viestit tulevat tästä lähtien Saapuneisiin
screener-no-tip = Estä: viestit menevät tästä lähtien Estettyihin
screener-let-in = { $name } voi nyt kirjoittaa sinulle
screener-offline = Olet offline-tilassa. Lähettäjän estäminen vaatii yhteyden.
screener-not-saved = Asetusta ei voitu muuttaa.
scam-careful = Ole varovainen tämän sähköpostin kanssa.
scam-title = Tämä viesti voi olla huijaus
scam-title-company = Tämä ei ehkä ole lähettäjältä { $company }
scam-look-alike = Viesti tuli osoitteesta { $domain }, joka näyttää samalta kuin { $like } mutta on eri sivusto.
scam-name-in-domain = Viesti tuli osoitteesta { $domain }, joka käyttää nimeä { $like } mutta on eri sivusto.
scam-other-ending = Viesti tuli osoitteesta { $domain }, ei osoitteesta { $like }.
scam-claims-company = Lähettäjän nimi on ”{ $name }”, mutta viesti tuli osoitteesta { $domain }.
scam-personal-mailbox = Lähettäjän nimi on ”{ $name }”, mutta viesti tuli yksityisestä postilaatikosta { $address }.
scam-unreadable-sender = Lähettäjän nimi on ”{ $name }”, mutta osoitetta ei voi lukea.
scam-hosted-page = Linkki vie palveluun { $opens }, jossa kuka tahansa voi tehdä sivun.
scam-link-mismatch = Linkissä lukee { $shown }, mutta se avaa sivuston { $opens }.
scam-link-look-alike = Linkissä lukee { $shown }, mutta se avaa sivuston { $opens }, joka vain näyttää samalta.
scam-opens-look-alike = Linkki avaa sivuston { $opens }, joka on tehty näyttämään samalta kuin { $like }.
scam-number-link = Linkki avaa pelkän numero-osoitteen { $opens }.
scam-known-name = { $name } kirjoittaa yleensä osoitteesta { $usual }, ei osoitteesta { $address }.
scam-failed-checks = Viesti väittää tulevansa osoitteesta { $domain }, mutta ei läpäissyt tarkistuksia, jotka todistaisivat sen.
scam-address-in-name = Lähettäjän nimessä on sähköpostiosoite, joka ei ole lähettäjän oma: { $name }.
scam-risky-file = Tiedosto { $name } voi vahingoittaa tietokonettasi.
scam-replies-elsewhere = Vastaukset menevät toiseen osoitteeseen, { $address }.
scam-first-from-domain = Et yleensä saa sähköpostia osoitteesta { $domain }.
scam-nameless = Viesti tuli osoitteesta { $domain }, mutta sen linkit vievät sivustolle { $opens }, eikä tekstissä mainita kumpaakaan.
scam-hidden-text = Viestiin on piilotettu paljon tekstiä, mikä on temppu roskapostisuodattimien ohittamiseen.
scam-impossible-address = Lähettäjän osoite { $address } ei voi olla oikea.
scam-odd-letters = Tekstiin ”{ $text }” on piilotettu näkymättömiä tai toisen näköisiä kirjaimia.
scam-your-name = Lähettäjän nimenä on { $name }, joka on sinun, mutta viesti tuli muualta.
scam-mailbox-notice = Viesti koskee postilaatikkoasi, mutta mikään ei osoita, että sähköpostipalvelusi lähetti sen.
scam-greets-by-address = Viesti puhuttelee sinua sähköpostiosoitteellasi, ei nimelläsi.
scam-only-picture = Viesti on pelkkä kuva, eikä mikään todista, kuka sen lähetti.
scam-to-spam = Siirrä roskapostiin
scam-trust = Luota tähän lähettäjään
scam-link-title = Tämä linkki vie muualle
scam-link-detail = Tekstissä lukee { $shown }, mutta linkki avaa sivuston { $opens }.
scam-link-stay = Älä avaa
scam-link-open = Avaa silti

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = Historia: { $name }
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = Näytä kaikki
reading-person-none = Ei muita keskusteluja
reading-person-about = Tietoa lähettäjästä
reading-person-count =
    { $n ->
        [one] { $n } muu keskustelu
       *[other] { $n } muuta keskustelua
    }
reading-person-count-over = Yli { $n } muuta keskustelua
reading-person-show-in = Näytä aina kohteessa
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }: { $text }
