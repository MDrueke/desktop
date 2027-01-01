# Settings › General

settings-language = Lingua
settings-language-detail = Menu, impostazioni e avvisi. Sistema usa la lingua impostata sul tuo { -device }.
settings-language-system = Sistema

# The sections, in the sidebar and as each page's title.
settings-tab-general = Generali
settings-tab-accounts = Account
settings-tab-appearance = Aspetto
settings-tab-reading = Lettura
settings-tab-composing = Scrittura
settings-tab-notifications = Notifiche
settings-tab-privacy = Privacy e sicurezza
settings-tab-assistants = Assistenti MCP
settings-tab-filters = Filtri
settings-tab-shortcuts = Scorciatoie
settings-tab-about = Info
settings-tab-diagnostics = Diagnostica
settings-sections-a11y = Sezioni delle impostazioni

settings-cancel = Annulla

# Placeholders of Settings' fields: a new signature's name, the name mail goes out with
# (a sample person's name), an added address's name, and the search fields.
settings-signature-name-placeholder = Senza titolo
settings-address-name-placeholder = Mario Rossi
settings-template-recipients-placeholder = nome@example.com
settings-always-bcc-placeholder = archivio@example.com
settings-alias-name-placeholder = Nome
settings-search = Cerca impostazioni
settings-shortcuts-search = Cerca scorciatoie

# Settings search results.
settings-search-empty = Nessuna impostazione corrispondente

# Settings › Diagnostics

settings-diagnostics-detail = Un report sullo stato di Nimbra, utile per risolvere un problema come un account che non finisce di caricarsi. Viene creato su questo computer e non va da nessuna parte finché non lo invii o lo copi. Indirizzi, password e accessi sono nascosti, e non contiene nulla della tua posta.
settings-diagnostics-making = Creazione del report…
settings-diagnostics-email = Invia email al supporto
# { $address } is support's email address.
settings-diagnostics-emailed = Nella finestra principale è aperto un messaggio a { $address }, con il report allegato. Aggiungi cosa è successo, poi invialo.
settings-diagnostics-copy = Copia
settings-diagnostics-copied = Copiato. Incollalo in un messaggio a { $address } o in una segnalazione su GitHub.
settings-diagnostics-log = Mostra file di log
settings-diagnostics-refresh = Aggiorna
# The page's explanation, and under it, beside a lock, what is never in the report
# (settings-diagnostics-detail, in two).
settings-diagnostics-intro = Un report sullo stato di Nimbra, utile per risolvere un problema come un account che non finisce di caricarsi. Viene creato su questo computer e non va da nessuna parte finché non lo invii o lo copi.
settings-diagnostics-private = Indirizzi, password e accessi sono nascosti, e non contiene nulla della tua posta.
# The summary card: when the report was made, and the mailbox shown with its state.
settings-diagnostics-made = Report creato
settings-diagnostics-mailbox = Casella mostrata
settings-diagnostics-state-sample = Posta di esempio
settings-diagnostics-state-signed-out = Disconnesso
settings-diagnostics-state-signing-in = Accesso in corso
settings-diagnostics-state-loading = Caricamento
settings-diagnostics-state-loaded = Caricata
settings-diagnostics-state-failed = Non riuscito
# Under the mailbox's state while the first load waits on a server. { $n } is the count,
# for the plural; { $count } is the same count as shown.
settings-diagnostics-busy =
    { $n ->
        [one] In attesa del server, 1 tentativo
       *[other] In attesa del server, { $count } tentativi
    }
# The Accounts card: each account by its kind, "Shown" on the one shown, and how far its
# mail has come down to this computer.
settings-diagnostics-no-accounts = Ancora nessun account
settings-diagnostics-shown = Mostrato
settings-diagnostics-all-kept = Tutto salvato
settings-diagnostics-downloading = Download in corso
settings-diagnostics-paused = In pausa
settings-diagnostics-stopped = Interrotto
settings-diagnostics-not-started = Non iniziato
# { $count } is the number of conversations kept, as shown ("2,841").
settings-diagnostics-conversations =
    { $n ->
        [one] { $count } conversazione
       *[other] { $count } conversazioni
    }
# After the conversations: { $month } is the oldest month kept ("December 2025").
settings-diagnostics-back-to = fino a { $month }
# In amber under an account. { $why } is why its download last stopped.
settings-diagnostics-error = Ultimo errore: { $why }
# Then what waits to go out, its parts after it ("Waiting to go out · 3 changes").
settings-diagnostics-waiting = In attesa di invio
settings-diagnostics-changes =
    { $n ->
        [one] { $count } modifica
       *[other] { $count } modifiche
    }
settings-diagnostics-stuck =
    { $n ->
        [one] Interrotto una volta
       *[other] Interrotto { $count } volte di seguito
    }
# { $said } is what the app's log said of the last try, as it was written.
settings-diagnostics-last-try = Ultimo tentativo: { $said }
# The log's last lines, folded under its title with how many there are.
settings-diagnostics-log-title = Log
settings-diagnostics-lines =
    { $n ->
        [one] { $count } riga
       *[other] { $count } righe
    }
settings-diagnostics-no-log = Su questo sistema non c’è un log.
settings-diagnostics-log-empty = Il log è vuoto.
# In the log's title: each line wrapped, rather than on one line scrolling sideways.
settings-diagnostics-wrap = A capo automatico
# Clear log, in the log's title, and the question it asks first.
settings-diagnostics-clear = Cancella log
settings-diagnostics-clear-title = Cancellare il log?
settings-diagnostics-clear-detail = Il log di Nimbra su questo computer viene svuotato e le nuove righe partono da adesso. L’operazione non si può annullare.
settings-diagnostics-clear-confirm = Cancella
settings-diagnostics-clear-failed = Non è stato possibile cancellare il log.

settings-screener = Gatekeeper
settings-screener-what = Il primo messaggio di chi non conosci aspetta in Gatekeeper finché non lo accetti o lo blocchi. Non compare nella Posta in arrivo e non invia notifiche. Le altre app di posta continuano a mostrarlo.

# Settings › Privacy & Security › Blocked senders

settings-blocked = Mittenti bloccati
settings-blocked-what = La loro posta va direttamente nell’etichetta Bloccati, segnata come letta, senza notifiche.
settings-blocked-how = Per bloccare qualcuno, apri un suo messaggio e scegli Blocca nel menu ⋯ di quel messaggio.
settings-blocked-none = Nessuno è bloccato
settings-blocked-unblock = Sblocca
# Beside "Blocked senders" when no one is blocked (else the number).
settings-blocked-count-none = Nessuno

# A notice when the system refused to make Nimbra the default mail app.
settings-mail-app-not-made =
    { $os ->
        [macos] macOS non ha impostato Nimbra come app di posta predefinita. Riprova tra un momento.
        [windows] Windows non ha impostato Nimbra come app di posta predefinita. Riprova tra un momento.
       *[linux] Il sistema non ha impostato Nimbra come app di posta predefinita. Riprova tra un momento.
    }

# The dialog before removing an account.
settings-sign-out = Esci
# { $email } is the account's address.
settings-sign-out-title = Uscire da { $email }?
settings-sign-out-detail = Nimbra esce dall’account ed elimina la sua posta e le tue note da questo { -device }. La posta sul server e gli altri account restano come sono.
# Under it, when the account still has something waiting; { $n } is how many.
settings-sign-out-unsent =
    { $n ->
        [one] { $n } messaggio non è ancora stato inviato. Uscendo viene eliminato.
       *[other] { $n } messaggi non sono ancora stati inviati. Uscendo vengono eliminati.
    }
settings-sign-out-changes =
    { $n ->
        [one] { $n } modifica non è ancora arrivata al server. Uscendo va persa.
       *[other] { $n } modifiche non sono ancora arrivate al server. Uscendo vanno perse.
    }
settings-sign-out-scheduled =
    { $n ->
        [one] { $n } messaggio programmato non verrà inviato. Resta in Bozze.
       *[other] { $n } messaggi programmati non verranno inviati. Restano in Bozze.
    }
# The switch beside each account in Settings › Accounts: off, Nimbra stops checking the
# account and leaves it out of the main window, keeping its sign-in and mail.
settings-account-turn-off = Disattiva account
settings-account-turn-on = Attiva account
# The switch's tip when the account is the only one on.
settings-account-last-on = Almeno un account resta attivo

# Settings › General

settings-login = Apri Nimbra al login
settings-check-every = Controlla nuova posta
# The choices of how often to check: "10 s", "1 min".
settings-seconds = { $n } s
settings-minutes = { $n } min
settings-save-to = Salva allegati in
settings-save-downloads = Download
# The choice that picks a folder (before one is picked).
settings-save-other = Altra…
settings-save-ask = Chiedi ogni volta
# The button of the system's folder picker.
settings-save-choose = Scegli
# { $folder } is the folder's name.
settings-save-ask-detail = Chiede per ogni file, partendo da { $folder }.
# Nimbra's icon in the tray (the menu bar on a Mac), and closing the window leaving it running.
settings-tray =
    { $os ->
        [macos] Mostra Nimbra nella barra dei menu
       *[other] Tieni Nimbra nell’area di notifica
    }
settings-tray-detail =
    { $os ->
        [macos] Apri Nimbra, controlla la posta o esci dalla sua icona nella barra dei menu.
       *[other] Chiudendo la finestra, Nimbra resta attivo nell’area di notifica, controlla la posta e ti avvisa. Per uscire, usa il menu della sua icona.
    }
# Linux, on a desktop with no tray (GNOME without an extension): in place of the two above.
settings-tray-none = Tieni Nimbra attivo in background
settings-tray-none-detail = Chiudendo la finestra, Nimbra resta attivo, controlla la posta e ti avvisa. Apri di nuovo Nimbra per far tornare la finestra, o premi { -mod }Q al suo interno per uscire.
settings-auto-update = Aggiorna automaticamente
# What the update check does: where it looks differs (the Mac's feed is on nimbra.me,
# Windows' on Nimbra's GitHub releases, Linux's package source).
settings-auto-update-detail =
    { $os ->
        [macos] Ogni poche ore cerca una nuova versione su nimbra.me, la scarica in background e ti chiede di riavviare. La verifica non invia altro che la richiesta.
        [windows] Ogni poche ore cerca una nuova versione tra le release di Nimbra su GitHub, la scarica in background e ti chiede di riavviare. La verifica non invia altro che la richiesta.
       *[linux] Ogni poche ore cerca una nuova versione su nimbra.me e te la propone. Il sistema la installa dalla sorgente dei pacchetti di Nimbra, poi riavvii. La verifica non invia altro che la richiesta.
    }
settings-auto-update-detail-github = Ogni poche ore cerca una nuova versione tra le release di Nimbra su GitHub, la scarica in background e ti chiede di riavviare. La verifica non invia altro che la richiesta.
settings-mail-app = App di posta predefinita
settings-mail-app-make-default = Imposta come predefinita
settings-mail-app-windows = Apre le Impostazioni di Windows, dove scegli Nimbra per l’email.

# Settings › Accounts

settings-account-add = Aggiungi account
settings-no-account = Ancora nessun account
settings-drag-to-reorder = Trascina per riordinare
# Tooltips of an account's photo.
settings-account-choose-picture = Scegli un’immagine
settings-account-remove-picture = Rimuovi immagine
settings-account-sign-in-again = Accedi di nuovo
settings-account-sign-in-again-tip = Accedi con una nuova password o chiave API
# A Fastmail account's button, for a new API token.
settings-account-new-token = Nuovo token
settings-account-new-token-tip = Accedi con un nuovo token API
settings-account-photo-sign-in-tip = Per mostrare la tua foto Microsoft
settings-account-photo-microsoft = Mostra la tua foto Microsoft
settings-account-photo-microsoft-detail = Fai clic su Accedi di nuovo qui sopra perché Microsoft la condivida. Nel frattempo puoi scegliere un’immagine tua.
settings-account-photo-google = Mostra la tua foto Google
settings-account-photo-google-detail = Consenti una volta il profilo di base nel browser, con questo stesso account.
settings-account-photo-allow = Consenti
settings-account-photo-letter = Una lettera invece della tua foto?
settings-account-photo-letter-detail = Google dà questa immagine a ogni app. La tua richiede la People API attiva nel progetto Google Cloud di Nimbra.
settings-account-photo-check-again = Controlla di nuovo
settings-account-photo-none = Google non ha una foto per questo account
settings-account-photo-none-detail = Se ne hai impostata una, l’amministratore di Workspace potrebbe nasconderla alle app.

# Settings › Appearance

settings-theme = Tema
settings-theme-system = Sistema
settings-theme-light = Chiaro
settings-theme-dark = Scuro
settings-colors = Colori
# The sets of colours' names.
settings-colors-nimbra = Nimbra
settings-colors-mono = Mono
settings-colors-one = One
settings-colors-nord = Nord
settings-colors-jetbrains = JetBrains
settings-colors-meridian = Meridian
settings-colors-catppuccin = Catppuccin
settings-colors-tokyonight = Tokyo Night
settings-colors-gruvbox = Gruvbox
settings-colors-rosepine = Rosé Pine
settings-colors-custom = Personalizzati
settings-theme-json = Tema in JSON
settings-theme-json-detail = Copia questi colori per condividerli, o incolla un tema condiviso da altri.
settings-theme-json-copied = Copiato. Incollalo dove vuoi per condividerlo.
settings-theme-json-pasted = Il tema incollato è ora nei tuoi colori personalizzati
settings-theme-json-pasted-name = “{ $name }” è ora nei tuoi colori personalizzati
settings-theme-json-none = Negli appunti non c’è nessun tema. Copia il suo JSON, poi incollalo qui.
settings-theme-json-bad-color = { $field } è “{ $value }”, non un colore come #6e5cf6
settings-community-themes = Temi della community
settings-community-themes-detail = Una galleria nel browser: copia lì un tema, poi incollalo qui.
settings-community-themes-open = Sfoglia
settings-custom-start = Parti da
settings-custom-start-detail = Copia i colori chiari e scuri di un set, da modificare poi
settings-custom-start-pick = Scegli…
settings-custom-editing = Modifica
settings-custom-editing-detail = I temi chiaro e scuro hanno ciascuno i propri colori
settings-custom-background = Sfondo
settings-custom-text = Testo
settings-custom-sidebar = Barra laterale
settings-custom-sidebar-text = Testo della barra laterale
settings-custom-icons = Icone della barra laterale
settings-custom-icons-detail = Cartelle ed etichette ciascuna nel proprio colore, o tutte nel colore del testo della barra laterale
settings-custom-icons-color = Multicolore
settings-custom-icons-plain = Un colore
settings-custom-accent = Accento
settings-custom-gradient-end = Fine del gradiente
settings-custom-alert = Eliminazione e avvisi
settings-custom-star = Stelle e promemoria
settings-custom-done = Fatto
settings-custom-hex-detail = Un colore hex, o uno di questi
settings-custom-low-contrast = Parte del testo potrebbe essere difficile da leggere sul suo sfondo
settings-custom-send = Invia
settings-interface-size = Dimensione interfaccia
settings-interface-size-detail = Tutto nelle finestre di Nimbra ({ -alt }{ -mod }+ e { -alt }{ -mod }−)
settings-follow-text-size = Segui la dimensione del testo del sistema
settings-follow-text-size-detail = La dimensione dell’interfaccia cresce con la dimensione del testo scelta nelle impostazioni di accessibilità del sistema
settings-text-size = Dimensione testo email
# { $size } is the size's name, in lowercase ("default").
settings-text-size-detail = Il testo delle tue email: { $size } ({ -mod }+ e { -mod }−)
settings-contrast = Contrasto
settings-contrast-detail = Aumentato disegna testo e bordi più marcati. Sistema segue le impostazioni di accessibilità del sistema.
settings-contrast-system = Sistema
settings-contrast-increased = Aumentato
settings-scrollbars = Mostra barre di scorrimento
settings-scrollbars-detail = Una barra accanto a ogni elenco ed email che scorre, per vedere dove sei e trascinarla.
settings-app-icon = Icona app
settings-inbox-type = Tipo di Posta in arrivo
settings-inbox-categories-off = No
settings-inbox-categories-categories = Categorie
settings-inbox-categories-important-other = Importanti e altro
settings-inbox-default = Predefinito
settings-inbox-starred-first = Prima gli Speciali
settings-reading-pane = Riquadro di lettura
settings-pane-right = A destra dell’elenco
settings-pane-below = Sotto l’elenco
settings-pane-no-split = Nessuna divisione
settings-density = Densità
settings-density-default = Predefinita
settings-density-comfortable = Ariosa
settings-density-compact = Compatta
settings-separation = Tra i messaggi
settings-separation-none = Niente
settings-separation-lines = Linee
settings-separation-stripes = Strisce
settings-subject-own-line = Oggetto su una riga a sé
settings-subject-own-line-detail = Nell’elenco dei messaggi, l’inizio dell’email va sotto l’oggetto.
settings-two-line-preview = Anteprima su due righe
settings-two-line-preview-detail = Sotto l’oggetto, l’inizio dell’email occupa due righe, nell’altezza di una.
settings-unread-stand-out = Metti in risalto la posta non letta
settings-unread-stand-out-detail = Posta non letta in grassetto, quella letta più discreta.
settings-account-colors = Colori degli account
settings-account-colors-detail = In un elenco di più account, come Tutta la posta in arrivo, una sottile barra a sinistra di ogni email mostra il colore del suo account. Un anello dello stesso colore circonda la foto dell’account nella barra laterale: fai clic destro sull’account per cambiarne il colore.
settings-inbox-zero = Inbox zero
# What Inbox Zero shows: the sun or the moon as the clock puts them, or the old big headline.
settings-inbox-zero-daylight = Sole e luna
settings-inbox-zero-classic = Classico
settings-row-buttons = Pulsanti su una conversazione, fino a quattro
settings-worded-buttons = Testo sui pulsanti della barra degli strumenti
settings-worded-buttons-detail = Dove c’è spazio, con Rispondi, Rispondi a tutti e Inoltra tra loro.
settings-column-titles = Titoli delle colonne
settings-column-titles-detail = Da, Oggetto e Ricevuto sopra l’elenco.
settings-checkboxes = Mostra sempre le caselle di selezione
settings-checkboxes-detail = Al posto delle immagini dei mittenti, non solo sotto il puntatore.
settings-mailbox-names = Nomi delle caselle
settings-mailbox-names-detail = Come si chiamano Inviati, Fatti, Spam e Cestino. Sul server non cambia nulla.
# The mark on an email to come back to: a star, or a flag as in Apple Mail and Outlook.
settings-mark = Stella o bandierina
settings-mark-detail = Come appare un’email che segni per tornarci. Nelle altre app di posta sono lo stesso segno.
settings-mark-star = Stella
settings-mark-flag = Bandierina
settings-row-button-done = Segna come fatto
settings-row-button-snooze = Posticipa
settings-row-button-remind = Ricordamelo se non c’è risposta
settings-row-button-read = Segna come letto o da leggere
settings-row-button-star = Aggiungi a Speciali
settings-row-button-trash = Sposta nel cestino
settings-row-button-spam = Segnala come spam
settings-newest-first = Prima il messaggio più recente
settings-newest-first-detail = Le conversazioni si aprono con l’ultimo messaggio in alto.
settings-conversations = Raggruppa i messaggi in conversazioni
settings-conversations-detail = Le risposte stanno insieme in una riga. Disattivato, l’elenco mostra ogni email a sé.
settings-group-by-sender = Raggruppa le email per mittente
settings-group-by-sender-detail = Le conversazioni con una sola persona o un solo servizio condividono una riga.
# Settings › Appearance: layouts to start from. { $preset } is one's name: Nimbra, Gmail,
# Apple Mail or Outlook.
settings-presets = Preimpostazioni
settings-presets-detail = Un layout da cui partire. Imposta il riquadro di lettura, l’elenco, la barra degli strumenti e i nomi delle caselle, e anche le conversazioni, l’ordine dei messaggi e dove si apre un nuovo messaggio. Poi puoi cambiare ogni cosa.
settings-presets-changed =
    { $n ->
        [one] Un’impostazione modificata rispetto a { $preset }
       *[other] { $n } impostazioni modificate rispetto a { $preset }
    }
# The dialog before a preset replaces settings changed by hand.
settings-presets-title = Usare la preimpostazione { $preset }?
settings-presets-confirm = Usa { $preset }
settings-presets-asks =
    { $n ->
        [one] Sostituisce l’unica impostazione di layout che hai modificato.
       *[other] Sostituisce le { $n } impostazioni di layout che hai modificato.
    }
settings-deduplicate-mail = Combina email duplicate
settings-deduplicate-mail-detail = Quando la stessa email arriva in più account, Tutta la posta in arrivo la mostra in una sola riga e ricevi una sola notifica. Quello che fai vale per tutte le copie.
settings-pictures = Immagini del profilo

# The mail text size's names, in Settings and over each message.
settings-text-size-small = Piccola
settings-text-size-default = Predefinita
settings-text-size-medium = Media
settings-text-size-large = Grande
settings-text-size-extra-large = Molto grande
settings-text-size-huge = Enorme
settings-text-size-largest = Massima
# The popover's line and a notice: { $size } is the size's name ("Large text size").
settings-text-size-named = Dimensione testo: { $size }
settings-text-size-back-to-default = Torna a Predefinita

# The app icons' names (Settings › Appearance › App Icon).
settings-app-icon-nimbra = Automatico
settings-app-icon-nimbra-light = Nimbra chiaro
settings-app-icon-nimbra-dark = Nimbra scuro
settings-app-icon-daybreak = Alba
settings-app-icon-borealis = Boreale
settings-app-icon-ember = Brace
settings-app-icon-tide = Marea
settings-app-icon-graphite = Grafite
settings-app-icon-paper = Carta
settings-app-icon-full-moon = Luna piena
settings-app-icon-synthwave = Synthwave
settings-app-icon-sakura = Sakura
settings-app-icon-spectrum = Spettro
settings-app-icon-luxe = Lusso
settings-app-icon-blue-moon = Luna blu
settings-app-icon-lunar-tide = Marea lunare
settings-app-icon-starlight = Luce delle stelle
settings-app-icon-detail = Mostrata { $os ->
        [macos] nel Dock
        [windows] nella barra delle applicazioni
       *[linux] nel dock
    }, anche quando Nimbra è chiuso.

# Settings › Privacy & Security › Contacts and Profile Pictures

settings-contacts = Contatti
settings-apple-contacts = Contatti di Apple
# The buttons under what went wrong with Apple Contacts.
settings-contacts-try-again = Riprova
settings-contacts-allow = Consenti accesso
settings-contacts-open-settings = Apri Impostazioni di Sistema
settings-encrypted-dns = DNS crittografato
settings-encrypted-dns-detail = Le ricerche delle immagini vanno a 1.1.1.1 tramite HTTPS.

# Settings › Reading

settings-mark-read = Segna come letto
settings-mark-read-opened = All’apertura
settings-mark-read-after =
    { $n ->
        [one] Dopo { $n } secondo
       *[other] Dopo { $n } secondi
    }
settings-mark-read-manually = Manualmente
settings-keep-read = Mantieni in Da leggere la posta letta
settings-keep-read-detail = Una conversazione che apri in Da leggere resta lì finché non esci dall’elenco e ci torni.
settings-space-next-unread = Spazio apre il prossimo non letto
settings-space-next-unread-detail = Alla fine di un messaggio, Spazio passa alla prossima conversazione non letta.
# Where in the message list a message lands: top, middle or bottom.
settings-landing = Posizione del messaggio successivo
settings-landing-detail = Quando ↓ o J passa a un messaggio non del tutto visibile.
settings-landing-top = In alto
settings-landing-middle = Al centro
settings-landing-bottom = In basso
settings-attachments = Mostra allegati
settings-attachments-below = Sotto il messaggio
settings-attachments-above = Sopra il messaggio
settings-file-pictures = Mostra miniature degli allegati
settings-file-pictures-detail = Immagini, scaricate quando apri un messaggio con allegati fino a 5 MB in tutto. Mai in Spam.
settings-file-pictures-detail-pdf = Immagini e PDF, scaricati quando apri un messaggio con allegati fino a 5 MB in tutto. Mai in Spam.
settings-original = Mostra formattazione originale
settings-original-detail = Premi ⇧V per cambiare un singolo messaggio.
settings-renderer = Motore delle email
settings-renderer-detail = Blitz disegna le email in Nimbra stesso, in Rust. È nuovo: alcune email potrebbero apparire sbagliate.
settings-renderer-no-webkit = WebKit non può funzionare su questo computer, quindi è Blitz a disegnare le email.
settings-editor = Editor dei messaggi
settings-editor-detail = L’editor di Nimbra è nuovo. Vale per i messaggi aperti da ora in poi; quello che non può conservare per intero si apre in quello di WebKit.
settings-editor-no-webkit = WebKit non può funzionare su questo computer, quindi i messaggi si scrivono nell’editor di Nimbra.
settings-editor-forced = NIMBRA_EDITOR impone l’editor { $editor } per questa esecuzione; la scelta fatta qui vale dal prossimo avvio senza quella variabile.
settings-renderer-forced = NIMBRA_HTML affida a { $engine } il disegno delle email per questa esecuzione; la scelta fatta qui vale dal prossimo avvio senza quella variabile.
settings-images = Carica immagini remote
settings-images-detail = Le immagini possono dire ai mittenti che hai aperto la loro posta.
settings-images-from = Carica sempre le immagini da
settings-images-from-what = Le loro immagini remote si caricano anche con le immagini disattivate, se l’email dimostra di venire da loro.
settings-images-from-how = Per aggiungere un mittente o un dominio, scegli «Sempre da» sotto «Carica immagini» in una delle loro email.
settings-images-from-none = Ancora nessuno
settings-images-from-remove = Rimuovi
settings-reader-images = Mostra le immagini nella vista lettura
settings-reader-images-detail = Disattiva per leggere senza distrazioni. Puoi comunque mostrare le immagini di una singola email.
settings-dark-emails = Scurisci le email con il tema scuro
settings-dark-emails-detail = Le immagini mantengono i loro colori.

# Settings › Composing

settings-undo-send = Annulla invio
settings-undo-send-off = No
settings-quote = Includi l’originale nelle risposte
settings-done-after-answer = Segna come fatto dopo aver risposto o inoltrato
settings-done-after-answer-detail = Una volta inviata la risposta, la conversazione lascia Posta in arrivo, come con Fatto.
settings-send-from = Invia nuovi messaggi da
settings-send-from-detail = Usato in Tutta la posta in arrivo e per i link da altre app. In un singolo account si usa il suo indirizzo.

# Settings › Composing › Addresses

settings-addresses = Indirizzi
settings-addresses-no-account = Aggiungi un account per inviare dai suoi altri indirizzi.
settings-addresses-account = Account
settings-addresses-account-gmail = Gli indirizzi da cui questo account può inviare, come li elenca Gmail.
settings-addresses-account-jmap = Gli indirizzi da cui questo account può inviare, come li elenca il suo server, e quelli che aggiungi tu.
settings-addresses-account-other = Altri indirizzi da cui questo account invia. Una risposta parte dall’indirizzo a cui era stato inviato il messaggio.
settings-addresses-name = Il tuo nome
settings-addresses-name-detail = La posta da questo indirizzo parte con questo nome, come in «Mario Rossi <mario@rossi.it>». Lascialo vuoto per inviare solo l’indirizzo.
settings-always-bcc = Sempre in Ccn
settings-always-bcc-detail = Ogni messaggio inviato da questo account, anche risposte e inoltri, va a questi indirizzi in Ccn. Separali con virgole. Toglilo da un messaggio nel suo campo Ccn.
# { $address } is where replies go.
settings-addresses-reply-to = Le risposte vanno a { $address }
# A pill beside an address that Gmail lists.
settings-addresses-from-gmail = Da Gmail
# A pill: { $server } is the SMTP server Gmail sends the address's mail through.
settings-addresses-via = Tramite { $server }
# A pill: { $server } is the provider's name ("Fastmail").
settings-addresses-from-server = Da { $server }
settings-addresses-gmail-default = I nuovi messaggi partono da questo indirizzo, come in Gmail.
settings-addresses-default = Predefinito
settings-addresses-make-default = Imposta come predefinito
settings-addresses-default-detail = I nuovi messaggi partono da questo indirizzo, in questo account e in Tutta la posta in arrivo.
settings-addresses-remove = Rimuovi indirizzo
settings-addresses-unaligned = Gmail lo invia dai propri server, quindi alcuni destinatari potrebbero trattarlo come spam. In Gmail, invialo tramite il suo server SMTP, oppure aggiungi Gmail agli SPF e DKIM del suo dominio.
settings-addresses-add-gmail = Aggiungi un indirizzo
settings-addresses-add-gmail-detail = Gmail verifica prima che sia tuo. Nimbra lo rileva quando è pronto.
settings-addresses-open-gmail = Apri impostazioni di Gmail
settings-addresses-add = Aggiungi
# Under the card of addresses.
settings-addresses-caption-gmail = Questi vengono da Invia messaggio come in Gmail e restano allineati. Gmail invia da un indirizzo solo dopo che è stato confermato lì.
settings-addresses-caption-jmap = Aggiungi prima l’indirizzo come identità nelle impostazioni del tuo provider. Nimbra lo rileva quando è pronto e invia da un indirizzo scritto a mano solo se un’identità lo copre.
settings-addresses-caption-other = Configura prima l’indirizzo con il tuo provider di posta. Nimbra invia da questo indirizzo tramite il server di questo account, e un server che non lo conosce potrebbe rifiutare il messaggio o inviarlo dal tuo indirizzo.
# Why an address typed in could not be added.
settings-addresses-not-an-address = Questo non è un indirizzo email.
settings-addresses-own-address = Questo è l’indirizzo dell’account stesso.
settings-addresses-already-there = Questo indirizzo c’è già.

# Settings › Composing › Signatures

settings-signatures = Firme
settings-signatures-by-address = Firme per indirizzo
settings-signature-gmail-own = Gmail ha una firma per questo indirizzo. Usala come predefinita dell’account.
settings-signature-use-gmail = Usa quella di Gmail
settings-signature-use-gmail-tip = Aggiunge la firma che Gmail ha per questo indirizzo
settings-signature-account-default = Predefinita dell’account
settings-signature-none = Nessuna firma
settings-signatures-no-account = Aggiungi un account per assegnargli delle firme.
settings-signatures-account = Ogni account ha le sue firme, più quelle condivise con tutti.
# A notice: { $n } is how many signatures an account can have.
settings-signature-limit = Un account può avere { $n } firme.
settings-signature-new = Nuova firma
settings-signature-sent-with = Inviato con Nimbra
# Beside the default signature, and its badge.
settings-signature-default = Predefinita
settings-signature-make-default = Imposta come predefinita
settings-signature-none-detail-empty = I messaggi da questo account non hanno firma. Creane una con Nuova firma.
settings-signature-none-detail = I messaggi da questo account partono senza firma. Scegline una nel composer quando vuoi.
settings-signature-shared = Usa in ogni account
settings-signature-shared-detail = La stessa firma in tutti i tuoi account. Una modifica qui vale per tutti.
# Over the signature's name field (shown in capitals).
settings-signature-name = Nome
settings-signature-delete = Elimina firma
# The editor's three forms.
settings-signature-text = Testo
settings-signature-html = HTML
settings-signature-preview = Anteprima
settings-signature-mode-a11y = Formato della firma
settings-signature-text-hint = Formattata come un messaggio: { -mod }B, { -mod }I, { -mod }U e { -mod }K per i link.
settings-signature-html-hint = Script, moduli e link non sicuri vengono rimossi al salvataggio.
settings-signature-preview-hint = Le immagini sono salvate su questo { -device }.
settings-signature-image-private = Non è stato possibile caricare un’immagine: il suo indirizzo è su una rete privata. Usa Aggiungi immagine… per aggiungerla da un file.
settings-signature-image-failed = Non è stato possibile caricare un’immagine. Controlla l’indirizzo o riprova con Aggiorna immagini.
settings-signature-refresh-images = Aggiorna immagini
settings-signature-ai-tip = Creala con l’aiuto alla scrittura
settings-signature-ai-placeholder = Descrivi la tua firma: nome, ruolo, telefono, link…
settings-signature-ai-change = Chiedi una modifica: più piccola, un link, due colonne…
settings-signature-ai-hint = Di’ cosa deve contenere: nome, ruolo, azienda, telefono, sito web e colori. Per un logo, indica il suo indirizzo https://. Ogni risposta sostituisce la firma, e Annulla riporta quella di prima.
settings-signature-ai-go = Crea
settings-signature-ai-stop = Interrompi
settings-signature-ai-writing = Scrittura della firma…
settings-signature-ai-notice = Invia ciò che chiedi, e la firma che hai, a { $provider }, secondo i suoi termini. Ti verrà chiesto una sola volta.
settings-signature-ai-undo = Annulla
settings-signature-ai-undo-tip = Torna alla firma di prima che l’aiuto alla scrittura la cambiasse
settings-signature-html-only = Questa firma contiene HTML che l’editor di testo non può mantenere. Modificala in HTML.
settings-signature-edit-html = Modifica in HTML
settings-signature-empty = Questa firma è vuota.
settings-signature-placeholder = Scrivi la tua firma…
# The signature's picture (a logo), in rows under its editor. It is sent inside each
# message, not as an attachment.
settings-signature-picture = Immagine
settings-signature-picture-detail = Un logo o una foto: PNG, JPEG, GIF o WebP. Va dentro ogni messaggio, non come allegato. Va dove si trova il cursore: trascinalo per spostarlo e fai clic per ridimensionarlo.
settings-signature-picture-add = Aggiungi immagine…
# On the button while the chosen file is being prepared.
settings-signature-picture-adding = Aggiunta…
# The Open dialog's button.
settings-signature-picture-prompt = Scegli
# Why the file chosen could not be the picture.
settings-signature-picture-unreadable = Non è stato possibile leggere il file.
settings-signature-picture-too-large = Quel file supera i 10 MB. Scegline uno più piccolo.
settings-signature-picture-not-picture = Nimbra non può usare quel file. Scegli un’immagine PNG, JPEG, GIF o WebP.
settings-signature-picture-too-detailed = Quell’immagine è troppo dettagliata per una firma. Un logo più semplice funziona meglio.
settings-signature-picture-not-saved = Non è stato possibile salvare l’immagine su questo { -device }.

# The dialog before deleting a signature. { $name } is its name.
settings-signature-delete-title = Eliminare «{ $name }»?
settings-signature-delete-shared = È condivisa, quindi tutti gli account la perdono. I messaggi già inviati e le bozze la mantengono com’è.
settings-signature-delete-detail = I nuovi messaggi non potranno più usarla. I messaggi già inviati e le bozze la mantengono com’è.
settings-signature-delete-confirm = Elimina

# Settings › Shortcuts
# { $preset } is a set of keys to start from, named after an app: Nimbra, Gmail, Apple
# Mail or Outlook.

settings-shortcuts-keys-like = Tasti come
# Under "Keys like": how many shortcuts were changed from the preset's.
settings-shortcuts-changed-from =
    { $n ->
        [one] Una modificata rispetto a { $preset }
       *[other] { $n } modificate rispetto a { $preset }
    }
# The dialog before putting every shortcut back.
settings-shortcuts-reset-title = Ripristinare tutte le scorciatoie?
settings-shortcuts-reset-confirm = Ripristina
settings-shortcuts-reset-own =
    { $n ->
        [one] L’unica scorciatoia che hai modificato torna ai suoi tasti.
       *[other] Le { $n } scorciatoie che hai modificato tornano ai loro tasti.
    }
settings-shortcuts-reset-to =
    { $n ->
        [one] L’unica scorciatoia che hai modificato torna ai tasti di { $preset }.
       *[other] Le { $n } scorciatoie che hai modificato tornano ai tasti di { $preset }.
    }
# The dialog before taking another preset's keys over keys changed by hand.
settings-shortcuts-preset-title = Usare le scorciatoie di { $preset }?
settings-shortcuts-preset-confirm = Usa { $preset }
settings-shortcuts-preset-detail =
    { $n ->
        [one] Anche l’unica scorciatoia che hai modificato prende i tasti di { $preset }.
       *[other] Anche le { $n } scorciatoie che hai modificato prendono i tasti di { $preset }.
    }

# Settings › Notifications

settings-notify = Avvisami della nuova posta
settings-mute-new-mail = Silenzia le notifiche dei nuovi messaggi
settings-mute-spaces = Silenzia gli spazi
# Under a switch the system's settings keep from working.
settings-notifications-blocked = Disattivate per Nimbra { $os ->
        [linux] nelle impostazioni di notifica del desktop
       *[other] in { -notification-settings }
    }.
# Setup in the macOS Notifications pane. Allow Notifications is the system switch.
settings-notification-send-test = Invia test
settings-notification-testing = In attesa del sistema…
settings-notification-failed = Impossibile inviare una notifica. Controlla le impostazioni di sistema.
settings-guide-ask = Consenti gli avvisi per la nuova posta
settings-guide-ask-detail = Il tuo { -device } chiederà se Nimbra può inviarti notifiche.
settings-guide-allow = Richiedi il permesso
settings-guide-prompt = In attesa del permesso
settings-guide-prompt-detail = Scegli «Consenti» nella richiesta di { -os }.
settings-guide-checking = Controllo delle impostazioni di notifica…
settings-guide-bundle = Apri Nimbra.app per configurare le notifiche.
settings-guide-unavailable = Impossibile accedere alle impostazioni di notifica
settings-guide-manual = Apri Impostazioni di Sistema › Notifiche › Nimbra, poi torna qui.
settings-guide-blocked = Le notifiche di Nimbra sono disattivate su questo { -device }
settings-guide-still-blocked = Le notifiche sono ancora disattivate in Impostazioni di Sistema
settings-guide-still-quiet = I banner sono ancora disattivati in Impostazioni di Sistema
settings-guide-allow-detail = In Impostazioni di Sistema › Notifiche › Nimbra, attiva «Consenti notifiche». Torna qui per provare.
settings-guide-quiet = I banner sono disattivati
settings-guide-banner-detail = In Impostazioni di Sistema › Notifiche › Nimbra, scegli «Banner» o «Avvisi». Torna qui per provare.
settings-guide-open = Apri Impostazioni di Sistema
settings-guide-check = Controlla di nuovo
settings-guide-ready = Le notifiche sono consentite
settings-guide-sample = Questa è una notifica di prova di Nimbra.
settings-guide-test-detail = Invia un banner di prova senza usare la tua posta.
settings-guide-confirm = Hai visto il banner di prova?
settings-guide-seen = Sì, l’ho visto
settings-guide-not-seen = No
settings-guide-done = Le notifiche funzionano
settings-guide-missing = Controlla Full immersion e i banner
settings-guide-focus = Nel Centro di Controllo, controlla se una modalità Full immersion silenzia Nimbra. In Impostazioni di Sistema › Notifiche › Nimbra, scegli «Banner» o «Avvisi». Poi riprova.
settings-notify-about = Notifica per
settings-notify-inbox = Posta in arrivo
settings-notify-all-folders = Tutte le cartelle
settings-notify-all-folders-detail = Anche le tue cartelle ed etichette. Mai Spam, Cestino o Inviati.
settings-notify-except = Tranne
settings-notify-except-detail = La posta qui non ti avvisa mai.
settings-notify-except-detail-inbox = La posta qui non ti avvisa mai, nemmeno in Posta in arrivo.
settings-notify-except-add = Aggiungi
settings-notify-unmute = Riattiva le notifiche di { $name }
settings-notify-muted = Notifiche silenziate
settings-notify-except-idle = { $name } conta solo con Tutte le cartelle: la posta archiviata qui non avvisa comunque.
settings-sound = Riproduci un suono
settings-sound-hear = Ascolta
settings-notification-pictures = Mostra le immagini dei mittenti
settings-notification-buttons = Pulsanti delle notifiche
settings-badge = Badge sull’icona dell’app
# macOS: the unread count beside Nimbra's icon in the menu bar, and why it is greyed out
# while that icon is off (Settings › General).
settings-menu-bar-count = Mostra i non letti nella barra dei menu
settings-menu-bar-count-off = Per usarlo, attiva Mostra Nimbra nella barra dei menu in Generali.
settings-badge-counts = Conteggio del badge
settings-badge-spaces = Spazi nel badge

# Settings › Privacy & Security

settings-mail-here = Posta su questo { -device }
settings-keep-mail = Conserva la posta su questo { -device } per
settings-keep-mail-every = Per tutti gli account. Un account può avere una scelta propria nella sua pagina, in Account.
# How far back mail is kept.
settings-keep-weeks =
    { $n ->
        [one] { $n } settimana
       *[other] { $n } settimane
    }
settings-keep-months =
    { $n ->
        [one] { $n } mese
       *[other] { $n } mesi
    }
settings-keep-years =
    { $n ->
        [one] { $n } anno
       *[other] { $n } anni
    }
settings-keep-everything = Sempre
settings-clear = Cancella la posta salvata su questo { -device }
settings-clear-detail = La tua posta resta sul server e viene scaricata di nuovo quando serve.
settings-clear-detail-contacts = La tua posta resta sul server e viene scaricata di nuovo quando serve. Anche ciò che Nimbra conserva da Contatti di Apple viene eliminato, e Contatti di Apple viene disattivato.
settings-clear-button = Cancella
# Privacy's Clear: every account's mail.
settings-clear-all-button = Cancella tutto
# The Clear button once clicked, asking for a second click.
settings-clear-armed = Fai di nuovo clic per cancellare
# Every account's mail on this device. { $size } is a size such as "4.8 GB".
settings-used = Usato su questo { -device }
# { $messages } is settings-messages; { $accounts } is how many accounts.
settings-used-detail =
    { $accounts ->
        [one] { $messages } in 1 account
       *[other] { $messages } in { $accounts } account
    }
# How many messages are kept. { $count } is the number, written for the language.
settings-messages =
    { $n ->
        [one] { $count } messaggio
       *[other] { $count } messaggi
    }
# The storage bar's key. { $size }, { $free } and { $total } are sizes such as "4.8 GB".
settings-storage-nimbra = Nimbra · { $size }
settings-storage-this-account = Questo account · { $size }
settings-storage-other-accounts = Altri account · { $size }
settings-storage-other-apps = Altre app · { $size }
settings-storage-free = Libero · { $free } su { $total }
settings-usage-counts = Conteggi d’uso anonimi
settings-usage-counts-detail = Ogni avvio invia un conteggio con le versioni dell’app e di { -os }: nessun ID, nessun indirizzo, niente sulla tua posta. Ci dice quante persone usano Nimbra.
# What Nimbra does to keep mail private, under the settings.
settings-fact-encrypted = Crittografata sul disco
settings-fact-encrypted-detail =
    { $os ->
        [macos] La posta su questo { -device } è protetta da una chiave conservata solo nel tuo Portachiavi.
        [windows] La posta su questo { -device } è protetta da una chiave conservata solo in Gestione credenziali di Windows.
       *[linux] La posta su questo { -device } è protetta da una chiave conservata solo nel tuo portachiavi di accesso.
    }
settings-fact-sign-ins =
    { $os ->
        [macos] Accessi nel Portachiavi
        [windows] Accessi in Gestione credenziali
       *[linux] Accessi nel portachiavi
    }
settings-fact-sign-ins-detail = Password e accessi non vengono mai scritti in un file.
settings-fact-scopes = Solo ciò che serve
settings-fact-scopes-detail = Nimbra chiede di leggere, organizzare e inviare. Per eliminare definitivamente chiede una volta.
settings-fact-safe = Posta mostrata in sicurezza
settings-fact-safe-detail = Gli script non vengono mai eseguiti e i link si aprono nel browser. Le immagini remote, che possono dire ai mittenti che hai aperto la loro posta, sono una tua scelta in Impostazioni › Lettura.
settings-shortcuts-how = Fai clic su una scorciatoia per modificarla. Esc annulla.
settings-shortcuts-search-clear = Cancella
settings-shortcuts-no-match = Nessuna scorciatoia corrispondente
# { $query } is what was typed in the search.
settings-shortcuts-no-match-detail = Niente si chiama «{ $query }». Prova un’altra parola.
settings-shortcuts-reset-all = Ripristina tutte le scorciatoie
# In a shortcut's field while its new key is typed.
settings-shortcuts-type = Premi una scorciatoia
settings-shortcuts-no-key = Nessun tasto
# The tooltip of a shortcut's reset button (its own keys follow).
settings-shortcuts-reset-one = Ripristina
settings-shortcuts-replace = Sostituisci
# The actions that have a key typed: { $one } and { $two } are their names.
settings-shortcuts-two = { $one } e { $two }
settings-shortcuts-more = { $one }, { $two } e altre { $n }
# { $key } is the keys, { $names } the actions that have them.
settings-shortcuts-take-back = I suoi tasti ({ $key }) ora sono usati da { $names }. Riprenderli?
settings-shortcuts-replace-question = { $key } è usato da { $names }. Sostituirlo?
# A key typed for an action that needs a modifier.
settings-shortcuts-needs-chord =
    { $os ->
        [macos] Qui usa un tasto con ⌘ o ⌃, così non scrive mai nel tuo messaggio.
       *[other] Qui usa un tasto con Ctrl, così non scrive mai nel tuo messaggio.
    }
# { $key } is the key typed, { $name } what it does already.
settings-shortcuts-fixed = { $key } è { $name } e non si può modificare.

# Settings › About

# { $version } is Nimbra's version ("1.2.0").
settings-about-version = Versione { $version }
# { $status } is what the last check for a new version found.
settings-about-version-status = Versione { $version } · { $status }
settings-about-restart = Riavvia per aggiornare
settings-about-update-now = Aggiorna ora
settings-about-updating = Aggiornamento…
settings-about-check = Verifica aggiornamenti
settings-about-checking = Verifica…
settings-about-website = Visita il sito
# Opens the newsletter question again.
settings-about-news = Ricevi le novità di Nimbra
settings-about-privacy = Privacy
settings-about-terms = Termini

# Settings › Appearance › Profile Pictures: where sender pictures come from.
settings-source-apple-detail = La foto sulla scheda di una persona nei tuoi contatti. Letta su questo { -device } e mai inviata altrove.
settings-source-business = Loghi aziendali
settings-source-business-detail = Il logo di un’azienda, solo sulla posta che risulta davvero inviata da lei.
settings-source-gravatar = Gravatar
settings-source-gravatar-detail = L’immagine che le persone impostano su Gravatar. Gravatar riceve un hash del loro indirizzo, che può essere ricondotto all’indirizzo, e il tuo indirizzo IP.
settings-source-website = Icone dei siti web
settings-source-website-detail = L’icona del sito web dell’azienda del mittente. Quel sito vede il tuo indirizzo IP.
settings-source-google = Icone di Google
settings-source-google-detail = La stessa icona come la conserva Google, per i siti che bloccano le app. Google vede il dominio del mittente e il tuo indirizzo IP.
# A picture in a signature's preview not downloaded yet; { $alt } is its description.
settings-signature-image = Immagine
settings-signature-image-alt = Immagine: { $alt }

# Settings › Accounts › an account's page (its pencil button).
settings-account-edit = Modifica account
# What the user calls the account, shown in the sidebar instead of its address.
settings-account-nickname = Nome
settings-account-nickname-detail = Mostrato nella barra laterale al posto dell’indirizzo. Mai inviato.
settings-account-picture = Immagine
settings-account-site-icon = Usa l’icona del sito
settings-account-site-icon-detail = Usa l’icona di { $site } come immagine di questo account. Il sito vede il tuo indirizzo IP, mai il tuo indirizzo email.
settings-account-color = Colore
settings-account-color-detail = Colora la selezione nella barra laterale mentre è mostrato questo account. Contrassegna anche le sue email quando Colori degli account è attivo, in Aspetto.
settings-account-avatar-color = Colore avatar
settings-account-avatar-color-detail = Dietro le tue iniziali ovunque non ci sia una foto, anche nella tua posta.
settings-inbox-categories = Categorie della posta in arrivo
settings-inbox-categories-detail = Categorie (Persone, Notifiche, Newsletter) oppure Importanti e Altro.
settings-gmail-sorting = Ordina anche in Gmail
settings-gmail-sorting-detail = Sposta le email automatiche fuori da Principale anche in Gmail e ti fa scegliere dove va la posta di un mittente.
settings-important-only = Avvisa solo per la posta importante
settings-important-only-categories = Solo Persone e Notifiche.
settings-important-only-important = Solo Importanti.
settings-mailbox-behaviors = Comportamenti delle caselle
settings-mailbox-behavior = Comportamento della casella
settings-mailbox-archive = Archivio
settings-mailbox-archive-detail = Qui va la posta segnata come fatta. Nella barra laterale appare come Fatti, non in Cartelle.
settings-mailbox-trash = Cestino
settings-mailbox-spam = Spam
settings-mailbox-sent = Inviati
settings-mailbox-drafts = Bozze
settings-mailbox-server = Predefinito del server
settings-mailbox-default = { $name } (predefinito)
settings-mailbox-all-mail = Tutti i messaggi
settings-mailbox-gmail-detail = L’archiviazione può anche aggiungere un’etichetta. Gmail mantiene i propri Cestino, Spam, Inviati e Bozze.
settings-mailbox-missing = La cartella scelta non è più sul server, quindi si usa quella predefinita.
settings-mailbox-emptied = Svuotarla elimina definitivamente tutto ciò che contiene.
settings-mailbox-trash-title = Usare «{ $folder }» come Cestino?
settings-mailbox-spam-title = Usare «{ $folder }» come Spam?
settings-mailbox-use-trash = Usa come Cestino
settings-mailbox-use-spam = Usa come Spam
# The group title above signing in again.
settings-account-sign-in = Accesso
settings-account-change-servers = Cambia server
# { $incoming } and { $outgoing } are the account's IMAP and SMTP server names.
settings-account-servers-detail = In entrata { $incoming }, in uscita { $outgoing }. Cambiali o cambia la password: Nimbra li controlla prima di tenerli.
settings-account-token-detail = Accede con un token API di Fastmail. Creane uno nuovo se il vecchio ha smesso di funzionare.
settings-account-password-detail = Accede con la sua password o una chiave API.
settings-account-sign-in-microsoft = Accede con Microsoft, nel tuo browser.
settings-account-sign-in-google = Accede con Google, nel tuo browser.
# The group title above a Microsoft account's shared mailboxes: Microsoft 365 mailboxes
# its user has Full Access to (such as support@), shown under Shared in the sidebar.
settings-account-shared = Caselle condivise
settings-account-shared-detail = Le caselle a cui hai accesso completo in Microsoft 365, come support@. Compaiono sotto Condivisi nella barra laterale.
settings-account-shared-add = Aggiungi
# On the Add button while Nimbra checks with Microsoft that the mailbox can be opened.
settings-account-shared-checking = Verifica…
settings-account-shared-remove = Rimuovi casella condivisa
# The group title above the account's mail on this device.
settings-account-storage = Spazio
settings-account-storage-here = Su questo { -device }
# { $messages } is settings-messages; { $date } a month and year, such as "January 2025".
settings-account-storage-detail = { $messages }, da { $date }
settings-account-storage-nothing = Ancora niente di salvato
settings-account-clear = Cancella la posta di questo account
# { $size } is how much it frees, such as "1.2 GB".
settings-account-clear-detail = Libera circa { $size }. La sua posta resta sul server e viene scaricata di nuovo quando serve. L’account resta connesso.

## Assistants: apps like Claude or Cursor that use Nimbra through MCP.

settings-assistants-loading = Caricamento…
settings-assistants-on = Consenti agli assistenti di usare Nimbra
settings-assistants-on-detail = Claude, Cursor e altre app che supportano MCP possono raggiungere gli account che consenti. Non viene condiviso nulla finché non scegli il livello di un account.
settings-assistants-accounts = Account
settings-assistants-live = Usano Nimbra ora
settings-assistants-off = Disattivato
settings-assistants-read = Lettura
settings-assistants-triage = Smistamento
settings-assistants-drafts = Bozze
settings-assistants-send = Invio
settings-assistants-off-detail = Gli assistenti non vedono questo account.
settings-assistants-read-detail = Gli assistenti possono cercare e leggere la sua posta e i suoi allegati.
settings-assistants-triage-detail = Anche archiviare, spostare nel cestino, segnare come speciale, applicare etichette e segnare la posta come letta o da leggere.
settings-assistants-drafts-detail = Anche scrivere bozze. Vengono solo salvate in Bozze.
settings-assistants-send-detail = Anche chiedere di inviare una bozza. Nimbra ti mostra ogni messaggio, e solo il tuo sì lo invia.
# Settings › Assistants MCP: which files on this computer assistants may attach to their drafts.
settings-assistants-files = File su questo { -device }
settings-assistants-files-label = Allega alle bozze
settings-assistants-files-none = Niente
# The option that opens the folder picker; once a folder is chosen, the folder's name shows instead.
settings-assistants-files-folder = Scegli cartella…
settings-assistants-files-any = Qualsiasi file
settings-assistants-files-none-detail = Gli assistenti possono allegare solo file della tua posta e file di testo che scrivono loro.
# { $folder } is the chosen folder's whole path.
settings-assistants-files-folder-detail = I file in { $folder } e nelle cartelle al suo interno.
settings-assistants-files-any-detail = Qualsiasi file che puoi aprire, tranne i file nascosti e ciò che il sistema e le app tengono per sé.
settings-assistants-files-any-warning = Un assistente può allegare a una bozza qualsiasi tuo file, anche quando un’email glielo chiede. Controlla ogni file prima di inviare.
# The button of the system's folder picker.
settings-assistants-files-choose = Consenti
settings-assistants-connect-title = Collega un assistente
settings-assistants-claude-code = Esegui questo comando una volta in un terminale per aggiungere Nimbra a Claude Code.
settings-assistants-copy = Copia
settings-assistants-copied = Copiato. Incollalo dove l’assistente lo chiede.
settings-assistants-connect = Collega
settings-assistants-disconnect = Scollega
settings-assistants-connected = { $name } è collegato a Nimbra.
settings-assistants-not-connected = Aggiunge Nimbra alle impostazioni di { $name }.
settings-assistants-not-installed = { $name } non è ancora configurato su questo computer.
settings-assistants-restart-app = Collegato. Riavvia l’app per vedere Nimbra al suo interno.
settings-assistants-removed = Scollegato.
settings-assistants-status-connected = Collegato
settings-assistants-status-ready = Non collegato
settings-assistants-status-missing = Non installato
settings-assistants-other = Un’altra app
settings-assistants-other-detail = A qualsiasi app che esegue un server MCP locale, dai questo comando.
settings-assistants-clients = Assistenti a cui hai risposto
settings-assistants-allowed = Consentito
settings-assistants-refused = Non consentito
settings-assistants-forget = Dimentica
settings-assistants-activity = Attività recente
settings-assistants-activity-all = Tutta l’attività
settings-assistants-clear = Cancella attività
settings-assistants-clear-detail = Rimuove il registro di ciò che hanno fatto gli assistenti. Non annulla nulla di ciò che hanno fatto.
settings-assistants-clear-button = Cancella
settings-assistants-clear-armed = Fai di nuovo clic per cancellare
# { $name } is the assistant, such as "Claude".
settings-assistants-did-accounts = { $name } ha esaminato i tuoi account
settings-assistants-did-mailboxes = { $name } ha elencato le caselle
settings-assistants-did-list = { $name } ha elencato le conversazioni
settings-assistants-did-search = { $name } ha cercato nella tua posta
settings-assistants-did-read = { $name } ha letto una conversazione
settings-assistants-did-open = { $name } ha guardato cosa hai aperto
settings-assistants-did-attachments = { $name } ha esaminato degli allegati
settings-assistants-did-change = { $name } ha organizzato delle conversazioni
settings-assistants-did-draft = { $name } ha scritto una bozza
settings-assistants-did-edit-draft = { $name } ha modificato una bozza
settings-assistants-did-delete-draft = { $name } ha eliminato una bozza
settings-assistants-did-send = { $name } ha chiesto di inviare una bozza
settings-assistants-did-filters = { $name } ha elencato i filtri
settings-assistants-did-add-filter = { $name } ha chiesto di aggiungere un filtro
settings-assistants-did-delete-filter = { $name } ha chiesto di eliminare un filtro
settings-assistants-did-smart = { $name } ha elencato le caselle smart
settings-assistants-did-add-smart = { $name } ha chiesto di aggiungere una casella smart
settings-assistants-did-change-smart = { $name } ha chiesto di modificare una casella smart
settings-assistants-did-delete-smart = { $name } ha chiesto di eliminare una casella smart
settings-assistants-did-settings = { $name } ha esaminato le tue impostazioni
settings-assistants-did-change-setting = { $name } ha chiesto di modificare un’impostazione
settings-assistants-did-change-settings = { $name } ha chiesto di modificare le tue impostazioni
settings-assistants-no-activity = Ancora niente.
settings-assistants-was-refused = Rifiutato
settings-assistants-failed = Non riuscito
settings-assistants-facts = Privacy e sicurezza
settings-assistants-fact-provider-title = La tua posta va al fornitore dell’assistente
settings-assistants-fact-provider = La posta letta da un assistente è trattata secondo le condizioni di quel fornitore. Nimbra non usa mai la tua posta per l’addestramento.
settings-assistants-fact-send-title = Approvi ogni messaggio
settings-assistants-fact-send = Niente viene inviato senza il tuo sì in Nimbra, e dopo puoi ancora annullare per qualche secondo.
settings-assistants-fact-never-title = Alcune cose restano vietate
settings-assistants-fact-asks = Gli assistenti non possono mai eliminare definitivamente la posta, vedere i tuoi accessi, né cambiare ciò che possono fare. I filtri, le caselle smart e alcune impostazioni cambiano solo con il tuo sì.
settings-assistants-fact-injection-title = La posta può contenere istruzioni
settings-assistants-fact-injection = Un’email può cercare di dare istruzioni a un assistente. Dai a ogni account solo il livello che gli serve.
settings-sidebar = Barra laterale
settings-sidebar-inbox-stays = Con un solo account è la strada per la posta in arrivo, quindi resta.
settings-sidebar-titles = Mantieni visibili i titoli delle sezioni
settings-sidebar-titles-detail = Quelli usciti dalla vista scorrendo restano in alto o in basso nella barra laterale. Fai clic su uno per andare alla sua sezione.
settings-sidebar-hidden-row = Mostra una riga per le caselle nascoste
settings-sidebar-hidden-row-detail = Chiude una sezione con “4 nascoste”, per mostrarle per un momento. Se è disattivato, riattivale qui.
settings-smime = S/MIME
settings-smime-certificate = Certificato
settings-smime-certificate-detail = Firma la tua posta e leggi la posta cifrata per te. Importa il tuo certificato come file .p12 o .pfx.
settings-smime-import = Importa…
settings-smime-import-prompt = Importa
settings-smime-import-button = Importa
settings-smime-cancel = Annulla
settings-smime-password = Password per { $file }
settings-smime-password-detail = La password con cui è stato esportato il file. Nimbra conserva il certificato { $os ->
        [macos] nel Portachiavi
        [windows] in Gestione credenziali di Windows
       *[linux] nel portachiavi di accesso
    }, mai il file o la sua password.
settings-smime-password-placeholder = Password
settings-smime-issued = Emesso da { $issuer }, valido fino al { $date }
settings-smime-remove = Rimuovi
settings-smime-remove-ask = Rimuovere il certificato per { $address }?
settings-smime-remove-detail = La posta cifrata per questo certificato non si aprirà su questo { -device } finché non lo importi di nuovo.
settings-smime-sign = Firma i nuovi messaggi
settings-smime-sign-detail = I destinatari possono vedere che il messaggio è tuo e non è stato modificato.
settings-smime-encrypt = Cifra i nuovi messaggi
settings-smime-encrypt-detail = Solo i destinatari con un certificato possono leggerli. Nimbra ha il certificato di un destinatario non appena ti invia posta firmata.
settings-smime-unreadable = Impossibile leggere quel file.
settings-smime-wrong-password = Quella password non apre il file.
settings-smime-no-key = Il file ha un certificato ma nessuna chiave privata. Esportalo di nuovo con la sua chiave.
settings-smime-not-for-mail = Questo certificato non serve a firmare o cifrare la posta.
settings-smime-not-for-address = Questo certificato è per un indirizzo diverso da quello di questo account.
settings-smime-expired = Questo certificato è scaduto.
settings-smime-keychain = Impossibile salvare il certificato { $os ->
        [macos] nel Portachiavi
        [windows] in Gestione credenziali di Windows
       *[linux] nel portachiavi di accesso
    }.
settings-openpgp = OpenPGP
settings-openpgp-key = Chiave
settings-openpgp-key-detail = Firma la tua posta e leggi la posta cifrata per te. Crea una chiave o importa la tua come file .asc, .gpg o .key.
settings-openpgp-create = Crea chiave
settings-openpgp-creating = Creazione…
settings-openpgp-import = Importa…
settings-openpgp-import-prompt = Importa
settings-openpgp-import-button = Importa
settings-openpgp-cancel = Annulla
settings-openpgp-passphrase = Passphrase per { $file }
settings-openpgp-passphrase-detail = Questa chiave è protetta da una passphrase. Nimbra la chiede una volta e conserva la chiave { $os ->
        [macos] nel Portachiavi
        [windows] in Gestione credenziali di Windows
       *[linux] nel portachiavi di accesso
    }, mai il file o la sua passphrase.
settings-openpgp-passphrase-placeholder = Passphrase
settings-openpgp-fingerprint = Impronta { $fingerprint }
settings-openpgp-details = { $algorithm }, creata il { $created }
settings-openpgp-details-expires = { $algorithm }, creata il { $created }, scade il { $expires }
settings-openpgp-public = Chiave pubblica
settings-openpgp-public-detail = Condividila perché le persone possano inviarti posta cifrata e verificare la tua firma.
settings-openpgp-export = Esporta…
settings-openpgp-backup = Backup della chiave segreta
settings-openpgp-backup-detail = Chiunque abbia questo file può leggere la posta cifrata per te e firmare a tuo nome. Conservalo in un posto sicuro.
settings-openpgp-backup-button = Backup…
settings-openpgp-backup-passphrase = Passphrase per il backup
settings-openpgp-backup-passphrase-detail = Protegge il file. Ti servirà per importare di nuovo la chiave. Lasciala vuota per salvare la chiave senza passphrase.
settings-openpgp-backup-file = segreta
settings-openpgp-save = Salva…
settings-openpgp-saved = { $name } salvato.
settings-openpgp-not-saved = Impossibile salvare il file: { $error }
settings-openpgp-remove = Rimuovi
settings-openpgp-remove-ask = Rimuovere la chiave OpenPGP per { $address }?
settings-openpgp-remove-detail = La posta cifrata per questa chiave non si aprirà su questo { -device } finché non la importi di nuovo. Prima fanne un backup se è la sua unica copia.
settings-openpgp-scheme = La nuova posta usa
settings-openpgp-scheme-detail = Questo account ha un certificato S/MIME e una chiave OpenPGP. Scegli con quale firmare e cifrare i nuovi messaggi.
settings-openpgp-sign = Firma i nuovi messaggi con OpenPGP
settings-openpgp-sign-detail = I destinatari possono vedere che il messaggio è tuo e non è stato modificato.
settings-openpgp-encrypt = Cifra i nuovi messaggi con OpenPGP
settings-openpgp-encrypt-detail = Possono leggerli solo i destinatari di cui Nimbra ha la chiave OpenPGP.
settings-openpgp-unreadable = Quel file non è una chiave OpenPGP.
settings-openpgp-wrong-passphrase = Quella passphrase non sblocca la chiave.
settings-openpgp-no-secret = Questa è una chiave pubblica. Importa la chiave segreta per firmare e leggere la posta cifrata.
settings-openpgp-not-for-address = Questa chiave è per un indirizzo diverso da quello di questo account.
settings-openpgp-unusable = Questa chiave è scaduta, è stata revocata o non può essere usata.
settings-openpgp-keychain = Impossibile salvare la chiave { $os ->
        [macos] nel Portachiavi
        [windows] in Gestione credenziali di Windows
       *[linux] nel portachiavi di accesso
    }.
settings-openpgp-not-created = Impossibile creare la chiave: { $error }
settings-openpgp-people = Chiavi OpenPGP delle persone
settings-openpgp-people-detail = Le chiavi con cui Nimbra cifra la posta per le persone e verifica le loro firme.
settings-openpgp-people-import-title = Importa una chiave pubblica
settings-openpgp-people-empty = Ancora nessuna chiave
settings-openpgp-people-empty-detail = Nimbra ne aggiunge una quando la importi, la trovi mentre scrivi o la aggiungi da un messaggio.
settings-openpgp-people-added =
    { $count ->
        [one] { $count } chiave aggiunta.
       *[other] { $count } chiavi aggiunte.
    }
settings-openpgp-origin-imported = Importata
settings-openpgp-origin-autocrypt = Dalla sua posta
settings-openpgp-origin-wkd = Dal suo dominio
settings-openpgp-origin-keyserver = Da keys.openpgp.org
settings-openpgp-origin-attached = Allegata a un messaggio
settings-openpgp-origin-manual = Aggiunta da te
settings-openpgp-trust-unverified = Non verificata
settings-openpgp-trust-verified = Verificata
settings-openpgp-trust-changed = Cambiata
settings-openpgp-verify = Verifica…
settings-openpgp-verify-ask = Confronta questa impronta con { $address }
settings-openpgp-verify-detail = Chiedi di leggerti la sua, di persona o durante una chiamata. Contrassegnala come verificata solo se ogni gruppo corrisponde.
settings-openpgp-mark-verified = Contrassegna come verificata
settings-openpgp-remove-key-ask = Rimuovere la chiave per { $address }?
settings-openpgp-remove-key-detail = La posta per { $address } non può essere cifrata finché Nimbra non avrà di nuovo una chiave per quell’indirizzo.
settings-notes = Note
settings-row-notes = Mostra le note nell’elenco
settings-row-notes-detail = Mostra ogni nota sotto la sua email nell’elenco.
settings-note-color = Colore delle note
settings-note-color-detail = Per le note nell’elenco e nelle email aperte.

## Settings › Filters
settings-filters-what = Ordina la nuova posta all’arrivo.
settings-filters-none = Nessun filtro
settings-filters-how = Per crearne uno, scegli Filtra messaggi simili nel menu ⋯ di un messaggio, oppure Nuovo filtro.
settings-filters-when = I filtri ordinano automaticamente la nuova posta. La posta che arriva mentre Nimbra è chiuso viene ordinata al prossimo avvio di Nimbra. I filtri sono salvati su questo computer.
settings-filter-new = Nuovo filtro
settings-filter-edit = Modifica filtro
settings-filter-edit-button = Modifica
settings-filter-delete = Elimina
settings-filter-matches = Quando la nuova posta corrisponde a
settings-filter-do = Fai questo
settings-filter-from = Da
settings-filter-to = A
settings-filter-subject = Oggetto
settings-filter-words = Contiene le parole
settings-filter-without = Non contiene
settings-filter-attachment = Con allegato
settings-filter-from-placeholder = Nome, indirizzo o dominio
settings-filter-any = Qualsiasi
settings-filter-words-placeholder = Parole o termini di ricerca, come consegna OR spedito
settings-filter-none = Nessuno
settings-filter-count =
    { $count ->
        [0] Nessuna conversazione esistente corrisponde
        [one] { $count } conversazione esistente corrisponde
       *[other] { $count } conversazioni esistenti corrispondono
    }
settings-filter-count-many = Più di { $count } conversazioni esistenti corrispondono
settings-filter-archive = Salta la posta in arrivo
settings-filter-read = Segna come letto
settings-filter-star = Aggiungi a Speciali
settings-filter-label = Applica etichette
settings-filter-move = Sposta nella cartella
settings-filter-place-none = Nessuna
settings-filter-place-more = Etichetta aggiuntiva
settings-filter-trash = Sposta nel cestino
settings-filter-also = Applica ai messaggi esistenti
settings-filter-also-count =
    { $count ->
        [one] Applica a { $count } conversazione esistente
       *[other] Applica a { $count } conversazioni esistenti
    }
settings-filter-create = Crea filtro
settings-filter-save = Salva
settings-filter-gone = Quell’etichetta o cartella non esiste più. Modifica il filtro per sceglierne un’altra.
settings-filter-needs-match = Aggiungi qualcosa che la posta deve avere per corrispondere.
settings-filter-needs-action = Scegli cosa deve fare il filtro.
settings-filter-too-many = Un account può avere al massimo 200 filtri.
settings-filter-cannot-use = Un filtro non può usare questa ricerca. Togli ciò che solo la ricerca di Gmail conosce o accorciala.
settings-filter-not-saved = Non è stato possibile salvare il filtro. Riprova.
settings-filter-applied =
    { $count ->
        [one] Applicato a { $count } conversazione.
       *[other] Applicato a { $count } conversazioni.
    }
settings-filter-not-applied = Non è stato possibile applicarlo ai messaggi esistenti. Controlla la connessione, poi modifica il filtro per riprovare.
settings-filter-does-archive = salta la posta in arrivo
settings-filter-does-read = segna come letto
settings-filter-does-star = aggiungi a Speciali
settings-filter-does-label = etichetta { $name }
settings-filter-does-move = sposta in { $name }
settings-filter-does-trash = sposta nel cestino
settings-attachment-reminder = Promemoria allegati
settings-attachment-reminder-detail = Prima dell’invio, chiede conferma se il messaggio cita un allegato ma non ne ha.
settings-compose-in-window = Apri i nuovi messaggi e le risposte in una nuova finestra

# Settings › Shortcuts: the list of quick actions, and what they are.
settings-quick-actions = Azioni rapide
settings-quick-actions-detail = Più passaggi con un solo tasto, come segnare come letto, aggiungere un’etichetta e spostare.
# Settings › Shortcuts: the mailboxes, labels and the like given a key in the command palette.
settings-palette-keys = Dalla tavolozza comandi
settings-palette-keys-detail =
    { $os ->
        [macos] Anche caselle, etichette, account e spazi possono avere una scorciatoia. Scegline uno lì e premi ⌘↵.
       *[other] Anche caselle, etichette, account e spazi possono avere una scorciatoia. Scegline uno lì e premi Ctrl+↵.
    }
settings-palette-keys-open = Apri tavolozza

## Composing › Templates (the composer's saved messages)

settings-templates-new = Nuovo modello
settings-templates-edit = Modifica modello
settings-templates-delete = Elimina modello
settings-templates-deleted = «{ $name }» eliminato
settings-templates-undo = Annulla
