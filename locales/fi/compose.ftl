# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Uusi viesti
compose-reply = Vastaa
compose-pill-draft = Luonnos

# Fields
compose-from = Lähettäjä
compose-from-tip = Lähetä toisesta osoitteesta
compose-add-account = Lisää tili
compose-to = Vastaanottaja
compose-cc = Kopio
compose-bcc = Piilokopio
compose-subject = Aihe
compose-body-placeholder = Kirjoita viestisi…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Kopiot
compose-add-cc-bcc = Lisää kopio ja piilokopio
compose-hide-cc-bcc = Piilota kopio ja piilokopio
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = Näytä osoitekentät
compose-hide-addresses = Piilota osoitekentät
compose-moving-attachments = Siirretään liitteitä…

# The formatting toolbar (tooltips).
compose-format-bold = Lihavointi
compose-format-italic = Kursivointi
compose-format-underline = Alleviivaus
compose-format-link = Linkki
compose-format-bullets = Luettelomerkit
compose-format-numbers = Numeroitu luettelo
compose-format-quote = Lainaus
compose-format-clear = Poista muotoilu

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Irrota
compose-dock = Keskustelun alle
compose-open-window = Avaa omaan ikkunaan
compose-close = Sulje
compose-back-into-window = Takaisin ikkunaan

# Attachments
compose-attach = Liitä
compose-attach-files = Liitä tiedostoja
compose-preview-file = Esikatsele
compose-remove-file = Poista
compose-files-fold = Näytä yksi rivi
compose-files-unfold = Näytä kaikki liitteet
compose-no-folders = Kansioita ei voi liittää. Pakkaa ne ensin zip-tiedostoksi.
compose-too-large = Liitteiden enimmäiskoko on yhteensä 25 Mt.
compose-paste-picture-failed = Kuvaa ei voitu sijoittaa.
compose-paste-file-failed = Kopioitua tiedostoa ei voitu lukea.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Lähetetään…
compose-status-saving = Tallennetaan…
compose-status-saved = Tallennettu luonnoksiin
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = Tallennettu paikallisesti
compose-status-sample = Esittelytila: mitään ei lähetetä.
# The account it would be sent from is signed out.
compose-status-signed-out = Kirjaudu uudelleen lähettääksesi.
compose-status-drop = Pudota tiedostot tähän liittääksesi ne.
compose-discard-draft = Hylkää luonnos
compose-send-later = Lähetä myöhemmin
compose-send-later-tip = Lähetetään, kun Nimbra on käynnissä tässä { -device }
compose-send = Lähetä

# Asked when a composer with something written is closed.
compose-save-title = Tallennetaanko luonnos?
compose-save-detail = Säilytä se luonnoksissa ja viimeistele myöhemmin, tai hylkää kirjoittamasi.
compose-discard = Hylkää
compose-cancel = Peruuta
compose-save-draft = Tallenna luonnos

# Notices and errors
compose-draft-discarded = Luonnos hylätty
compose-draft-saved = Luonnos tallennettu
compose-desk-busy = Viimeistele ensin viesti tuossa ikkunassa ja palauta sitten tämä.
compose-not-connected = Tiliä ei ole vielä yhdistetty. Yritä hetken päästä uudelleen.
compose-sample-mode-drafts = Esittelytila: luonnoksia ei tallenneta.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Luonnosta ei tallennettu: { $error }
compose-not-deleted = Luonnosta ei poistettu: { $error }
compose-from-not-changed = Lähettäjää ei vaihdettu: liitteitä ei voitu lukea ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = ”{ $subject }” vaatii huomiota: { $error }
compose-still-saving = Luonnosta tallennetaan vielä. Yritä hetken päästä uudelleen.
compose-draft-deleted-elsewhere = Tämä luonnos poistettiin toisella laitteella. Jatka kirjoittamista, niin se tallennetaan uutena luonnoksena.
compose-draft-gone-on-send = Ei lähetetty: tämä luonnos lähetettiin tai poistettiin toisella laitteella. Lähetä uudelleen, niin se lähetetään uutena viestinä.
compose-sent-elsewhere = Tämä viesti lähetettiin jo toisella laitteella. Jatka kirjoittamista, niin muutoksesi tallennetaan uutena luonnoksena.
compose-forwarded-gone = Välitettävää viestiä ei ole enää palvelimella, joten sen liitteet poistettiin. Lähetä viestisi ilman niitä tai välitä viesti uudelleen sen nykyisestä paikasta.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Liitä tai kirjoita allekirjoituksen HTML
compose-editor-signature-tip = Valitse allekirjoitus
compose-editor-quote-remove = Poista lainaus
compose-editor-signature-add = Lisää allekirjoitus
compose-editor-signature-edited = Muokattu
compose-editor-quote-tip = Näytä lainattu viesti
compose-editor-label = Viesti
compose-editor-link-placeholder = Liitä tai kirjoita linkki ja paina rivinvaihtoa
compose-smime-sign = Allekirjoita varmenteellasi
compose-smime-signed = Allekirjoitettu varmenteellasi
compose-smime-encrypt = Salaa
compose-smime-encrypted = Salattu vastaanottajille
compose-smime-no-certificate = Tämä viesti pitäisi allekirjoittaa tai salata, mutta tällä tilillä ei ole varmennetta tässä { -device }. Poista molemmat käytöstä tai tuo varmenne Asetuksissa.
compose-smime-missing =
    { $count ->
        [one] Salaus ei onnistu osoitteelle { $addresses }: sille ei ole vielä varmennetta. Allekirjoitettu viesti siitä osoitteesta tuo sellaisen.
       *[other] Salaus ei onnistu osoitteille { $addresses }: niille ei ole vielä varmenteita. Allekirjoitettu viesti kustakin osoitteesta tuo sellaisen.
    }
compose-openpgp-sign = Allekirjoita OpenPGP-avaimellasi
compose-openpgp-signed = Allekirjoitettu OpenPGP-avaimellasi
compose-openpgp-attach-key = Liitä julkinen avaimeni
compose-openpgp-key-attached = Julkinen avaimesi on liitetty
compose-openpgp-key-not-attached = Julkista avaintasi ei voitu liittää.
compose-openpgp-no-key = Tämä viesti pitäisi allekirjoittaa tai salata, mutta tällä tilillä ei ole OpenPGP-avainta tässä { -device }. Poista molemmat käytöstä tai lisää avain Asetuksissa.
compose-openpgp-missing =
    { $count ->
        [one] Salaus ei onnistu osoitteelle { $addresses }: sille ei ole vielä OpenPGP-avainta.
       *[other] Salaus ei onnistu osoitteille { $addresses }: niille ei ole vielä OpenPGP-avaimia.
    }
compose-openpgp-find =
    { $count ->
        [one] Etsi avain
       *[other] Etsi avaimet
    }
compose-openpgp-finding =
    { $count ->
        [one] Etsitään avainta…
       *[other] Etsitään avaimia…
    }
compose-openpgp-none-on-domain =
    { $count ->
        [one] Vastaanottajan oma verkkotunnus ei julkaise avainta. Voit hakea palvelusta keys.openpgp.org, joka saa silloin tietää, kenen avainta etsit.
       *[other] Vastaanottajien omat verkkotunnukset eivät julkaise avaimia. Voit hakea palvelusta keys.openpgp.org, joka saa silloin tietää, keiden avaimia etsit.
    }
compose-openpgp-none-on-server =
    { $count ->
        [one] Palvelussa keys.openpgp.org ei myöskään ole avainta tälle osoitteelle. Pyydä vastaanottajaa lähettämään avaimensa sinulle tai poista Salaa käytöstä.
       *[other] Palvelussa keys.openpgp.org ei myöskään ole avaimia näille osoitteille. Pyydä vastaanottajia lähettämään avaimensa sinulle tai poista Salaa käytöstä.
    }
compose-openpgp-search-server = Hae palvelusta keys.openpgp.org
compose-openpgp-search-failed = Haku ei onnistunut: { $error }
compose-openpgp-found = Avaimet löytyivät. Voit nyt lähettää viestin salattuna.
compose-format-undo = Kumoa
compose-format-redo = Tee uudelleen
compose-format-font = Fontti
compose-format-size = Koko
compose-format-strikethrough = Yliviivaus
compose-format-color = Tekstin väri
compose-format-align = Tasaa
compose-format-outdent = Vähennä sisennystä
compose-format-indent = Lisää sisennystä
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Tasalevyinen
compose-font-wide = Leveä
compose-font-narrow = Kapea
compose-size-small = Pieni
compose-size-normal = Normaali
compose-size-large = Suuri
compose-size-huge = Valtava
compose-color-background = Taustaväri
compose-color-text = Tekstin väri
compose-color-default = Oletusväri
compose-align-left = Tasaa vasemmalle
compose-align-center = Keskitä
compose-align-right = Tasaa oikealle
compose-editor-link-go = Siirry linkkiin:
compose-editor-link-change = Muuta
compose-editor-link-remove = Poista
compose-image-small = Pieni
compose-image-fit = Paras sovitus
compose-image-original = Alkuperäinen koko
compose-image-full = Koko leveys
compose-image-beside = Tekstin vieressä
compose-image-inline = Tekstin seassa
compose-image-alt = Vaihtoehtoinen teksti
compose-image-alt-edit = Muokkaa vaihtoehtoista tekstiä
compose-image-alt-placeholder = Kuvaile kuva niille, jotka eivät näe sitä
compose-image-remove = Poista
compose-forgot-attachment = Kirjoitit ”{ $word }”, mutta mitään ei ole liitetty. Oliko tarkoitus liittää tiedostoja?
compose-forgot-subject = Tällä viestillä ei ole aihetta.
compose-add-subject = Lisää aihe
compose-send-anyway = Lähetä silti
compose-attachment-words = liitteenä, liite, liitteet, liitteessä, liitin
compose-answer-reply = Vastaa
compose-answer-reply-all = Vastaa kaikille
compose-answer-forward = Välitä
compose-answer-tip = Vastaa, vastaa kaikille tai välitä

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = Viesti
compose-toolbar-a11y = Muotoilu
compose-remove-recipient-a11y = Poista { $address }
compose-attachments-a11y = Liitteet
compose-suggestions-a11y = Ehdotukset
compose-signature-a11y = Allekirjoitus
compose-quoted-a11y = Lainattu viesti
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position }/{ $count }
compose-suggestion-address-a11y = { $address }, { $position }/{ $count }

compose-editor-quote-failed = Esikatselu ei ole käytettävissä. Lainaus lähetetään.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Mallipohjat
compose-templates-search = Hae mallipohjia
compose-templates-none = Ei tallennettuja mallipohjia
compose-templates-none-yet = Ei vielä mallipohjia. Luo sellainen valinnalla ”Uusi mallipohja” kohdassa Asetukset › Kirjoittaminen tai valinnalla ”Tallenna mallipohjaksi”, kun kirjoitat viestiä.
compose-templates-save = Tallenna mallipohjaksi…
compose-templates-manage = Hallitse mallipohjia…
compose-templates-save-title = Tallenna mallipohjaksi
compose-templates-save-detail = Tallentaa aiheen ja viestin. Vastaanottajat, liitteet, allekirjoitus ja lainattu teksti eivät tallennu.
compose-templates-name = Mallipohjan nimi
# The name a template gets when none is typed.
compose-templates-untitled = Nimetön
compose-templates-replace = Korvaa
compose-templates-do-save = Tallenna
compose-templates-replaces = Tämänniminen mallipohja on jo olemassa. Korvataanko se?
# Under the name field until a name already used is typed.
compose-templates-replace-how = Korvaa olemassa oleva mallipohja kirjoittamalla sen nimi.
compose-templates-saved = Tallennettu mallipohjaksi ”{ $name }”
compose-templates-empty = Kirjoita viestiin jotain, jotta voit tallentaa sen mallipohjaksi.
compose-templates-too-large = Liian suuri mallipohjaksi. Poista kuva ja yritä uudelleen.
compose-templates-full = Mallipohjia voi olla enintään { $n }. Poista jokin kohdassa Asetukset › Kirjoittaminen.
compose-templates-no-room = Mallipohjille ei ole enää tilaa. Poista jokin kohdassa Asetukset › Kirjoittaminen.
compose-templates-taken = Toisella mallipohjalla on jo tämä nimi.
scam-reply-note = Tämän viestin lähetti { $name } <{ $address }>, mutta vastaukset menevät osoitteeseen { $reply }, johon et ole koskaan kirjoittanut.
scam-reply-warned = Sähköposti, johon vastaat, voi olla huijaus. Vastauksesi menisi osoitteeseen { $reply }, johon et ole koskaan kirjoittanut, ei osoitteeseen { $address }.
scam-reply-instead = Vastaa sen sijaan osoitteeseen { $address }
