# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Mesazh i ri
compose-reply = Përgjigje
compose-pill-draft = Skicë

# Fields
compose-from = Nga
compose-from-tip = Dërgo nga një adresë tjetër
compose-add-account = Shto llogari
compose-to = Për
compose-cc = Cc
compose-bcc = Bcc
compose-subject = Subjekti
compose-body-placeholder = Shkruani mesazhin…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Cc Bcc
compose-add-cc-bcc = Shto Cc dhe Bcc
compose-hide-cc-bcc = Fshih Cc dhe Bcc
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = Shfaq fushat e adresave
compose-hide-addresses = Fshih fushat e adresave
compose-moving-attachments = Po zhvendosen bashkëngjitjet…

# The formatting toolbar (tooltips).
compose-format-bold = I trashë
compose-format-italic = I pjerrët
compose-format-underline = I nënvizuar
compose-format-link = Lidhje
compose-format-bullets = Listë me pika
compose-format-numbers = Listë me numra
compose-format-quote = Citim
compose-format-clear = Hiq formatimin

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Nxirre jashtë
compose-dock = Nën bisedë
compose-open-window = Hap në dritare më vete
compose-close = Mbyll
compose-back-into-window = Kthe në dritare

# Attachments
compose-attach = Bashkëngjit
compose-attach-files = Bashkëngjit skedarë
compose-preview-file = Parapamje
compose-remove-file = Hiq
compose-files-fold = Shfaq një rresht
compose-files-unfold = Shfaq të gjitha bashkëngjitjet
compose-no-folders = Dosjet nuk mund të bashkëngjiten. Ngjeshini fillimisht në ZIP.
compose-too-large = Bashkëngjitjet mund të jenë gjithsej deri në 25 MB.
compose-paste-picture-failed = Imazhi nuk mund të ngjitej.
compose-paste-file-failed = Një skedar i kopjuar nuk mund të lexohej.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Po dërgohet…
compose-status-saving = Po ruhet…
compose-status-saved = U ruajt te Skicat
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = U ruajt lokalisht
compose-status-sample = Modalitet shembull: asgjë nuk dërgohet.
# The account it would be sent from is signed out.
compose-status-signed-out = Hyni përsëri për të dërguar.
compose-status-drop = Lëshoni skedarët këtu për t’i bashkëngjitur.
compose-discard-draft = Hidh skicën
compose-send-later = Dërgo më vonë
compose-send-later-tip = Dërgohet nga ky { -device } kur Nimbra është e hapur
compose-send = Dërgo

# Asked when a composer with something written is closed.
compose-save-title = Ta ruajmë këtë skicë?
compose-save-detail = Mbajeni te Skicat për ta përfunduar më vonë, ose hidhni atë që shkruat.
compose-discard = Hidh
compose-cancel = Anulo
compose-save-draft = Ruaj skicën

# Notices and errors
compose-draft-discarded = Skica u hodh
compose-draft-saved = Skica u ruajt
compose-desk-busy = Përfundoni fillimisht mesazhin në atë dritare, pastaj ktheni këtë në vend.
compose-not-connected = Ajo llogari nuk është lidhur ende. Provoni përsëri pas pak.
compose-sample-mode-drafts = Modalitet shembull: skicat nuk ruhen.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Skica nuk u ruajt: { $error }
compose-not-deleted = Skica nuk u fshi: { $error }
compose-from-not-changed = Fusha “Nga” nuk u ndryshua: bashkëngjitjet nuk u lexuan ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = “{ $subject }” ka nevojë për vëmendje: { $error }
compose-still-saving = Ajo skicë ende po ruhet. Provoni përsëri pas pak.
compose-draft-deleted-elsewhere = Kjo skicë u fshi nga një pajisje tjetër. Vazhdoni të shkruani për ta ruajtur si skicë të re.
compose-draft-gone-on-send = Nuk u dërgua: kjo skicë u dërgua ose u fshi nga një pajisje tjetër. Dërgojeni përsëri për ta dërguar si mesazh të ri.
compose-sent-elsewhere = Ky mesazh është dërguar tashmë nga një pajisje tjetër. Vazhdoni të shkruani për t’i ruajtur ndryshimet si skicë të re.
compose-forwarded-gone = Mesazhi që përcillet nuk është më në server, ndaj bashkëngjitjet e tij u hoqën. Dërgojeni mesazhin tuaj pa to, ose përcilleni sërish mesazhin nga vendi ku ndodhet tani.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Ngjitni ose shkruani HTML-në e nënshkrimit
compose-editor-signature-tip = Zgjidhni një nënshkrim
compose-editor-quote-remove = Hiq citimin
compose-editor-signature-add = Shto nënshkrim
compose-editor-signature-edited = E ndryshuar
compose-editor-quote-tip = Shfaq mesazhin e cituar
compose-editor-label = Mesazhi
compose-editor-link-placeholder = Ngjitni ose shkruani një lidhje, pastaj shtypni Enter
compose-smime-sign = Nënshkruaje me certifikatën tuaj
compose-smime-signed = I nënshkruar me certifikatën tuaj
compose-smime-encrypt = Enkripto
compose-smime-encrypted = I enkriptuar për marrësit
compose-smime-no-certificate = Ky mesazh kërkon të nënshkruhet ose të enkriptohet, por kjo llogari nuk ka certifikatë në këtë { -device }. Çaktivizoni të dyja, ose importoni certifikatën te Preferencat.
compose-smime-missing =
    { $count ->
        [one] Nuk mund të enkriptohet për { $addresses }: ende nuk ka certifikatë për këtë adresë. Një mesazh i nënshkruar prej saj sjell një të tillë.
       *[other] Nuk mund të enkriptohet për { $addresses }: ende nuk ka certifikata për këto adresa. Një mesazh i nënshkruar prej secilës sjell një të tillë.
    }
compose-openpgp-sign = Nënshkruaje me çelësin tuaj OpenPGP
compose-openpgp-signed = I nënshkruar me çelësin tuaj OpenPGP
compose-openpgp-attach-key = Bashkëngjit çelësin tim publik
compose-openpgp-key-attached = Çelësi juaj publik është bashkëngjitur
compose-openpgp-key-not-attached = Çelësi juaj publik nuk mund të bashkëngjitej.
compose-openpgp-no-key = Ky mesazh kërkon të nënshkruhet ose të enkriptohet, por kjo llogari nuk ka çelës OpenPGP në këtë { -device }. Çaktivizoni të dyja, ose shtoni një çelës te Preferencat.
compose-openpgp-missing =
    { $count ->
        [one] Nuk mund të enkriptohet për { $addresses }: ende nuk ka çelës OpenPGP për këtë adresë.
       *[other] Nuk mund të enkriptohet për { $addresses }: ende nuk ka çelësa OpenPGP për këto adresa.
    }
compose-openpgp-find =
    { $count ->
        [one] Gjej çelësin
       *[other] Gjej çelësat
    }
compose-openpgp-finding =
    { $count ->
        [one] Po kërkohet çelësi…
       *[other] Po kërkohen çelësat…
    }
compose-openpgp-none-on-domain =
    { $count ->
        [one] Domeni i kësaj adrese nuk publikon çelës. Mund të kërkoni te keys.openpgp.org, i cili kështu mëson çelësin e kujt kërkuat.
       *[other] Domenet e këtyre adresave nuk publikojnë çelësa. Mund të kërkoni te keys.openpgp.org, i cili kështu mëson çelësat e kujt kërkuat.
    }
compose-openpgp-none-on-server =
    { $count ->
        [one] As keys.openpgp.org nuk ka çelës për këtë adresë. Kërkojini t’ju dërgojë çelësin e vet, ose çaktivizoni Enkriptimin.
       *[other] As keys.openpgp.org nuk ka çelësa për këto adresa. Kërkojuni t’ju dërgojnë çelësat e tyre, ose çaktivizoni Enkriptimin.
    }
compose-openpgp-search-server = Kërko te keys.openpgp.org
compose-openpgp-search-failed = Kërkimi nuk funksionoi: { $error }
compose-openpgp-found = Çelësat u gjetën. Tani mund ta dërgoni të enkriptuar.
compose-format-undo = Zhbëj
compose-format-redo = Ribëj
compose-format-font = Shkronja
compose-format-size = Madhësia
compose-format-strikethrough = Vijëzim
compose-format-color = Ngjyra e tekstit
compose-format-align = Rreshto
compose-format-outdent = Zvogëlo dhëmbëzimin
compose-format-indent = Rrit dhëmbëzimin
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Gjerësi fikse
compose-font-wide = E gjerë
compose-font-narrow = E ngushtë
compose-size-small = E vogël
compose-size-normal = Normale
compose-size-large = E madhe
compose-size-huge = Shumë e madhe
compose-color-background = Ngjyra e sfondit
compose-color-text = Ngjyra e tekstit
compose-color-default = Ngjyra e parazgjedhur
compose-align-left = Rreshto majtas
compose-align-center = Në qendër
compose-align-right = Rreshto djathtas
compose-editor-link-go = Shko te lidhja:
compose-editor-link-change = Ndrysho
compose-editor-link-remove = Hiq
compose-image-small = E vogël
compose-image-fit = Përshtatja më e mirë
compose-image-original = Madhësia origjinale
compose-image-full = Gjerësi e plotë
compose-image-beside = Pranë tekstit
compose-image-inline = Në tekst
compose-image-alt = Tekst alternativ
compose-image-alt-edit = Ndrysho tekstin alternativ
compose-image-alt-placeholder = Përshkruaje figurën për ata që nuk e shohin dot
compose-image-remove = Hiq
compose-forgot-attachment = Shkruat “{ $word }”, por nuk ka asgjë bashkëngjitur. Donit të bashkëngjitni skedarë?
compose-forgot-subject = Ky mesazh nuk ka subjekt.
compose-add-subject = Shto një subjekt
compose-send-anyway = Dërgo gjithsesi
compose-attachment-words = bashkëngjitur, bashkëngjitje, bashkëngjitjen, bashkëngjis
compose-answer-reply = Përgjigju
compose-answer-reply-all = Përgjigju të gjithëve
compose-answer-forward = Përcill
compose-answer-tip = Përgjigju, përgjigju të gjithëve ose përcill

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = Mesazhi
compose-toolbar-a11y = Formatimi
compose-remove-recipient-a11y = Hiq { $address }
compose-attachments-a11y = Bashkëngjitjet
compose-suggestions-a11y = Sugjerimet
compose-signature-a11y = Nënshkrimi
compose-quoted-a11y = Mesazhi i cituar
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position } nga { $count }
compose-suggestion-address-a11y = { $address }, { $position } nga { $count }

compose-editor-quote-failed = Pamja paraprake nuk është e disponueshme. Citimi do të dërgohet.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Shabllonet
compose-templates-search = Kërko te shabllonet
compose-templates-none = Nuk ka shabllone të ruajtura
compose-templates-none-yet = Ende nuk ka shabllone. Krijoni një me “Shabllon i ri” te Preferencat › Shkrimi, ose me “Ruaje si shabllon” kur shkruani një mesazh.
compose-templates-save = Ruaje si shabllon…
compose-templates-manage = Menaxho shabllonet…
compose-templates-save-title = Ruaje si shabllon
compose-templates-save-detail = Ruan subjektin dhe mesazhin. Marrësit, bashkëngjitjet, nënshkrimi dhe teksti i cituar nuk përfshihen.
compose-templates-name = Emri i shabllonit
# The name a template gets when none is typed.
compose-templates-untitled = Pa titull
compose-templates-replace = Zëvendësoje
compose-templates-do-save = Ruaje
compose-templates-replaces = Ka tashmë një shabllon me këtë emër. Të zëvendësohet?
# Under the name field until a name already used is typed.
compose-templates-replace-how = Për të zëvendësuar një shabllon ekzistues, jepni emrin e tij.
compose-templates-saved = U ruajt si shablloni “{ $name }”
compose-templates-empty = Shkruani diçka në mesazh për ta ruajtur si shabllon.
compose-templates-too-large = Shumë i madh për shabllon. Hiqni një figurë dhe riprovoni.
compose-templates-full = Mund të keni deri në { $n } shabllone. Fshini një te Preferencat › Shkrimi.
compose-templates-no-room = Nuk ka më vend për shabllone. Fshini një te Preferencat › Shkrimi.
compose-templates-taken = Një shabllon tjetër e ka këtë emër.
scam-reply-note = Ky mesazh u dërgua nga { $name } <{ $address }>, por përgjigjet shkojnë te { $reply }, një adresë së cilës nuk i keni shkruar kurrë.
scam-reply-warned = Emaili të cilit po i përgjigjeni mund të jetë mashtrim. Përgjigjja juaj do të shkonte te { $reply }, një adresë së cilës nuk i keni shkruar kurrë, jo te { $address }.
scam-reply-instead = Përgjigjju te { $address } në vend të saj
