# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Nieuw bericht
compose-reply = Antwoord
compose-pill-draft = Concept

# Fields
compose-from = Van
compose-from-tip = Verstuur vanaf een ander adres
compose-add-account = Voeg account toe
compose-to = Aan
compose-cc = Cc
compose-bcc = Bcc
compose-subject = Onderwerp
compose-body-placeholder = Schrijf je bericht…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Cc Bcc
compose-add-cc-bcc = Voeg Cc en Bcc toe
compose-hide-cc-bcc = Verberg Cc en Bcc
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = Toon adresvelden
compose-hide-addresses = Verberg adresvelden
compose-moving-attachments = Bijlagen worden verplaatst…

# The formatting toolbar (tooltips).
compose-format-bold = Vet
compose-format-italic = Cursief
compose-format-underline = Onderstreept
compose-format-link = Link
compose-format-bullets = Lijst met opsommingstekens
compose-format-numbers = Genummerde lijst
compose-format-quote = Citaat
compose-format-clear = Wis opmaak

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Maak los
compose-dock = Onder het gesprek
compose-open-window = Open in eigen venster
compose-close = Sluit
compose-back-into-window = Terug in het venster

# Attachments
compose-attach = Voeg toe
compose-attach-files = Voeg bestanden toe
compose-preview-file = Voorvertoning
compose-remove-file = Verwijder
compose-files-fold = Toon één regel
compose-files-unfold = Toon alle bijlagen
compose-no-folders = Mappen kunnen niet worden bijgevoegd. Comprimeer ze eerst.
compose-too-large = Bijlagen mogen samen 25 MB zijn.
compose-paste-picture-failed = De afbeelding kon niet worden geplakt.
compose-paste-file-failed = Een gekopieerd bestand kon niet worden gelezen.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Versturen…
compose-status-saving = Bewaren…
compose-status-saved = Bewaard in Concepten
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = Lokaal bewaard
compose-status-sample = Voorbeeldmodus: er wordt niets verstuurd.
# The account it would be sent from is signed out.
compose-status-signed-out = Log opnieuw in om te versturen.
compose-status-drop = Sleep bestanden hierheen om ze bij te voegen.
compose-discard-draft = Gooi concept weg
compose-send-later = Verstuur later
compose-send-later-tip = Verstuurd vanaf deze { -device } zolang Nimbra draait
compose-send = Verstuur

# Asked when a composer with something written is closed.
compose-save-title = Dit concept bewaren?
compose-save-detail = Bewaar het in Concepten om later af te maken, of gooi weg wat je schreef.
compose-discard = Gooi weg
compose-cancel = Annuleer
compose-save-draft = Bewaar concept

# Notices and errors
compose-draft-discarded = Concept weggegooid
compose-draft-saved = Concept bewaard
compose-desk-busy = Maak eerst het bericht in dat venster af en zet dit dan terug.
compose-not-connected = Dat account is nog niet verbonden. Probeer het zo opnieuw.
compose-sample-mode-drafts = Voorbeeldmodus: concepten worden niet bewaard.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Het concept is niet bewaard: { $error }
compose-not-deleted = Het concept is niet verwijderd: { $error }
compose-from-not-changed = Van is niet gewijzigd: de bijlagen konden niet worden gelezen ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = “{ $subject }” vraagt aandacht: { $error }
compose-still-saving = Dat concept wordt nog bewaard. Probeer het zo opnieuw.
compose-draft-deleted-elsewhere = Dit concept is op een ander apparaat verwijderd. Schrijf verder om het als nieuw concept te bewaren.
compose-draft-gone-on-send = Niet verstuurd: dit concept is op een ander apparaat verstuurd of verwijderd. Verstuur opnieuw om het als nieuw bericht te versturen.
compose-sent-elsewhere = Dit bericht is al vanaf een ander apparaat verstuurd. Schrijf verder om je wijzigingen als nieuw concept te bewaren.
compose-forwarded-gone = Het doorgestuurde bericht staat niet meer op de server, dus de bijlagen ervan zijn verwijderd. Verstuur je bericht zonder ze, of stuur het bericht opnieuw door vanaf de plek waar het nu staat.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Plak of schrijf de HTML van de handtekening
compose-editor-signature-tip = Kies een handtekening
compose-editor-quote-remove = Citaat verwijderen
compose-editor-signature-add = Voeg handtekening toe
compose-editor-signature-edited = Bewerkt
compose-editor-quote-tip = Toon het geciteerde bericht
compose-editor-label = Bericht
compose-editor-link-placeholder = Plak of typ een link en druk op Return
compose-smime-sign = Ondertekenen met je certificaat
compose-smime-signed = Ondertekend met je certificaat
compose-smime-encrypt = Versleutelen
compose-smime-encrypted = Versleuteld voor de ontvangers
compose-smime-no-certificate = Dit bericht moet worden ondertekend of versleuteld, maar dit account heeft geen certificaat op deze { -device }. Zet beide uit, of importeer het certificaat in Instellingen.
compose-smime-missing =
    { $count ->
        [one] Kan niet versleutelen voor { $addresses }: er is nog geen certificaat voor dit adres. Een ondertekend bericht van dit adres levert er een op.
       *[other] Kan niet versleutelen voor { $addresses }: er zijn nog geen certificaten voor deze adressen. Een ondertekend bericht van elk adres levert er een op.
    }
compose-openpgp-sign = Ondertekenen met je OpenPGP-sleutel
compose-openpgp-signed = Ondertekend met je OpenPGP-sleutel
compose-openpgp-attach-key = Mijn openbare sleutel bijvoegen
compose-openpgp-key-attached = Je openbare sleutel is bijgevoegd
compose-openpgp-key-not-attached = Je openbare sleutel kon niet worden bijgevoegd.
compose-openpgp-no-key = Dit bericht moet worden ondertekend of versleuteld, maar dit account heeft geen OpenPGP-sleutel op deze { -device }. Zet beide uit, of voeg een sleutel toe in Instellingen.
compose-openpgp-missing =
    { $count ->
        [one] Kan niet versleutelen voor { $addresses }: er is nog geen OpenPGP-sleutel voor dit adres.
       *[other] Kan niet versleutelen voor { $addresses }: er zijn nog geen OpenPGP-sleutels voor deze adressen.
    }
compose-openpgp-find =
    { $count ->
        [one] Zoek sleutel
       *[other] Zoek sleutels
    }
compose-openpgp-finding =
    { $count ->
        [one] Sleutel zoeken…
       *[other] Sleutels zoeken…
    }
compose-openpgp-none-on-domain =
    { $count ->
        [one] Het eigen domein van dit adres publiceert geen sleutel. Je kunt zoeken op keys.openpgp.org, dat dan weet wiens sleutel je zocht.
       *[other] De eigen domeinen van deze adressen publiceren geen sleutels. Je kunt zoeken op keys.openpgp.org, dat dan weet wiens sleutels je zocht.
    }
compose-openpgp-none-on-server =
    { $count ->
        [one] Ook keys.openpgp.org heeft geen sleutel voor dit adres. Vraag of ze je hun sleutel sturen, of zet Versleutelen uit.
       *[other] Ook keys.openpgp.org heeft geen sleutels voor deze adressen. Vraag of ze je hun sleutels sturen, of zet Versleutelen uit.
    }
compose-openpgp-search-server = Zoek op keys.openpgp.org
compose-openpgp-search-failed = Het zoeken is mislukt: { $error }
compose-openpgp-found = Sleutels gevonden. Je kunt het nu versleuteld versturen.
compose-format-undo = Ongedaan maken
compose-format-redo = Opnieuw
compose-format-font = Lettertype
compose-format-size = Grootte
compose-format-strikethrough = Doorhalen
compose-format-color = Tekstkleur
compose-format-align = Uitlijnen
compose-format-outdent = Inspringing verkleinen
compose-format-indent = Inspringing vergroten
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Vaste breedte
compose-font-wide = Breed
compose-font-narrow = Smal
compose-size-small = Klein
compose-size-normal = Normaal
compose-size-large = Groot
compose-size-huge = Enorm
compose-color-background = Achtergrondkleur
compose-color-text = Tekstkleur
compose-color-default = Standaardkleur
compose-align-left = Links uitlijnen
compose-align-center = Centreren
compose-align-right = Rechts uitlijnen
compose-editor-link-go = Naar link:
compose-editor-link-change = Wijzigen
compose-editor-link-remove = Verwijderen
compose-image-small = Klein
compose-image-fit = Passend
compose-image-original = Oorspronkelijk formaat
compose-image-full = Volledige breedte
compose-image-beside = Naast de tekst
compose-image-inline = In de tekst
compose-image-alt = Alternatieve tekst
compose-image-alt-edit = Alternatieve tekst bewerken
compose-image-alt-placeholder = Beschrijf de afbeelding voor wie hem niet kan zien
compose-image-remove = Verwijderen
compose-forgot-attachment = Je schreef ‘{ $word }’, maar er is niets bijgevoegd. Wilde je bestanden bijvoegen?
compose-forgot-subject = Dit bericht heeft geen onderwerp.
compose-add-subject = Onderwerp toevoegen
compose-send-anyway = Toch verzenden
compose-attachment-words = bijgevoegd, bijlage, bijlagen, in de bijlage, bijgaand, voeg ik bij
compose-answer-reply = Beantwoord
compose-answer-reply-all = Beantwoord allen
compose-answer-forward = Stuur door
compose-answer-tip = Beantwoord, beantwoord allen of stuur door

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = Bericht
compose-toolbar-a11y = Opmaak
compose-remove-recipient-a11y = Verwijder { $address }
compose-attachments-a11y = Bijlagen
compose-suggestions-a11y = Suggesties
compose-signature-a11y = Handtekening
compose-quoted-a11y = Geciteerd bericht
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position } van { $count }
compose-suggestion-address-a11y = { $address }, { $position } van { $count }

compose-editor-quote-failed = Voorvertoning niet beschikbaar. Het citaat wordt verzonden.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Sjablonen
compose-templates-search = Sjablonen zoeken
compose-templates-none = Geen bewaarde sjablonen
compose-templates-none-yet = Nog geen sjablonen. Maak er een met ‘Nieuw sjabloon’ in Instellingen › Opstellen, of met ‘Bewaren als sjabloon’ terwijl je een bericht schrijft.
compose-templates-save = Bewaren als sjabloon…
compose-templates-manage = Sjablonen beheren…
compose-templates-save-title = Bewaren als sjabloon
compose-templates-save-detail = Bewaart het onderwerp en het bericht. Ontvangers, bijlagen, je handtekening en geciteerde tekst worden niet meegenomen.
compose-templates-name = Naam van sjabloon
# The name a template gets when none is typed.
compose-templates-untitled = Naamloos
compose-templates-replace = Vervangen
compose-templates-do-save = Bewaren
compose-templates-replaces = Er bestaat al een sjabloon met deze naam. Vervangen?
# Under the name field until a name already used is typed.
compose-templates-replace-how = Voer de naam van een bestaand sjabloon in om het te vervangen.
compose-templates-saved = Bewaard als sjabloon “{ $name }”
compose-templates-empty = Schrijf iets in het bericht om het als sjabloon te bewaren.
compose-templates-too-large = Te groot voor een sjabloon. Haal een afbeelding weg en probeer het opnieuw.
compose-templates-full = Je kunt maximaal { $n } sjablonen hebben. Verwijder er een in Instellingen › Opstellen.
compose-templates-no-room = Er is geen ruimte meer voor sjablonen. Verwijder er een in Instellingen › Opstellen.
compose-templates-taken = Een ander sjabloon heeft al deze naam.
scam-reply-note = Dit bericht is gestuurd door { $name } <{ $address }>, maar antwoorden gaan naar { $reply }, een adres waaraan je nog nooit hebt geschreven.
scam-reply-warned = De e-mail die je beantwoordt, is mogelijk oplichting. Je antwoord zou naar { $reply } gaan, een adres waaraan je nog nooit hebt geschreven, niet naar { $address }.
scam-reply-instead = In plaats daarvan { $address } antwoorden
