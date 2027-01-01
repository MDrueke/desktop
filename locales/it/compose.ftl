# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Nuovo messaggio
compose-reply = Rispondi
compose-pill-draft = Bozza

# Fields
compose-from = Da
compose-from-tip = Invia da un altro indirizzo
compose-add-account = Aggiungi account
compose-to = A
compose-cc = Cc
compose-bcc = Ccn
compose-subject = Oggetto
compose-body-placeholder = Scrivi il tuo messaggio…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Cc Ccn
compose-add-cc-bcc = Aggiungi Cc e Ccn
compose-hide-cc-bcc = Nascondi Cc e Ccn
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = Mostra i campi degli indirizzi
compose-hide-addresses = Nascondi i campi degli indirizzi
compose-moving-attachments = Spostamento degli allegati…

# The formatting toolbar (tooltips).
compose-format-bold = Grassetto
compose-format-italic = Corsivo
compose-format-underline = Sottolineato
compose-format-link = Link
compose-format-bullets = Elenco puntato
compose-format-numbers = Elenco numerato
compose-format-quote = Citazione
compose-format-clear = Rimuovi formattazione

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Stacca
compose-dock = Sotto la conversazione
compose-open-window = Apri in una finestra a parte
compose-close = Chiudi
compose-back-into-window = Torna nella finestra

# Attachments
compose-attach = Allega
compose-attach-files = Allega file
compose-preview-file = Anteprima
compose-remove-file = Rimuovi
compose-files-fold = Mostra una riga
compose-files-unfold = Mostra tutti gli allegati
compose-no-folders = Non si possono allegare cartelle. Comprimile prima in uno zip.
compose-too-large = Gli allegati possono essere al massimo 25 MB in totale.
compose-paste-picture-failed = Impossibile incollare l’immagine.
compose-paste-file-failed = Impossibile leggere un file copiato.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Invio…
compose-status-saving = Salvataggio…
compose-status-saved = Salvato in Bozze
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = Salvato in locale
compose-status-sample = Modalità di esempio: non viene inviato nulla.
# The account it would be sent from is signed out.
compose-status-signed-out = Accedi di nuovo per inviare.
compose-status-drop = Trascina qui i file per allegarli.
compose-discard-draft = Elimina bozza
compose-send-later = Invia più tardi
compose-send-later-tip = Inviato da questo { -device } mentre Nimbra è aperto
compose-send = Invia

# Asked when a composer with something written is closed.
compose-save-title = Salvare questa bozza?
compose-save-detail = Tienila in Bozze per finirla più tardi, oppure elimina ciò che hai scritto.
compose-discard = Elimina
compose-cancel = Annulla
compose-save-draft = Salva bozza

# Notices and errors
compose-draft-discarded = Bozza eliminata
compose-draft-saved = Bozza salvata
compose-desk-busy = Prima completa il messaggio in quella finestra, poi rimetti qui questo.
compose-not-connected = Quell’account non è ancora connesso. Riprova tra un momento.
compose-sample-mode-drafts = Modalità di esempio: le bozze non vengono salvate.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = La bozza non è stata salvata: { $error }
compose-not-deleted = La bozza non è stata eliminata: { $error }
compose-from-not-changed = Il mittente non è stato cambiato: impossibile leggere gli allegati ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = «{ $subject }» richiede attenzione: { $error }
compose-still-saving = Quella bozza è ancora in salvataggio. Riprova tra un momento.
compose-draft-deleted-elsewhere = Questa bozza è stata eliminata da un altro dispositivo. Continua a scrivere per salvarla come nuova bozza.
compose-draft-gone-on-send = Non inviato: questa bozza è stata inviata o eliminata da un altro dispositivo. Invia di nuovo per mandarla come nuovo messaggio.
compose-sent-elsewhere = Questo messaggio è già stato inviato da un altro dispositivo. Continua a scrivere per salvare le modifiche come nuova bozza.
compose-forwarded-gone = Il messaggio inoltrato non è più sul server, quindi i suoi allegati sono stati rimossi. Invia il tuo messaggio senza allegati oppure inoltra di nuovo il messaggio da dove si trova ora.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Incolla o scrivi l’HTML della firma
compose-editor-signature-tip = Scegli una firma
compose-editor-quote-remove = Rimuovi citazione
compose-editor-signature-add = Aggiungi firma
compose-editor-signature-edited = Modificata
compose-editor-quote-tip = Mostra il messaggio citato
compose-editor-label = Messaggio
compose-editor-link-placeholder = Incolla o scrivi un link, poi premi Invio
compose-smime-sign = Firma con il tuo certificato
compose-smime-signed = Firmato con il tuo certificato
compose-smime-encrypt = Cifra
compose-smime-encrypted = Cifrato per i destinatari
compose-smime-no-certificate = Questo messaggio va firmato o cifrato, ma questo account non ha un certificato su questo { -device }. Disattiva entrambe le opzioni o importa il certificato in Impostazioni.
compose-smime-missing =
    { $count ->
        [one] Impossibile cifrare per { $addresses }: non c’è ancora un certificato per questo indirizzo. Un messaggio firmato da questo indirizzo ne porta uno.
       *[other] Impossibile cifrare per { $addresses }: non ci sono ancora certificati per questi indirizzi. Un messaggio firmato da ciascuno ne porta uno.
    }
compose-openpgp-sign = Firma con la tua chiave OpenPGP
compose-openpgp-signed = Firmato con la tua chiave OpenPGP
compose-openpgp-attach-key = Allega la mia chiave pubblica
compose-openpgp-key-attached = La tua chiave pubblica è allegata
compose-openpgp-key-not-attached = Impossibile allegare la tua chiave pubblica.
compose-openpgp-no-key = Questo messaggio va firmato o cifrato, ma questo account non ha una chiave OpenPGP su questo { -device }. Disattiva entrambe le opzioni o aggiungi una chiave in Impostazioni.
compose-openpgp-missing =
    { $count ->
        [one] Impossibile cifrare per { $addresses }: non c’è ancora una chiave OpenPGP per questo indirizzo.
       *[other] Impossibile cifrare per { $addresses }: non ci sono ancora chiavi OpenPGP per questi indirizzi.
    }
compose-openpgp-find =
    { $count ->
        [one] Trova la chiave
       *[other] Trova le chiavi
    }
compose-openpgp-finding =
    { $count ->
        [one] Ricerca della chiave…
       *[other] Ricerca delle chiavi…
    }
compose-openpgp-none-on-domain =
    { $count ->
        [one] Il suo dominio non pubblica una chiave. Puoi cercare su keys.openpgp.org, che così saprà di chi hai cercato la chiave.
       *[other] I loro domini non pubblicano chiavi. Puoi cercare su keys.openpgp.org, che così saprà di chi hai cercato le chiavi.
    }
compose-openpgp-none-on-server =
    { $count ->
        [one] Neanche keys.openpgp.org ha una chiave per questo indirizzo. Chiedi di inviarti la sua chiave, oppure disattiva Cifra.
       *[other] Neanche keys.openpgp.org ha chiavi per questi indirizzi. Chiedi di inviarti le loro chiavi, oppure disattiva Cifra.
    }
compose-openpgp-search-server = Cerca su keys.openpgp.org
compose-openpgp-search-failed = La ricerca non ha funzionato: { $error }
compose-openpgp-found = Chiavi trovate. Ora puoi inviarlo cifrato.
compose-format-undo = Annulla
compose-format-redo = Ripeti
compose-format-font = Carattere
compose-format-size = Dimensione
compose-format-strikethrough = Barrato
compose-format-color = Colore testo
compose-format-align = Allinea
compose-format-outdent = Riduci rientro
compose-format-indent = Aumenta rientro
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Larghezza fissa
compose-font-wide = Largo
compose-font-narrow = Stretto
compose-size-small = Piccolo
compose-size-normal = Normale
compose-size-large = Grande
compose-size-huge = Enorme
compose-color-background = Colore sfondo
compose-color-text = Colore testo
compose-color-default = Colore predefinito
compose-align-left = Allinea a sinistra
compose-align-center = Centra
compose-align-right = Allinea a destra
compose-editor-link-go = Vai al link:
compose-editor-link-change = Modifica
compose-editor-link-remove = Rimuovi
compose-image-small = Piccola
compose-image-fit = Adatta
compose-image-original = Dimensioni originali
compose-image-full = Larghezza piena
compose-image-beside = Accanto al testo
compose-image-inline = Nel testo
compose-image-alt = Testo alternativo
compose-image-alt-edit = Modifica testo alternativo
compose-image-alt-placeholder = Descrivi l’immagine per chi non può vederla
compose-image-remove = Rimuovi
compose-forgot-attachment = Hai scritto «{ $word }», ma non c’è nessun allegato. Volevi allegare dei file?
compose-forgot-subject = Questo messaggio non ha un oggetto.
compose-add-subject = Aggiungi un oggetto
compose-send-anyway = Invia comunque
compose-attachment-words = allegato, allegati, allegata, allego, in allegato, vedi allegato
compose-answer-reply = Rispondi
compose-answer-reply-all = Rispondi a tutti
compose-answer-forward = Inoltra
compose-answer-tip = Rispondi, rispondi a tutti o inoltra

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = Messaggio
compose-toolbar-a11y = Formattazione
compose-remove-recipient-a11y = Rimuovi { $address }
compose-attachments-a11y = Allegati
compose-suggestions-a11y = Suggerimenti
compose-signature-a11y = Firma
compose-quoted-a11y = Messaggio citato
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position } di { $count }
compose-suggestion-address-a11y = { $address }, { $position } di { $count }

compose-editor-quote-failed = Anteprima non disponibile. La citazione verrà inviata.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Modelli
compose-templates-search = Cerca modelli
compose-templates-none = Nessun modello salvato
compose-templates-none-yet = Ancora nessun modello. Creane uno con «Nuovo modello» in Impostazioni › Scrittura, o con «Salva come modello» mentre scrivi un messaggio.
compose-templates-save = Salva come modello…
compose-templates-manage = Gestisci modelli…
compose-templates-save-title = Salva come modello
compose-templates-save-detail = Salva l’oggetto e il messaggio. Destinatari, allegati, la tua firma e il testo citato non sono inclusi.
compose-templates-name = Nome del modello
# The name a template gets when none is typed.
compose-templates-untitled = Senza titolo
compose-templates-replace = Sostituisci
compose-templates-do-save = Salva
compose-templates-replaces = Esiste già un modello con questo nome. Sostituirlo?
# Under the name field until a name already used is typed.
compose-templates-replace-how = Per sostituire un modello esistente, inserisci il suo nome.
compose-templates-saved = Salvato come modello «{ $name }»
compose-templates-empty = Scrivi qualcosa nel messaggio per salvarlo come modello.
compose-templates-too-large = Troppo grande per un modello. Togli un’immagine e riprova.
compose-templates-full = Puoi avere al massimo { $n } modelli. Eliminane uno in Impostazioni › Scrittura.
compose-templates-no-room = Non c’è più spazio per i modelli. Eliminane uno in Impostazioni › Scrittura.
compose-templates-taken = Un altro modello ha già questo nome.
scam-reply-note = Questo messaggio è stato inviato da { $name } <{ $address }>, ma le risposte vanno a { $reply }, un indirizzo a cui non hai mai scritto.
scam-reply-warned = L’email a cui rispondi potrebbe essere una truffa. La tua risposta andrebbe a { $reply }, un indirizzo a cui non hai mai scritto, non a { $address }.
scam-reply-instead = Rispondi invece a { $address }
