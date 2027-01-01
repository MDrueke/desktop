# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Új üzenet
compose-reply = Válasz
compose-pill-draft = Piszkozat

# Fields
compose-from = Feladó
compose-from-tip = Küldés másik címről
compose-add-account = Fiók hozzáadása
compose-to = Címzett
compose-cc = Másolat
compose-bcc = Titkos másolat
compose-subject = Tárgy
compose-body-placeholder = Írja meg az üzenetét…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Másolatok
compose-add-cc-bcc = Másolat és titkos másolat hozzáadása
compose-hide-cc-bcc = Másolat és titkos másolat elrejtése
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = Címmezők megjelenítése
compose-hide-addresses = Címmezők elrejtése
compose-moving-attachments = A mellékletek áthelyezése…

# The formatting toolbar (tooltips).
compose-format-bold = Félkövér
compose-format-italic = Dőlt
compose-format-underline = Aláhúzott
compose-format-link = Hivatkozás
compose-format-bullets = Felsorolás
compose-format-numbers = Számozott lista
compose-format-quote = Idézet
compose-format-clear = Formázás törlése

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Kiemelés
compose-dock = A beszélgetés alá
compose-open-window = Megnyitás külön ablakban
compose-close = Bezárás
compose-back-into-window = Vissza az ablakba

# Attachments
compose-attach = Csatolás
compose-attach-files = Fájlok csatolása
compose-preview-file = Előnézet
compose-remove-file = Eltávolítás
compose-files-fold = Egy sor mutatása
compose-files-unfold = Összes melléklet mutatása
compose-no-folders = Mappát nem lehet csatolni. Előbb tömörítse.
compose-too-large = A mellékletek összesen legfeljebb 25 MB-osak lehetnek.
compose-paste-picture-failed = A képet nem sikerült beilleszteni.
compose-paste-file-failed = Egy másolt fájlt nem sikerült beolvasni.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Küldés…
compose-status-saving = Mentés…
compose-status-saved = Mentve a Piszkozatokba
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = Helyben mentve
compose-status-sample = Mintamód: semmi sem lesz elküldve.
# The account it would be sent from is signed out.
compose-status-signed-out = A küldéshez jelentkezzen be újra.
compose-status-drop = Húzza ide a fájlokat a csatoláshoz.
compose-discard-draft = Piszkozat elvetése
compose-send-later = Küldés később
compose-send-later-tip = Ezen a { -device } küldi el a Nimbra, amíg fut
compose-send = Küldés

# Asked when a composer with something written is closed.
compose-save-title = Menti ezt a piszkozatot?
compose-save-detail = Tartsa meg a Piszkozatokban, és fejezze be később, vagy vesse el, amit írt.
compose-discard = Elvetés
compose-cancel = Mégsem
compose-save-draft = Piszkozat mentése

# Notices and errors
compose-draft-discarded = Piszkozat elvetve
compose-draft-saved = Piszkozat mentve
compose-desk-busy = Előbb fejezze be az üzenetet abban az ablakban, aztán tegye vissza ezt.
compose-not-connected = Ez a fiók még nincs csatlakoztatva. Próbálja újra egy pillanat múlva.
compose-sample-mode-drafts = Mintamód: a piszkozatok nem mentődnek.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = A piszkozat nem lett mentve: { $error }
compose-not-deleted = A piszkozat nem lett törölve: { $error }
compose-from-not-changed = A feladó nem változott: a mellékleteket nem sikerült beolvasni ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = Figyelmet igényel: „{ $subject }”: { $error }
compose-still-saving = A piszkozat mentése még folyamatban van. Próbálja újra egy pillanat múlva.
compose-draft-deleted-elsewhere = Ezt a piszkozatot egy másik eszközről törölték. Írjon tovább, hogy új piszkozatként mentse.
compose-draft-gone-on-send = Nincs elküldve: ezt a piszkozatot egy másik eszközről elküldték vagy törölték. Küldje el újra, hogy új üzenetként menjen el.
compose-sent-elsewhere = Ezt az üzenetet már elküldték egy másik eszközről. Írjon tovább, hogy a módosításait új piszkozatként mentse.
compose-forwarded-gone = A továbbított üzenet már nincs a szerveren, ezért a mellékletei el lettek távolítva. Küldje el az üzenetét nélkülük, vagy továbbítsa újra az üzenetet onnan, ahol most van.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Illessze be vagy írja meg az aláírás HTML-kódját
compose-editor-signature-tip = Aláírás kiválasztása
compose-editor-quote-remove = Idézet eltávolítása
compose-editor-signature-add = Aláírás hozzáadása
compose-editor-signature-edited = Szerkesztve
compose-editor-quote-tip = Az idézett üzenet mutatása
compose-editor-label = Üzenet
compose-editor-link-placeholder = Illesszen be vagy írjon egy hivatkozást, majd nyomja meg az Entert
compose-smime-sign = Aláírás a tanúsítványával
compose-smime-signed = Aláírva a tanúsítványával
compose-smime-encrypt = Titkosítás
compose-smime-encrypted = Titkosítva a címzetteknek
compose-smime-no-certificate = Ezt az üzenetet alá kellene írni vagy titkosítani, de ennek a fióknak nincs tanúsítványa ezen a { -device }. Kapcsolja ki mindkettőt, vagy importálja a tanúsítványt a Beállításokban.
compose-smime-missing =
    { $count ->
        [one] Nem lehet titkosítani ehhez: { $addresses }. Ehhez a címhez még nincs tanúsítvány. Egy innen érkező aláírt üzenet hoz egyet.
       *[other] Nem lehet titkosítani ezekhez: { $addresses }. Ezekhez a címekhez még nincs tanúsítvány. Minden címről egy aláírt üzenet hoz egyet.
    }
compose-openpgp-sign = Aláírás az OpenPGP-kulcsával
compose-openpgp-signed = Aláírva az OpenPGP-kulcsával
compose-openpgp-attach-key = Nyilvános kulcsom csatolása
compose-openpgp-key-attached = A nyilvános kulcsa csatolva
compose-openpgp-key-not-attached = A nyilvános kulcsát nem sikerült csatolni.
compose-openpgp-no-key = Ezt az üzenetet alá kellene írni vagy titkosítani, de ennek a fióknak nincs OpenPGP-kulcsa ezen a { -device }. Kapcsolja ki mindkettőt, vagy adjon hozzá egy kulcsot a Beállításokban.
compose-openpgp-missing =
    { $count ->
        [one] Nem lehet titkosítani ehhez: { $addresses }. Ehhez a címhez még nincs OpenPGP-kulcs.
       *[other] Nem lehet titkosítani ezekhez: { $addresses }. Ezekhez a címekhez még nincsenek OpenPGP-kulcsok.
    }
compose-openpgp-find =
    { $count ->
        [one] Kulcs keresése
       *[other] Kulcsok keresése
    }
compose-openpgp-finding =
    { $count ->
        [one] A kulcs keresése…
       *[other] A kulcsok keresése…
    }
compose-openpgp-none-on-domain =
    { $count ->
        [one] A cím saját domainje nem tesz közzé kulcsot. Kereshet a keys.openpgp.org oldalon, amely így megtudja, kinek a kulcsát kereste.
       *[other] A címek saját domainjei nem tesznek közzé kulcsokat. Kereshet a keys.openpgp.org oldalon, amely így megtudja, kiknek a kulcsait kereste.
    }
compose-openpgp-none-on-server =
    { $count ->
        [one] A keys.openpgp.org oldalon sincs kulcs ehhez a címhez. Kérje meg a címzettet, hogy küldje el a kulcsát, vagy kapcsolja ki a Titkosítást.
       *[other] A keys.openpgp.org oldalon sincsenek kulcsok ezekhez a címekhez. Kérje meg a címzetteket, hogy küldjék el a kulcsaikat, vagy kapcsolja ki a Titkosítást.
    }
compose-openpgp-search-server = Keresés a keys.openpgp.org oldalon
compose-openpgp-search-failed = A keresés nem sikerült: { $error }
compose-openpgp-found = A kulcsok megvannak. Most már titkosítva küldheti el az üzenetet.
compose-format-undo = Visszavonás
compose-format-redo = Ismétlés
compose-format-font = Betűtípus
compose-format-size = Méret
compose-format-strikethrough = Áthúzás
compose-format-color = Szövegszín
compose-format-align = Igazítás
compose-format-outdent = Behúzás csökkentése
compose-format-indent = Behúzás növelése
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Rögzített szélesség
compose-font-wide = Széles
compose-font-narrow = Keskeny
compose-size-small = Kicsi
compose-size-normal = Normál
compose-size-large = Nagy
compose-size-huge = Óriási
compose-color-background = Háttérszín
compose-color-text = Szövegszín
compose-color-default = Alapértelmezett szín
compose-align-left = Balra igazítás
compose-align-center = Középre
compose-align-right = Jobbra igazítás
compose-editor-link-go = Ugrás a hivatkozásra:
compose-editor-link-change = Módosítás
compose-editor-link-remove = Eltávolítás
compose-image-small = Kicsi
compose-image-fit = Legjobb illeszkedés
compose-image-original = Eredeti méret
compose-image-full = Teljes szélesség
compose-image-beside = A szöveg mellett
compose-image-inline = A szövegben
compose-image-alt = Helyettesítő szöveg
compose-image-alt-edit = Helyettesítő szöveg szerkesztése
compose-image-alt-placeholder = Írja le a képet azoknak, akik nem látják
compose-image-remove = Eltávolítás
compose-forgot-attachment = Azt írta: „{ $word }”, de nincs melléklet. Fájlokat szeretett volna csatolni?
compose-forgot-subject = Ennek az üzenetnek nincs tárgya.
compose-add-subject = Tárgy hozzáadása
compose-send-anyway = Küldés mégis
compose-attachment-words = csatolva, csatolom, csatolt, csatolmány, csatolmányban, mellékelem, mellékelve
compose-answer-reply = Válasz
compose-answer-reply-all = Válasz mindenkinek
compose-answer-forward = Továbbítás
compose-answer-tip = Válasz, válasz mindenkinek vagy továbbítás

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = Üzenet
compose-toolbar-a11y = Formázás
compose-remove-recipient-a11y = { $address } eltávolítása
compose-attachments-a11y = Mellékletek
compose-suggestions-a11y = Javaslatok
compose-signature-a11y = Aláírás
compose-quoted-a11y = Idézett üzenet
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position } / { $count }
compose-suggestion-address-a11y = { $address }, { $position } / { $count }

compose-editor-quote-failed = Az előnézet nem érhető el. Az idézet el lesz küldve.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Sablonok
compose-templates-search = Keresés a sablonok között
compose-templates-none = Nincsenek mentett sablonok
compose-templates-none-yet = Még nincsenek sablonok. Hozzon létre egyet az „Új sablon” gombbal a Beállítások › Írás részben, vagy a „Mentés sablonként” paranccsal üzenet írása közben.
compose-templates-save = Mentés sablonként…
compose-templates-manage = Sablonok kezelése…
compose-templates-save-title = Mentés sablonként
compose-templates-save-detail = A tárgyat és az üzenetet menti. A címzettek, mellékletek, az aláírás és az idézett szöveg nem kerül bele.
compose-templates-name = Sablon neve
# The name a template gets when none is typed.
compose-templates-untitled = Névtelen
compose-templates-replace = Csere
compose-templates-do-save = Mentés
compose-templates-replaces = Már van ilyen nevű sablon. Lecseréli?
# Under the name field until a name already used is typed.
compose-templates-replace-how = Meglévő sablon cseréjéhez írja be annak nevét.
compose-templates-saved = Mentve sablonként: „{ $name }”
compose-templates-empty = Írjon valamit az üzenetbe, hogy sablonként menthesse.
compose-templates-too-large = Túl nagy egy sablonhoz. Vegyen ki egy képet, és próbálja újra.
compose-templates-full = Legfeljebb { $n } sablonja lehet. Töröljön egyet a Beállítások › Írás részben.
compose-templates-no-room = Nincs több hely a sablonoknak. Töröljön egyet itt: Beállítások › Írás.
compose-templates-taken = Már van másik sablon ezzel a névvel.
scam-reply-note = Ezt az üzenetet { $name } <{ $address }> küldte, de a válaszok ide mennek: { $reply }. Erre a címre még soha nem írt.
scam-reply-warned = Az e-mail, amelyre válaszol, csalás lehet. A válasza nem ide menne: { $address }, hanem ide: { $reply }. Erre a címre még soha nem írt.
scam-reply-instead = Válasz inkább ide: { $address }
