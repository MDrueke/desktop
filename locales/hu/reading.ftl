# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Kész
reading-delete = Törlés
reading-mark-done = Késznek jelölés
reading-snooze = Halasztás
reading-star = Csillagozás
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = Olvasott
reading-word-unread = Olvasatlan
reading-word-move = Áthelyezés
reading-remove-star = Csillag eltávolítása
reading-labels = Címkék
reading-tags = Kulcsszavak
reading-move-to = Áthelyezés
reading-move-to-trash = Áthelyezés a Kukába
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Piszkozat elvetése
reading-more-actions = További műveletek
reading-back-to-list = Vissza a listához
reading-toggle-list = Üzenetlista megjelenítése vagy elrejtése
reading-edit-draft = Piszkozat szerkesztése
reading-edit-draft-tip = A piszkozat megnyitása a szerkesztőben
reading-previous-thread = Előző beszélgetés
reading-next-thread = Következő beszélgetés

# The bar that finds words in the open conversation.
reading-find-placeholder = Keresés ebben a beszélgetésben
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } / { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } / { $total }+
reading-find-none = Nincs találat
reading-find-previous = Előző találat
reading-find-next = Következő találat
reading-find-close = Bezárás
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = Találatok mutatása az összecsukott szövegben

## A message's header

reading-reply-to-message = Válasz erre az üzenetre
reading-reply-all-to-message = Válasz mindenkinek erre az üzenetre
reading-forward-message = Az üzenet továbbítása
reading-text-size = Betűméret
reading-message-actions = További műveletek ehhez az üzenethez
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Eddig: { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = címzett: { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = címzett: { $first }, { $second } és még { $n }
reading-to-you = címzett: Ön
reading-to-undisclosed = címzett: rejtett címzettek
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = én
# The sender, when it is one of the user's own addresses without a name.
reading-me = Én

## The details card under a message's header

reading-field-from = Feladó
reading-field-to = Címzett
reading-field-cc = Másolat
reading-field-reply-to = Válaszcím
reading-field-date = Dátum
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Feladó: { $value }
reading-copied-to = Címzett: { $value }
reading-copied-cc = Másolat: { $value }
reading-copied-reply-to = Válaszcím: { $value }
reading-copied-date = Dátum: { $value }
# A pill beside the user's own address.
reading-you = Ön
reading-copied = Kimásolva
reading-copy-all = Összes másolása
reading-copy-address = Cím másolása
reading-copy-date = Dátum másolása
reading-code = Ellenőrző kód
reading-copy-code = Kód másolása

## Attachments

reading-quick-look = Gyorsnézet
reading-show-in-folder = Megjelenítés a mappában
reading-add-to-calendar = Hozzáadás a naptárhoz
reading-event-all-day = Egész nap
reading-event-range = { $start } – { $end }
reading-event-cancelled = Lemondva
reading-event-join = Csatlakozás
reading-event-copy-phone = Szám másolása
reading-saved = Mentve
reading-save-ask = Mentés…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Mentve ide: { $folder }
reading-save-to = Mentés ide: { $folder }
reading-save-all = Összes mentése
reading-save-picked = { $n } mentése
reading-files-dragged = { $n ->
    [one] 1 fájl
   *[other] { $n } fájl
}
reading-save-all-to = Összes mentése ide: { $folder }
reading-drag-not-ready = A(z) { $name } még töltődik. Egy pillanat múlva húzd ki újra.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = FÁJL
reading-attachments-need-account = A mellékletekhez csatlakoztatott fiók kell.
reading-preview-failed = Nem sikerült megtekinteni a fájlt: { $error }
reading-save-failed = Nem sikerült menteni a mellékletet: { $error }
reading-ask-save-failed = Nem sikerült megkérdezni, hová mentsen: { $error }
reading-download-failed = Nem sikerült letölteni a mellékletet: { $error }
reading-image-failed = Nem sikerült letölteni a képet: { $error }
reading-open-not-what-it-says = Ez a melléklet nem az, aminek a neve mutatja, ezért nem nyílt meg.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = Nem található: { $folder }, ezért a Letöltések mappába került.

## The thread

reading-remove-label = Címke eltávolítása
reading-remove-tag = Kulcsszó eltávolítása
reading-in-trash-own-server = A Kukában van. A levelezőszerver egy idő után törölheti.
reading-in-trash-gmail = A Kukában van. A Gmail 30 nap után véglegesen törli.
reading-restore = Visszaállítás
reading-in-spam = Ez az üzenet a Spam mappában van. Óvatosan a hivatkozásaival és mellékleteivel.
reading-not-spam = Nem spam
reading-unsubscribe = Leiratkozás
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = A leiratkozáshoz megnyitja a böngészőben: { $host }
reading-unsubscribe-opens-page = A leiratkozáshoz megnyitja a lista oldalát a böngészőben
reading-unsubscribe-prepares = Előkészít egy leiratkozó e-mailt, amelyet Ön küld el
reading-unsubscribe-invalid = A lista leiratkozási címe nem érvényes.
reading-unsubscribe-busy = Fejezze be vagy zárja be, amit ír, majd kattintson újra a Leiratkozásra.
reading-unsubscribe-asks = Leiratkozási kérést küld ide, az oldal megnyitása nélkül: { $host }
reading-unsubscribed = Leiratkozva
reading-unsubscribe-sent = Leiratkozási kérés elküldve ide: { $host }.
reading-unsubscribe-refused = { $host } nem fogadta el a kérést. Az oldal megnyitásához kattintson újra a Leiratkozásra.
reading-expand-all = Összes kibontása
reading-collapse-all = Összes összecsukása
# The button on a reply's quoted history.
reading-quoted-show = Levágott tartalom mutatása
reading-quoted-hide = Kibontott tartalom elrejtése
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } üzenet nincs a Kukában
       *[other] { $n } üzenet nincs a Kukában
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } üzenet nincs a Spam mappában
       *[other] { $n } üzenet nincs a Spam mappában
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } törölt üzenet
       *[other] { $n } törölt üzenet
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } üzenet a Spam mappában
       *[other] { $n } üzenet a Spam mappában
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } üzenet a Kukában vagy a Spam mappában
       *[other] { $n } üzenet a Kukában vagy a Spam mappában
    }
reading-aside-show = Mutatás
reading-message-deleted = Törölve
reading-message-in-spam = Spamben
reading-message-draft = Piszkozat
reading-aside-hide = Elrejtés
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } rejtett üzenet
       *[other] { $n } rejtett üzenet
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = feladó: { $names }
reading-senders-two = { $a } és { $b }
reading-senders-three = { $a }, { $b } és { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } és még { $n }
       *[other] { $a }, { $b } és még { $n }
    }

## A message's body

reading-long-message = Ez az üzenet hosszú, ezért a többi része nem látható.
reading-show-whole-message = A teljes üzenet mutatása
reading-images-hidden = A távoli képek az adatvédelem érdekében rejtve vannak.
reading-load-images = Képek betöltése
reading-images-off = A képek rejtve vannak olvasónézetben.
reading-show-images = Képek mutatása
reading-images-shown = A képek láthatók olvasónézetben.
reading-hide-images = Képek elrejtése
reading-images-always-from = Mindig ettől: { $sender }
reading-images-unverified = A Nimbra nem tudta ellenőrizni ezt a feladót.
reading-images-failed = Ez az e-mail nem felelt meg a feladója ellenőrzésének, ezért a képei nem töltődnek be automatikusan.
# An image that is not shown, with its description.
reading-image-alt = Kép: { $alt }
reading-no-content = Nincs tartalom
reading-load-failed = Ezt az üzenetet nem sikerült betölteni.
reading-message-gone = Ez az üzenet már nincs a szerveren.
reading-show-failed = Ezt az üzenetet nem sikerült megjeleníteni.
reading-try-again = Újra
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Összefoglaló
reading-brief-from =
    { $n ->
        [one] { $n } üzenetből
       *[other] { $n } üzenetből
    }

## Notices

reading-no-html = Ennek az üzenetnek nincs megjeleníthető HTML-változata.
reading-original-unavailable = Az eredeti nézet ezen a rendszeren nem érhető el.
reading-still-loading = Az üzenet még töltődik. Próbálja újra egy pillanat múlva.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Nyomtatva a Nimbrából: { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Beszélgetés · { $n } üzenet
       *[other] Beszélgetés · { $n } üzenet
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Üzenet: { $place }/{ $n }
reading-print-message = Üzenet
reading-print-no-subject = (nincs tárgy)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = címzett: { $names }
reading-print-cc = másolat: { $names }
reading-print-opened-pdf = Ezen az asztalon nincs nyomtatási ablak, ezért PDF-ként nyílt meg. Onnan nyomtathatja ki.
reading-print-failed = Nem sikerült előkészíteni az oldalakat a nyomtatáshoz. Próbálja újra egy pillanat múlva.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Ez az üzenet túl nagy ahhoz, hogy itt megjelenjen.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Aláírva
reading-smime-signed-encrypted = Aláírva és titkosítva
reading-smime-unverified = Nem ellenőrzött aláírás
reading-smime-mismatch = Az aláíró nem egyezik
reading-smime-invalid = Érvénytelen aláírás
reading-smime-encrypted = Titkosítva
reading-smime-locked = Nem fejthető vissza
reading-smime-trusted-detail = Az aláírás érvényes, és a tanúsítványa megbízható. Az üzenet az aláírás óta nem változott.
reading-smime-unverified-detail = Az aláírás érvényes, de a tanúsítványa olyan kiadótól származik, amelyet ezen a { -device } nem tekintenek megbízhatónak.
reading-smime-mismatch-detail = Az aláírás érvényes, de a tanúsítványa nem a feladó címéhez, hanem egy másik címhez tartozik.
reading-smime-invalid-detail = Az üzenet az aláírás után megváltozott, vagy az aláírás sérült.
reading-smime-encrypted-detail = Ezt az üzenetet Önnek titkosították, és ezen a { -device } lett visszafejtve.
reading-smime-locked-detail = Ez az üzenet egy olyan tanúsítványhoz van titkosítva, amely nincs ezen a { -device }. Importálja a Beállításokban, hogy elolvashassa.
reading-openpgp-unverified = Aláírva, a kulcs nincs ellenőrizve
reading-openpgp-trusted-detail = Az aláírás érvényes, és Ön ellenőrizte ezt az OpenPGP-kulcsot. Az üzenet az aláírás óta nem változott.
reading-openpgp-unverified-detail = Az aláírás érvényes. Hogy biztos lehessen benne, hogy a kulcs a feladóé, vesse össze vele a kulcs ujjlenyomatát, majd jelölje ellenőrzöttnek a Beállításokban.
reading-openpgp-mismatch-detail = Az aláírás érvényes, de az OpenPGP-kulcsa nem a feladó címéhez, hanem egy másik címhez tartozik.
reading-openpgp-locked-detail = Ez az üzenet OpenPGP-vel van titkosítva. Adja hozzá az OpenPGP-kulcsát a Beállításokban, hogy elolvashassa.
reading-openpgp-changed = Megváltozott ennek a címnek az OpenPGP-kulcsa: { $address }. Mielőtt megbízna benne, ellenőrizze a tulajdonosával, hogy az új ujjlenyomat az övé.
reading-openpgp-changed-before = Korábban: { $fingerprint }
reading-openpgp-changed-now = Most: { $fingerprint }
reading-openpgp-attached-key = Ehhez az üzenethez egy OpenPGP-kulcs van csatolva. Adja hozzá, hogy titkosítva írhasson a tulajdonosának.
reading-openpgp-add-key = Kulcs hozzáadása
reading-openpgp-key-added = Hozzáadva ennek a címnek az OpenPGP-kulcsa: { $address }.
reading-openpgp-key-not-added = Ezt a kulcsot nem sikerült hozzáadni.

reading-view-eml = Forrás megtekintése
reading-source-title = Az üzenet forrása
reading-source-tab-full = Teljes üzenet
reading-source-tab-headers = Fejlécek
reading-source-copy-eml = Forrás másolása
reading-source-copy-headers = Fejlécek másolása
reading-source-save-eml = Forrás mentése
reading-source-loading = Forrás betöltése…
reading-source-unavailable = Ehhez az üzenethez nem érhető el a forráskód.
reading-source-failed = Nem sikerült betölteni a forrást: { $error }
reading-source-truncated = Az első 256 KB látszik a gyors megjelenítéshez. A teljes üzenethez használja a Forrás másolása vagy Forrás mentése gombot.
reading-source-too-large = Ez az üzenet nagyobb mint 10 MB, ezért nem került a vágólapra. Használja inkább a Forrás mentése gombot.
reading-source-copied = Forrás másolva
reading-source-saved = Mentve: { $name }
notes-add = Jegyzet hozzáadása
notes-edit = Jegyzet szerkesztése
notes-placeholder = Írjon magának egy jegyzetet…
notes-save = Jegyzet mentése
notes-delete = Jegyzet törlése
notes-deleted = Jegyzet törölve


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = Válasz később
reply-later-remove = Eltávolítás a Válasz később listáról
reply-later-added = { $n ->
    [one] Hozzáadva a Válasz később listához
   *[other] { $n } hozzáadva a Válasz később listához
}
reply-later-removed = { $n ->
    [one] Eltávolítva a Válasz később listáról
   *[other] { $n } eltávolítva a Válasz később listáról
}
# Over the pile's list.
reply-later-count = { $n ->
    [one] 1 megválaszolandó
   *[other] { $n } megválaszolandó
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = Válasz egymás után
reply-later-skip = Kihagyás
reply-later-stop = Leállítás
reply-later-all-answered = Mind megválaszolva
reply-later-empty-title = Nincs megválaszolandó
reply-later-empty-line = A Válasz később listára tett beszélgetések itt várakoznak.

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = Üzenet tőle: { $sender }, { $when }
reading-message-draft-a11y = Piszkozat tőle: { $sender }, { $when }
reading-attachments-a11y = Mellékletek
reading-more-files = +{ $n } további
reading-more-files-a11y =
    { $n ->
        [one] { $n } további melléklet megjelenítése
       *[other] { $n } további melléklet megjelenítése
    }
reading-labels-a11y = Címkék

reading-also-in = Itt is: { $accounts }

screener-ask = { $name } először ír Önnek. Elfogadja a leveleit?
screener-yes = Elfogadás
screener-no = Letiltás
screener-yes-tip = Elfogadás: a levelei mostantól a Bejövőbe kerülnek
screener-no-tip = Letiltás: a levelei mostantól a Letiltott címkéhez kerülnek
screener-let-in = { $name } mostantól írhat Önnek
screener-offline = Ön offline. A feladó letiltásához kapcsolat kell.
screener-not-saved = Ezt a beállítást nem sikerült módosítani.
scam-careful = Legyen óvatos ezzel az e-maillel.
scam-title = Ez az üzenet csalás lehet
scam-title-company = Lehet, hogy ez nem innen jött: { $company }
scam-look-alike = Az üzenet innen jött: { $domain }. Hasonlít erre: { $like }, de másik webhely.
scam-name-in-domain = Az üzenet innen jött: { $domain }. A { $like } nevét használja, de másik webhely.
scam-other-ending = Az üzenet innen jött: { $domain }, nem innen: { $like }.
scam-claims-company = A feladó neve „{ $name }”, de az üzenet innen jött: { $domain }.
scam-personal-mailbox = A feladó neve „{ $name }”, de az üzenet egy magánpostafiókból jött: { $address }.
scam-unreadable-sender = A feladó neve „{ $name }”, de a címe nem olvasható.
scam-hosted-page = Egy hivatkozás ide vezet: { $opens }. Ez olyan szolgáltatás, ahol bárki készíthet oldalt.
scam-link-mismatch = Egy hivatkozás ezt mutatja: { $shown }, de ezt nyitja meg: { $opens }.
scam-link-look-alike = Egy hivatkozás ezt mutatja: { $shown }, de ezt nyitja meg: { $opens }. Ez csak hasonlít ugyanarra a webhelyre.
scam-opens-look-alike = Egy hivatkozás ezt nyitja meg: { $opens }. Ezt úgy készítették, hogy erre hasonlítson: { $like }.
scam-number-link = Egy hivatkozás puszta számcímet nyit meg: { $opens }.
scam-known-name = { $name } általában innen ír: { $usual }, nem innen: { $address }.
scam-failed-checks = Az üzenet azt állítja, hogy innen jött: { $domain }, de nem ment át az ezt igazoló ellenőrzéseken.
scam-address-in-name = A feladó neve olyan e-mail-címet mutat, amely nem az övé: { $name }.
scam-risky-file = A(z) { $name } fájl kárt tehet a számítógépében.
scam-replies-elsewhere = A válaszok másik címre mennek: { $address }.
scam-first-from-domain = Innen általában nem kap e-mailt: { $domain }.
scam-nameless = Az üzenet innen jött: { $domain }, de a hivatkozásai ide vezetnek: { $opens }, és a szöveg egyiket sem említi.
scam-hidden-text = Az üzenet sok szöveget rejt el, ami a spamszűrők kijátszására szolgáló trükk.
scam-impossible-address = A feladó címe, { $address }, nem lehet valódi.
scam-odd-letters = Láthatatlan vagy megtévesztően hasonló betűk rejtőznek itt: „{ $text }”.
scam-your-name = A feladó neve { $name }, ami az Öné, de az üzenet máshonnan jött.
scam-mailbox-notice = Az üzenet a postafiókjáról szól, de semmi sem mutatja, hogy az e-mail-szolgáltatója küldte.
scam-greets-by-address = Az üzenet az e-mail-címén szólítja meg, nem a nevén.
scam-only-picture = Az üzenet csak egy kép, és semmi sem bizonyítja, ki küldte.
scam-to-spam = Áthelyezés a Spam mappába
scam-trust = Megbízom ebben a feladóban
scam-link-title = Ez a hivatkozás máshová vezet
scam-link-detail = A szövegben ez áll: { $shown }, de a hivatkozás ezt nyitja meg: { $opens }.
scam-link-stay = Ne nyissa meg
scam-link-open = Megnyitás mégis

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = Előzmények: { $name }
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = Összes megjelenítése
reading-person-none = Nincs más beszélgetés
reading-person-about = A feladóról
reading-person-count =
    { $n ->
       *[other] { $n } további beszélgetés
    }
reading-person-count-over = Több mint { $n } további beszélgetés
reading-person-show-in = Mindig itt jelenjen meg
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }: { $text }
