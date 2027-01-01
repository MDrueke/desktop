# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Mesaj nou
compose-reply = Răspuns
compose-pill-draft = Ciornă

# Fields
compose-from = De la
compose-from-tip = Trimite de la altă adresă
compose-add-account = Adaugă un cont
compose-to = Către
compose-cc = Cc
compose-bcc = Bcc
compose-subject = Subiect
compose-body-placeholder = Scrieți mesajul…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Cc Bcc
compose-add-cc-bcc = Adaugă Cc și Bcc
compose-hide-cc-bcc = Ascunde Cc și Bcc
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = Afișează câmpurile de adrese
compose-hide-addresses = Ascunde câmpurile de adrese
compose-moving-attachments = Se mută atașamentele…

# The formatting toolbar (tooltips).
compose-format-bold = Aldin
compose-format-italic = Cursiv
compose-format-underline = Subliniat
compose-format-link = Link
compose-format-bullets = Listă cu marcatori
compose-format-numbers = Listă numerotată
compose-format-quote = Citat
compose-format-clear = Elimină formatarea

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Desprinde
compose-dock = Sub conversație
compose-open-window = Deschide în fereastră proprie
compose-close = Închide
compose-back-into-window = Înapoi în fereastră

# Attachments
compose-attach = Atașează
compose-attach-files = Atașează fișiere
compose-preview-file = Previzualizează
compose-remove-file = Elimină
compose-files-fold = Afișează un singur rând
compose-files-unfold = Afișează toate atașamentele
compose-no-folders = Dosarele nu pot fi atașate. Arhivați-le mai întâi ca ZIP.
compose-too-large = Atașamentele pot avea în total 25 MB.
compose-paste-picture-failed = Imaginea nu a putut fi lipită.
compose-paste-file-failed = Un fișier copiat nu a putut fi citit.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Se trimite…
compose-status-saving = Se salvează…
compose-status-saved = Salvat în Ciorne
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = Salvat local
compose-status-sample = Mod demonstrativ: nu se trimite nimic.
# The account it would be sent from is signed out.
compose-status-signed-out = Conectați-vă din nou pentru a trimite.
compose-status-drop = Plasați fișierele aici pentru a le atașa.
compose-discard-draft = Renunță la ciornă
compose-send-later = Trimite mai târziu
compose-send-later-tip = Trimis de pe acest { -device } cât timp Nimbra rulează
compose-send = Trimite

# Asked when a composer with something written is closed.
compose-save-title = Salvați această ciornă?
compose-save-detail = Păstrați-o în Ciorne pentru mai târziu sau renunțați la ce ați scris.
compose-discard = Renunță
compose-cancel = Anulează
compose-save-draft = Salvează ciorna

# Notices and errors
compose-draft-discarded = Ciornă eliminată
compose-draft-saved = Ciornă salvată
compose-desk-busy = Terminați mai întâi mesajul din acea fereastră, apoi readuceți-l pe acesta.
compose-not-connected = Contul nu este încă conectat. Încercați din nou peste câteva momente.
compose-sample-mode-drafts = Mod demonstrativ: ciornele nu sunt salvate.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Ciorna nu a fost salvată: { $error }
compose-not-deleted = Ciorna nu a fost ștearsă: { $error }
compose-from-not-changed = Câmpul De la nu a fost schimbat: atașamentele nu au putut fi citite ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = „{ $subject }” necesită atenție: { $error }
compose-still-saving = Ciorna încă se salvează. Încercați din nou peste câteva momente.
compose-draft-deleted-elsewhere = Ciorna a fost ștearsă de pe alt dispozitiv. Continuați să scrieți pentru a o salva ca ciornă nouă.
compose-draft-gone-on-send = Netrimis: ciorna a fost trimisă sau ștearsă de pe alt dispozitiv. Trimiteți din nou pentru a o trimite ca mesaj nou.
compose-sent-elsewhere = Mesajul a fost deja trimis de pe alt dispozitiv. Continuați să scrieți pentru a salva modificările ca ciornă nouă.
compose-forwarded-gone = Mesajul redirecționat nu mai este pe server, așa că atașamentele lui au fost eliminate. Trimiteți mesajul fără ele sau redirecționați din nou mesajul din locul în care se află acum.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Lipiți sau scrieți codul HTML al semnăturii
compose-editor-signature-tip = Alegeți o semnătură
compose-editor-quote-remove = Elimină citatul
compose-editor-signature-add = Adaugă semnătura
compose-editor-signature-edited = Editată
compose-editor-quote-tip = Afișează mesajul citat
compose-editor-label = Mesaj
compose-editor-link-placeholder = Lipiți sau scrieți un link, apoi apăsați Enter
compose-smime-sign = Semnează cu certificatul dvs.
compose-smime-signed = Semnat cu certificatul dvs.
compose-smime-encrypt = Criptează
compose-smime-encrypted = Criptat pentru destinatari
compose-smime-no-certificate = Acest mesaj trebuie semnat sau criptat, dar contul nu are niciun certificat pe acest { -device }. Dezactivați ambele opțiuni sau importați certificatul în Setări.
compose-smime-missing =
    { $count ->
        [one] Nu se poate cripta pentru { $addresses }: încă nu există un certificat pentru această adresă. Un mesaj semnat de la ea aduce unul.
        [few] Nu se poate cripta pentru { $addresses }: încă nu există certificate pentru aceste adrese. Un mesaj semnat de la fiecare aduce unul.
       *[other] Nu se poate cripta pentru { $addresses }: încă nu există certificate pentru aceste adrese. Un mesaj semnat de la fiecare aduce unul.
    }
compose-openpgp-sign = Semnează cu cheia dvs. OpenPGP
compose-openpgp-signed = Semnat cu cheia dvs. OpenPGP
compose-openpgp-attach-key = Atașează cheia mea publică
compose-openpgp-key-attached = Cheia dvs. publică este atașată
compose-openpgp-key-not-attached = Cheia dvs. publică nu a putut fi atașată.
compose-openpgp-no-key = Acest mesaj trebuie semnat sau criptat, dar contul nu are nicio cheie OpenPGP pe acest { -device }. Dezactivați ambele opțiuni sau adăugați o cheie în Setări.
compose-openpgp-missing =
    { $count ->
        [one] Nu se poate cripta pentru { $addresses }: încă nu există o cheie OpenPGP pentru această adresă.
        [few] Nu se poate cripta pentru { $addresses }: încă nu există chei OpenPGP pentru aceste adrese.
       *[other] Nu se poate cripta pentru { $addresses }: încă nu există chei OpenPGP pentru aceste adrese.
    }
compose-openpgp-find =
    { $count ->
        [one] Găsește cheia
        [few] Găsește cheile
       *[other] Găsește cheile
    }
compose-openpgp-finding =
    { $count ->
        [one] Se caută cheia…
        [few] Se caută cheile…
       *[other] Se caută cheile…
    }
compose-openpgp-none-on-domain =
    { $count ->
        [one] Domeniul acestei adrese nu publică o cheie. Puteți căuta pe keys.openpgp.org, care va afla astfel a cui cheie ați căutat.
        [few] Domeniile acestor adrese nu publică chei. Puteți căuta pe keys.openpgp.org, care va afla astfel ale cui chei ați căutat.
       *[other] Domeniile acestor adrese nu publică chei. Puteți căuta pe keys.openpgp.org, care va afla astfel ale cui chei ați căutat.
    }
compose-openpgp-none-on-server =
    { $count ->
        [one] Nici keys.openpgp.org nu are o cheie pentru această adresă. Cereți-i destinatarului să vă trimită cheia sau dezactivați Criptează.
        [few] Nici keys.openpgp.org nu are chei pentru aceste adrese. Cereți-le destinatarilor să vă trimită cheile sau dezactivați Criptează.
       *[other] Nici keys.openpgp.org nu are chei pentru aceste adrese. Cereți-le destinatarilor să vă trimită cheile sau dezactivați Criptează.
    }
compose-openpgp-search-server = Caută pe keys.openpgp.org
compose-openpgp-search-failed = Căutarea nu a reușit: { $error }
compose-openpgp-found = Cheile au fost găsite. Acum puteți trimite mesajul criptat.
compose-format-undo = Anulează
compose-format-redo = Refă
compose-format-font = Font
compose-format-size = Dimensiune
compose-format-strikethrough = Tăiat
compose-format-color = Culoarea textului
compose-format-align = Aliniere
compose-format-outdent = Micșorează indentarea
compose-format-indent = Mărește indentarea
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Lățime fixă
compose-font-wide = Lat
compose-font-narrow = Îngust
compose-size-small = Mic
compose-size-normal = Normal
compose-size-large = Mare
compose-size-huge = Uriaș
compose-color-background = Culoarea fundalului
compose-color-text = Culoarea textului
compose-color-default = Culoare implicită
compose-align-left = Aliniază la stânga
compose-align-center = Centrat
compose-align-right = Aliniază la dreapta
compose-editor-link-go = Mergi la link:
compose-editor-link-change = Modifică
compose-editor-link-remove = Elimină
compose-image-small = Mică
compose-image-fit = Potrivire optimă
compose-image-original = Dimensiune originală
compose-image-full = Lățime completă
compose-image-beside = Lângă text
compose-image-inline = În text
compose-image-alt = Text alternativ
compose-image-alt-edit = Editează textul alternativ
compose-image-alt-placeholder = Descrieți imaginea pentru cei care nu o pot vedea
compose-image-remove = Elimină
compose-forgot-attachment = Ați scris „{ $word }”, dar nu este nimic atașat. Doreați să atașați fișiere?
compose-forgot-subject = Acest mesaj nu are subiect.
compose-add-subject = Adăugați un subiect
compose-send-anyway = Trimite oricum
compose-attachment-words = atașat, atașată, atașez, atașament, atașamentul, în atașament
compose-answer-reply = Răspunde
compose-answer-reply-all = Răspunde tuturor
compose-answer-forward = Redirecționează
compose-answer-tip = Răspunde, răspunde tuturor sau redirecționează

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = Mesaj
compose-toolbar-a11y = Formatare
compose-remove-recipient-a11y = Elimină { $address }
compose-attachments-a11y = Atașamente
compose-suggestions-a11y = Sugestii
compose-signature-a11y = Semnătură
compose-quoted-a11y = Mesaj citat
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position } din { $count }
compose-suggestion-address-a11y = { $address }, { $position } din { $count }

compose-editor-quote-failed = Previzualizare indisponibilă. Citatul va fi trimis.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Șabloane
compose-templates-search = Căutați șabloane
compose-templates-none = Niciun șablon salvat
compose-templates-none-yet = Niciun șablon deocamdată. Creați unul cu „Șablon nou” din Setări › Compunere sau cu „Salvați ca șablon” când scrieți un mesaj.
compose-templates-save = Salvați ca șablon…
compose-templates-manage = Gestionați șabloanele…
compose-templates-save-title = Salvați ca șablon
compose-templates-save-detail = Salvează subiectul și mesajul. Destinatarii, atașamentele, semnătura și textul citat nu sunt incluse.
compose-templates-name = Numele șablonului
# The name a template gets when none is typed.
compose-templates-untitled = Fără titlu
compose-templates-replace = Înlocuiți
compose-templates-do-save = Salvați
compose-templates-replaces = Există deja un șablon cu acest nume. Îl înlocuiți?
# Under the name field until a name already used is typed.
compose-templates-replace-how = Pentru a înlocui un șablon existent, introduceți numele lui.
compose-templates-saved = Salvat ca șablonul „{ $name }”
compose-templates-empty = Scrieți ceva în mesaj ca să-l salvați ca șablon.
compose-templates-too-large = Prea mare pentru un șablon. Scoateți o imagine și încercați din nou.
compose-templates-full = Puteți avea cel mult { $n } șabloane. Ștergeți unul din Setări › Compunere.
compose-templates-no-room = Nu mai este loc pentru șabloane. Ștergeți unul din Setări › Compunere.
compose-templates-taken = Alt șablon are deja acest nume.
scam-reply-note = Acest mesaj a fost trimis de { $name } <{ $address }>, dar răspunsurile ajung la { $reply }, o adresă la care nu ați scris niciodată.
scam-reply-warned = E-mailul la care răspundeți poate fi o înșelătorie. Răspunsul ar ajunge la { $reply }, o adresă la care nu ați scris niciodată, nu la { $address }.
scam-reply-instead = Răspunde în schimb la { $address }
