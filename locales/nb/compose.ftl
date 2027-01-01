# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Ny melding
compose-reply = Svar
compose-pill-draft = Utkast

# Fields
compose-from = Fra
compose-from-tip = Send fra en annen adresse
compose-add-account = Legg til konto
compose-to = Til
compose-cc = Kopi
compose-bcc = Blindkopi
compose-subject = Emne
compose-body-placeholder = Skriv meldingen din…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Kopi/blindkopi
compose-add-cc-bcc = Legg til kopi og blindkopi
compose-hide-cc-bcc = Skjul kopi og blindkopi
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = Vis adressefeltene
compose-hide-addresses = Skjul adressefeltene
compose-moving-attachments = Flytter vedleggene…

# The formatting toolbar (tooltips).
compose-format-bold = Fet
compose-format-italic = Kursiv
compose-format-underline = Understreket
compose-format-link = Lenke
compose-format-bullets = Punktliste
compose-format-numbers = Nummerert liste
compose-format-quote = Sitat
compose-format-clear = Fjern formatering

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Løsne
compose-dock = Under samtalen
compose-open-window = Åpne i eget vindu
compose-close = Lukk
compose-back-into-window = Tilbake i vinduet

# Attachments
compose-attach = Legg ved
compose-attach-files = Legg ved filer
compose-preview-file = Forhåndsvis
compose-remove-file = Fjern
compose-files-fold = Vis én linje
compose-files-unfold = Vis alle vedlegg
compose-no-folders = Mapper kan ikke legges ved. Komprimer dem først.
compose-too-large = Vedlegg kan være på 25 MB til sammen.
compose-paste-picture-failed = Bildet kunne ikke limes inn.
compose-paste-file-failed = En kopiert fil kunne ikke leses.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Sender…
compose-status-saving = Lagrer…
compose-status-saved = Lagret i Utkast
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = Lagret lokalt
compose-status-sample = Eksempelmodus: ingenting sendes.
# The account it would be sent from is signed out.
compose-status-signed-out = Logg på igjen for å sende.
compose-status-drop = Slipp filer her for å legge dem ved.
compose-discard-draft = Forkast utkast
compose-send-later = Send senere
compose-send-later-tip = Sendes fra denne { -device } mens Nimbra kjører
compose-send = Send

# Asked when a composer with something written is closed.
compose-save-title = Vil du lagre dette utkastet?
compose-save-detail = Behold det i Utkast for å fullføre senere, eller forkast det du skrev.
compose-discard = Forkast
compose-cancel = Avbryt
compose-save-draft = Lagre utkast

# Notices and errors
compose-draft-discarded = Utkastet er forkastet
compose-draft-saved = Utkastet er lagret
compose-desk-busy = Fullfør meldingen i det vinduet først, og legg så denne tilbake.
compose-not-connected = Den kontoen er ikke tilkoblet ennå. Prøv igjen om et øyeblikk.
compose-sample-mode-drafts = Eksempelmodus: utkast lagres ikke.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Utkastet ble ikke lagret: { $error }
compose-not-deleted = Utkastet ble ikke slettet: { $error }
compose-from-not-changed = Fra ble ikke endret: vedleggene kunne ikke leses ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = «{ $subject }» trenger oppmerksomhet: { $error }
compose-still-saving = Det utkastet lagres fortsatt. Prøv igjen om et øyeblikk.
compose-draft-deleted-elsewhere = Dette utkastet ble slettet fra en annen enhet. Fortsett å skrive for å lagre det som et nytt utkast.
compose-draft-gone-on-send = Ikke sendt: dette utkastet ble sendt eller slettet fra en annen enhet. Send igjen for å sende det som en ny melding.
compose-sent-elsewhere = Denne meldingen er allerede sendt fra en annen enhet. Fortsett å skrive for å lagre endringene som et nytt utkast.
compose-forwarded-gone = Den videresendte meldingen finnes ikke lenger på serveren, så vedleggene ble fjernet. Send meldingen din uten dem, eller videresend meldingen på nytt fra der den ligger nå.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Lim inn eller skriv HTML-koden for signaturen
compose-editor-signature-tip = Velg en signatur
compose-editor-quote-remove = Fjern sitat
compose-editor-signature-add = Legg til signatur
compose-editor-signature-edited = Redigert
compose-editor-quote-tip = Vis den siterte meldingen
compose-editor-label = Melding
compose-editor-link-placeholder = Lim inn eller skriv en lenke, og trykk så på returtasten
compose-smime-sign = Signer med sertifikatet ditt
compose-smime-signed = Signert med sertifikatet ditt
compose-smime-encrypt = Krypter
compose-smime-encrypted = Kryptert for mottakerne
compose-smime-no-certificate = Denne meldingen skal signeres eller krypteres, men kontoen har ikke noe sertifikat på denne { -device }. Slå av begge, eller importer sertifikatet i Innstillinger.
compose-smime-missing =
    { $count ->
        [one] Kan ikke kryptere for { $addresses }: det finnes ikke noe sertifikat for adressen ennå. En signert melding derfra gir deg et.
       *[other] Kan ikke kryptere for { $addresses }: det finnes ingen sertifikater for adressene ennå. En signert melding fra hver av dem gir deg et.
    }
compose-openpgp-sign = Signer med OpenPGP-nøkkelen din
compose-openpgp-signed = Signert med OpenPGP-nøkkelen din
compose-openpgp-attach-key = Legg ved den offentlige nøkkelen min
compose-openpgp-key-attached = Den offentlige nøkkelen din er lagt ved
compose-openpgp-key-not-attached = Den offentlige nøkkelen din kunne ikke legges ved.
compose-openpgp-no-key = Denne meldingen skal signeres eller krypteres, men kontoen har ingen OpenPGP-nøkkel på denne { -device }. Slå av begge, eller legg til en nøkkel i Innstillinger.
compose-openpgp-missing =
    { $count ->
        [one] Kan ikke kryptere for { $addresses }: det finnes ingen OpenPGP-nøkkel for adressen ennå.
       *[other] Kan ikke kryptere for { $addresses }: det finnes ingen OpenPGP-nøkler for adressene ennå.
    }
compose-openpgp-find =
    { $count ->
        [one] Finn nøkkel
       *[other] Finn nøkler
    }
compose-openpgp-finding =
    { $count ->
        [one] Leter etter nøkkelen…
       *[other] Leter etter nøklene…
    }
compose-openpgp-none-on-domain =
    { $count ->
        [one] Mottakerens eget domene publiserer ingen nøkkel. Du kan søke på keys.openpgp.org, som da får vite hvem sin nøkkel du lette etter.
       *[other] Mottakernes egne domener publiserer ingen nøkler. Du kan søke på keys.openpgp.org, som da får vite hvem sine nøkler du lette etter.
    }
compose-openpgp-none-on-server =
    { $count ->
        [one] keys.openpgp.org har heller ingen nøkkel for adressen. Be mottakeren sende deg nøkkelen sin, eller slå av Krypter.
       *[other] keys.openpgp.org har heller ingen nøkler for adressene. Be mottakerne sende deg nøklene sine, eller slå av Krypter.
    }
compose-openpgp-search-server = Søk på keys.openpgp.org
compose-openpgp-search-failed = Søket mislyktes: { $error }
compose-openpgp-found = Fant nøklene. Nå kan du sende meldingen kryptert.
compose-format-undo = Angre
compose-format-redo = Gjør om
compose-format-font = Skrift
compose-format-size = Størrelse
compose-format-strikethrough = Gjennomstreking
compose-format-color = Tekstfarge
compose-format-align = Juster
compose-format-outdent = Reduser innrykk
compose-format-indent = Øk innrykk
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Fast bredde
compose-font-wide = Bred
compose-font-narrow = Smal
compose-size-small = Liten
compose-size-normal = Normal
compose-size-large = Stor
compose-size-huge = Enorm
compose-color-background = Bakgrunnsfarge
compose-color-text = Tekstfarge
compose-color-default = Standardfarge
compose-align-left = Venstrejuster
compose-align-center = Midtstill
compose-align-right = Høyrejuster
compose-editor-link-go = Gå til lenke:
compose-editor-link-change = Endre
compose-editor-link-remove = Fjern
compose-image-small = Liten
compose-image-fit = Beste tilpasning
compose-image-original = Opprinnelig størrelse
compose-image-full = Full bredde
compose-image-beside = Ved siden av teksten
compose-image-inline = I teksten
compose-image-alt = Alternativ tekst
compose-image-alt-edit = Rediger alternativ tekst
compose-image-alt-placeholder = Beskriv bildet for dem som ikke kan se det
compose-image-remove = Fjern
compose-forgot-attachment = Du skrev «{ $word }», men ingenting er vedlagt. Ville du legge ved filer?
compose-forgot-subject = Denne meldingen har ikke noe emne.
compose-add-subject = Legg til et emne
compose-send-anyway = Send likevel
compose-attachment-words = vedlagt, vedlegg, vedlegget, legger ved, se vedlagt
compose-answer-reply = Svar
compose-answer-reply-all = Svar alle
compose-answer-forward = Videresend
compose-answer-tip = Svar, svar alle eller videresend

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = Melding
compose-toolbar-a11y = Formatering
compose-remove-recipient-a11y = Fjern { $address }
compose-attachments-a11y = Vedlegg
compose-suggestions-a11y = Forslag
compose-signature-a11y = Signatur
compose-quoted-a11y = Sitert melding
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position } av { $count }
compose-suggestion-address-a11y = { $address }, { $position } av { $count }

compose-editor-quote-failed = Forhåndsvisning er ikke tilgjengelig. Sitatet blir sendt.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Maler
compose-templates-search = Søk i maler
compose-templates-none = Ingen lagrede maler
compose-templates-none-yet = Ingen maler ennå. Lag en med «Ny mal» i Innstillinger › Skriving, eller med «Lagre som mal» mens du skriver en melding.
compose-templates-save = Lagre som mal …
compose-templates-manage = Behandle maler …
compose-templates-save-title = Lagre som mal
compose-templates-save-detail = Lagrer emnet og meldingen. Mottakere, vedlegg, signaturen din og sitert tekst blir ikke med.
compose-templates-name = Navn på malen
# The name a template gets when none is typed.
compose-templates-untitled = Uten navn
compose-templates-replace = Erstatt
compose-templates-do-save = Lagre
compose-templates-replaces = Det finnes allerede en mal med dette navnet. Vil du erstatte den?
# Under the name field until a name already used is typed.
compose-templates-replace-how = Skriv inn navnet på en eksisterende mal for å erstatte den.
compose-templates-saved = Lagret som malen «{ $name }»
compose-templates-empty = Skriv noe i meldingen for å lagre den som mal.
compose-templates-too-large = For stor for en mal. Fjern et bilde og prøv igjen.
compose-templates-full = Du kan ha opptil { $n } maler. Slett en i Innstillinger › Skriving.
compose-templates-no-room = Det er ikke plass til flere maler. Slett en i Innstillinger › Skriving.
compose-templates-taken = En annen mal har allerede dette navnet.
scam-reply-note = Denne meldingen ble sendt fra { $name } <{ $address }>, men svar går til { $reply }, en adresse du aldri har skrevet til.
scam-reply-warned = E-posten du svarer på, kan være svindel. Svaret ditt ville gått til { $reply }, en adresse du aldri har skrevet til, ikke til { $address }.
scam-reply-instead = Svar til { $address } i stedet
