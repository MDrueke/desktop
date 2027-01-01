# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Ny besked
compose-reply = Svar
compose-pill-draft = Kladde

# Fields
compose-from = Fra
compose-from-tip = Send fra en anden adresse
compose-add-account = Tilføj konto
compose-to = Til
compose-cc = Cc
compose-bcc = Bcc
compose-subject = Emne
compose-body-placeholder = Skriv din besked…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Cc Bcc
compose-add-cc-bcc = Tilføj Cc og Bcc
compose-hide-cc-bcc = Skjul Cc og Bcc
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = Vis adressefelter
compose-hide-addresses = Skjul adressefelter
compose-moving-attachments = Flytter bilagene…

# The formatting toolbar (tooltips).
compose-format-bold = Fed
compose-format-italic = Kursiv
compose-format-underline = Understreget
compose-format-link = Link
compose-format-bullets = Punktopstilling
compose-format-numbers = Nummereret liste
compose-format-quote = Citat
compose-format-clear = Ryd formatering

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Løsriv
compose-dock = Under samtalen
compose-open-window = Åbn i sit eget vindue
compose-close = Luk
compose-back-into-window = Tilbage i vinduet

# Attachments
compose-attach = Vedhæft
compose-attach-files = Vedhæft filer
compose-preview-file = Eksempel
compose-remove-file = Fjern
compose-files-fold = Vis én linje
compose-files-unfold = Vis alle bilag
compose-no-folders = Mapper kan ikke vedhæftes. Zip dem først.
compose-too-large = Bilag må i alt fylde 25 MB.
compose-paste-picture-failed = Billedet kunne ikke sættes ind.
compose-paste-file-failed = En kopieret fil kunne ikke læses.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Sender…
compose-status-saving = Gemmer…
compose-status-saved = Gemt i Kladder
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = Gemt lokalt
compose-status-sample = Eksempeltilstand: intet sendes.
# The account it would be sent from is signed out.
compose-status-signed-out = Log ind igen for at sende.
compose-status-drop = Slip filer her for at vedhæfte dem.
compose-discard-draft = Kassér kladde
compose-send-later = Send senere
compose-send-later-tip = Sendes fra denne { -device }, mens Nimbra kører
compose-send = Send

# Asked when a composer with something written is closed.
compose-save-title = Gem denne kladde?
compose-save-detail = Behold den i Kladder for at gøre den færdig senere, eller kassér det, du skrev.
compose-discard = Kassér
compose-cancel = Annuller
compose-save-draft = Gem kladde

# Notices and errors
compose-draft-discarded = Kladde kasseret
compose-draft-saved = Kladde gemt
compose-desk-busy = Gør beskeden i det vindue færdig først, og sæt så denne tilbage.
compose-not-connected = Den konto er ikke forbundet endnu. Prøv igen om et øjeblik.
compose-sample-mode-drafts = Eksempeltilstand: kladder gemmes ikke.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Kladden blev ikke gemt: { $error }
compose-not-deleted = Kladden blev ikke slettet: { $error }
compose-from-not-changed = Fra blev ikke ændret: bilagene kunne ikke læses ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = “{ $subject }” kræver opmærksomhed: { $error }
compose-still-saving = Den kladde er stadig ved at blive gemt. Prøv igen om et øjeblik.
compose-draft-deleted-elsewhere = Denne kladde blev slettet fra en anden enhed. Skriv videre for at gemme den som en ny kladde.
compose-draft-gone-on-send = Ikke sendt: denne kladde blev sendt eller slettet fra en anden enhed. Send igen for at sende den som en ny besked.
compose-sent-elsewhere = Denne besked er allerede sendt fra en anden enhed. Skriv videre for at gemme dine ændringer som en ny kladde.
compose-forwarded-gone = Den videresendte besked er ikke længere på serveren, så dens bilag blev fjernet. Send din besked uden dem, eller videresend beskeden igen fra der, hvor den ligger nu.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Indsæt eller skriv signaturens HTML
compose-editor-signature-tip = Vælg en signatur
compose-editor-quote-remove = Fjern citat
compose-editor-signature-add = Tilføj signatur
compose-editor-signature-edited = Redigeret
compose-editor-quote-tip = Vis den citerede besked
compose-editor-label = Besked
compose-editor-link-placeholder = Indsæt eller skriv et link, og tryk på Retur
compose-smime-sign = Signér med dit certifikat
compose-smime-signed = Signeret med dit certifikat
compose-smime-encrypt = Kryptér
compose-smime-encrypted = Krypteret til modtagerne
compose-smime-no-certificate = Denne besked skal signeres eller krypteres, men kontoen har intet certifikat på denne { -device }. Slå begge fra, eller importér certifikatet i Indstillinger.
compose-smime-missing =
    { $count ->
        [one] Kan ikke kryptere til { $addresses }: der er endnu intet certifikat for adressen. En signeret besked fra den giver et.
       *[other] Kan ikke kryptere til { $addresses }: der er endnu ingen certifikater for adresserne. En signeret besked fra hver af dem giver et.
    }
compose-openpgp-sign = Signér med din OpenPGP-nøgle
compose-openpgp-signed = Signeret med din OpenPGP-nøgle
compose-openpgp-attach-key = Vedhæft min offentlige nøgle
compose-openpgp-key-attached = Din offentlige nøgle er vedhæftet
compose-openpgp-key-not-attached = Din offentlige nøgle kunne ikke vedhæftes.
compose-openpgp-no-key = Denne besked skal signeres eller krypteres, men kontoen har ingen OpenPGP-nøgle på denne { -device }. Slå begge fra, eller tilføj en nøgle i Indstillinger.
compose-openpgp-missing =
    { $count ->
        [one] Kan ikke kryptere til { $addresses }: der er endnu ingen OpenPGP-nøgle for adressen.
       *[other] Kan ikke kryptere til { $addresses }: der er endnu ingen OpenPGP-nøgler for adresserne.
    }
compose-openpgp-find =
    { $count ->
        [one] Find nøgle
       *[other] Find nøgler
    }
compose-openpgp-finding =
    { $count ->
        [one] Leder efter nøglen…
       *[other] Leder efter nøglerne…
    }
compose-openpgp-none-on-domain =
    { $count ->
        [one] Modtagerens eget domæne offentliggør ingen nøgle. Du kan søge på keys.openpgp.org, som så får at vide, hvis nøgle du ledte efter.
       *[other] Modtagernes egne domæner offentliggør ingen nøgler. Du kan søge på keys.openpgp.org, som så får at vide, hvis nøgler du ledte efter.
    }
compose-openpgp-none-on-server =
    { $count ->
        [one] keys.openpgp.org har heller ingen nøgle for adressen. Bed modtageren sende dig sin nøgle, eller slå Kryptér fra.
       *[other] keys.openpgp.org har heller ingen nøgler for adresserne. Bed modtagerne sende dig deres nøgler, eller slå Kryptér fra.
    }
compose-openpgp-search-server = Søg på keys.openpgp.org
compose-openpgp-search-failed = Søgningen mislykkedes: { $error }
compose-openpgp-found = Nøglerne er fundet. Du kan nu sende beskeden krypteret.
compose-format-undo = Fortryd
compose-format-redo = Gentag
compose-format-font = Skrifttype
compose-format-size = Størrelse
compose-format-strikethrough = Gennemstreget
compose-format-color = Tekstfarve
compose-format-align = Juster
compose-format-outdent = Formindsk indrykning
compose-format-indent = Forøg indrykning
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Fast bredde
compose-font-wide = Bred
compose-font-narrow = Smal
compose-size-small = Lille
compose-size-normal = Normal
compose-size-large = Stor
compose-size-huge = Kæmpe
compose-color-background = Baggrundsfarve
compose-color-text = Tekstfarve
compose-color-default = Standardfarve
compose-align-left = Venstrejuster
compose-align-center = Centrer
compose-align-right = Højrejuster
compose-editor-link-go = Gå til link:
compose-editor-link-change = Skift
compose-editor-link-remove = Fjern
compose-image-small = Lille
compose-image-fit = Bedste tilpasning
compose-image-original = Original størrelse
compose-image-full = Fuld bredde
compose-image-beside = Ved siden af teksten
compose-image-inline = I teksten
compose-image-alt = Alt-tekst
compose-image-alt-edit = Rediger alt-tekst
compose-image-alt-placeholder = Beskriv billedet for dem, der ikke kan se det
compose-image-remove = Fjern
compose-forgot-attachment = Du skrev “{ $word }”, men intet er vedhæftet. Ville du vedhæfte filer?
compose-forgot-subject = Denne besked har intet emne.
compose-add-subject = Tilføj et emne
compose-send-anyway = Send alligevel
compose-attachment-words = vedhæftet, vedhæftede, vedhæfter, vedhæftning, vedhæftningen, se vedhæftede
compose-answer-reply = Svar
compose-answer-reply-all = Svar alle
compose-answer-forward = Videresend
compose-answer-tip = Svar, svar alle eller videresend

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = Besked
compose-toolbar-a11y = Formatering
compose-remove-recipient-a11y = Fjern { $address }
compose-attachments-a11y = Bilag
compose-suggestions-a11y = Forslag
compose-signature-a11y = Signatur
compose-quoted-a11y = Citeret besked
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position } af { $count }
compose-suggestion-address-a11y = { $address }, { $position } af { $count }

compose-editor-quote-failed = Forhåndsvisning er ikke tilgængelig. Citatet sendes med.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Skabeloner
compose-templates-search = Søg i skabeloner
compose-templates-none = Ingen gemte skabeloner
compose-templates-none-yet = Ingen skabeloner endnu. Opret en med “Ny skabelon” i Indstillinger › Skrivning eller med “Gem som skabelon”, mens du skriver en besked.
compose-templates-save = Gem som skabelon…
compose-templates-manage = Administrer skabeloner…
compose-templates-save-title = Gem som skabelon
compose-templates-save-detail = Gemmer emnet og beskeden. Modtagere, vedhæftede filer, din signatur og citeret tekst kommer ikke med.
compose-templates-name = Skabelonens navn
# The name a template gets when none is typed.
compose-templates-untitled = Uden navn
compose-templates-replace = Erstat
compose-templates-do-save = Gem
compose-templates-replaces = Der findes allerede en skabelon med dette navn. Vil du erstatte den?
# Under the name field until a name already used is typed.
compose-templates-replace-how = Skriv navnet på en eksisterende skabelon for at erstatte den.
compose-templates-saved = Gemt som skabelonen “{ $name }”
compose-templates-empty = Skriv noget i beskeden for at gemme den som skabelon.
compose-templates-too-large = For stor til en skabelon. Fjern et billede, og prøv igen.
compose-templates-full = Du kan højst have { $n } skabeloner. Slet en i Indstillinger › Skrivning.
compose-templates-no-room = Der er ikke plads til flere skabeloner. Slet en i Indstillinger › Skrivning.
compose-templates-taken = En anden skabelon har allerede dette navn.
scam-reply-note = Denne besked blev sendt fra { $name } <{ $address }>, men svar går til { $reply }, en adresse, du aldrig har skrevet til.
scam-reply-warned = Den e-mail, du svarer på, kan være svindel. Dit svar ville gå til { $reply }, en adresse, du aldrig har skrevet til, ikke til { $address }.
scam-reply-instead = Svar til { $address } i stedet
