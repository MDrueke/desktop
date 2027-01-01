# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Fatto
reading-delete = Elimina
reading-mark-done = Segna come fatto
reading-snooze = Posticipa
reading-star = Aggiungi a Speciali
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = Letto
reading-word-unread = Da leggere
reading-word-move = Sposta
reading-remove-star = Rimuovi da Speciali
reading-labels = Etichette
reading-tags = Tag
reading-move-to = Sposta in
reading-move-to-trash = Sposta nel Cestino
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Elimina bozza
reading-more-actions = Altre azioni
reading-back-to-list = Torna all’elenco
reading-toggle-list = Mostra o nascondi l’elenco dei messaggi
reading-edit-draft = Modifica bozza
reading-edit-draft-tip = Apri questa bozza nell’editor
reading-previous-thread = Conversazione precedente
reading-next-thread = Conversazione successiva

# The bar that finds words in the open conversation.
reading-find-placeholder = Cerca in questa conversazione
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } di { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } di { $total }+
reading-find-none = Nessun risultato
reading-find-previous = Risultato precedente
reading-find-next = Risultato successivo
reading-find-close = Chiudi
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = Mostra i risultati nel testo compresso

## A message's header

reading-reply-to-message = Rispondi a questo messaggio
reading-reply-all-to-message = Rispondi a tutti per questo messaggio
reading-forward-message = Inoltra questo messaggio
reading-text-size = Dimensione testo
reading-message-actions = Altre azioni per questo messaggio
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Fino a { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = a { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = a { $first }, { $second } e altri { $n }
reading-to-you = a te
reading-to-undisclosed = a destinatari non divulgati
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = me
# The sender, when it is one of the user's own addresses without a name.
reading-me = Io

## The details card under a message's header

reading-field-from = Da
reading-field-to = A
reading-field-cc = Cc
reading-field-reply-to = Rispondi a
reading-field-date = Data
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Da: { $value }
reading-copied-to = A: { $value }
reading-copied-cc = Cc: { $value }
reading-copied-reply-to = Rispondi a: { $value }
reading-copied-date = Data: { $value }
# A pill beside the user's own address.
reading-you = Tu
reading-copied = Copiato
reading-copy-all = Copia tutto
reading-copy-address = Copia indirizzo
reading-copy-date = Copia data
reading-code = Codice di verifica
reading-copy-code = Copia codice

## Attachments

reading-quick-look = Visualizzazione rapida
reading-show-in-folder = Mostra nella cartella
reading-add-to-calendar = Aggiungi al calendario
reading-event-all-day = Tutto il giorno
reading-event-range = { $start } – { $end }
reading-event-cancelled = Annullato
reading-event-join = Partecipa
reading-event-copy-phone = Copia numero
reading-saved = Salvato
reading-save-ask = Salva…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Salvato in { $folder }
reading-save-to = Salva in { $folder }
reading-save-all = Salva tutti
reading-save-picked = Salva { $n }
reading-files-dragged = { $n ->
    [one] 1 file
   *[other] { $n } file
}
reading-save-all-to = Salva tutti in { $folder }
reading-drag-not-ready = { $name } è ancora in download. Trascinalo di nuovo tra un attimo.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = FILE
reading-attachments-need-account = Gli allegati richiedono un account connesso.
reading-preview-failed = Impossibile mostrare l’anteprima del file: { $error }
reading-save-failed = Impossibile salvare l’allegato: { $error }
reading-ask-save-failed = Impossibile chiedere dove salvare: { $error }
reading-download-failed = Impossibile scaricare l’allegato: { $error }
reading-image-failed = Impossibile scaricare l’immagine: { $error }
reading-open-not-what-it-says = Questo allegato non è ciò che dice il suo nome, quindi non è stato aperto.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } non c’è, quindi è stato salvato in Download.

## The thread

reading-remove-label = Rimuovi etichetta
reading-remove-tag = Rimuovi tag
reading-in-trash-own-server = Nel Cestino. Il tuo server di posta potrebbe eliminarla dopo un po’.
reading-in-trash-gmail = Nel Cestino. Gmail la elimina definitivamente dopo 30 giorni.
reading-restore = Ripristina
reading-in-spam = Questo messaggio è in Spam. Fai attenzione ai suoi link e allegati.
reading-not-spam = Non è spam
reading-unsubscribe = Annulla iscrizione
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Apre { $host } nel browser per annullare l’iscrizione
reading-unsubscribe-opens-page = Apre la pagina della lista nel browser per annullare l’iscrizione
reading-unsubscribe-prepares = Prepara un’email di annullamento iscrizione da inviare
reading-unsubscribe-invalid = L’indirizzo di annullamento iscrizione di questa lista non è valido.
reading-unsubscribe-busy = Completa o chiudi ciò che stai scrivendo, poi fai di nuovo clic su Annulla iscrizione.
reading-unsubscribe-asks = Chiede a { $host } di annullare l’iscrizione, senza aprire la sua pagina
reading-unsubscribed = Iscrizione annullata
reading-unsubscribe-sent = È stato chiesto a { $host } di annullare la tua iscrizione.
reading-unsubscribe-refused = { $host } non ha accettato la richiesta. Fai di nuovo clic su Annulla iscrizione per aprire la sua pagina.
reading-expand-all = Espandi tutto
reading-collapse-all = Comprimi tutto
# The button on a reply's quoted history.
reading-quoted-show = Mostra contenuto ridotto
reading-quoted-hide = Nascondi contenuto espanso
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } messaggio non nel Cestino
       *[other] { $n } messaggi non nel Cestino
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } messaggio non in Spam
       *[other] { $n } messaggi non in Spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } messaggio eliminato
       *[other] { $n } messaggi eliminati
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } messaggio in Spam
       *[other] { $n } messaggi in Spam
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } messaggio nel Cestino o in Spam
       *[other] { $n } messaggi nel Cestino o in Spam
    }
reading-aside-show = Mostra
reading-message-deleted = Eliminato
reading-message-in-spam = In Spam
reading-message-draft = Bozza
reading-aside-hide = Nascondi
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } messaggio nascosto
       *[other] { $n } messaggi nascosti
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = da { $names }
reading-senders-two = { $a } e { $b }
reading-senders-three = { $a }, { $b } e { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } e { $n } altro
       *[other] { $a }, { $b } e altri { $n }
    }

## A message's body

reading-long-message = Questo messaggio è lungo, quindi il resto non viene mostrato.
reading-show-whole-message = Mostra tutto il messaggio
reading-images-hidden = Le immagini remote sono nascoste per proteggere la tua privacy.
reading-load-images = Carica immagini
reading-images-off = Le immagini sono nascoste nella vista lettura.
reading-show-images = Mostra immagini
reading-images-shown = Le immagini sono mostrate nella vista lettura.
reading-hide-images = Nascondi immagini
reading-images-always-from = Sempre da { $sender }
reading-images-unverified = Nimbra non è riuscita a verificare questo mittente.
reading-images-failed = Questa email non ha superato il controllo del suo mittente, quindi le sue immagini non si caricheranno automaticamente.
# An image that is not shown, with its description.
reading-image-alt = Immagine: { $alt }
reading-no-content = Nessun contenuto
reading-load-failed = Impossibile caricare questo messaggio.
reading-message-gone = Questo messaggio non è più sul server.
reading-show-failed = Impossibile mostrare questo messaggio.
reading-try-again = Riprova
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Riepilogo
reading-brief-from =
    { $n ->
        [one] da { $n } messaggio
       *[other] da { $n } messaggi
    }

## Notices

reading-no-html = Questo messaggio non ha una versione HTML da mostrare.
reading-original-unavailable = La vista originale non è disponibile su questo sistema.
reading-still-loading = Il messaggio è ancora in caricamento. Riprova tra un momento.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Stampato da Nimbra il { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Conversazione · { $n } messaggio
       *[other] Conversazione · { $n } messaggi
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Messaggio { $place } di { $n }
reading-print-message = Messaggio
reading-print-no-subject = (nessun oggetto)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = a { $names }
reading-print-cc = cc { $names }
reading-print-opened-pdf = Questo desktop non ha una finestra di stampa, quindi si è aperto come PDF. Stampalo da lì.
reading-print-failed = Impossibile preparare le pagine per la stampa. Riprova tra un momento.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Questo messaggio è troppo grande per essere mostrato qui.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Firmato
reading-smime-signed-encrypted = Firmato e cifrato
reading-smime-unverified = Firma non verificata
reading-smime-mismatch = Il firmatario non corrisponde
reading-smime-invalid = Firma non valida
reading-smime-encrypted = Cifrato
reading-smime-locked = Impossibile decifrare
reading-smime-trusted-detail = La firma è valida e il suo certificato è attendibile. Il messaggio non è cambiato da quando è stato firmato.
reading-smime-unverified-detail = La firma è valida, ma il suo certificato proviene da un’autorità di cui questo { -device } non si fida.
reading-smime-mismatch-detail = La firma è valida, ma il suo certificato è per un indirizzo diverso da quello del mittente.
reading-smime-invalid-detail = Il messaggio è cambiato dopo la firma, oppure la firma è danneggiata.
reading-smime-encrypted-detail = Questo messaggio è stato cifrato per te e decifrato su questo { -device }.
reading-smime-locked-detail = Questo messaggio è cifrato per un certificato che non è su questo { -device }. Importalo in Impostazioni per leggerlo.
reading-openpgp-unverified = Firmato, chiave non verificata
reading-openpgp-trusted-detail = La firma è valida e hai verificato questa chiave OpenPGP. Il messaggio non è cambiato da quando è stato firmato.
reading-openpgp-unverified-detail = La firma è valida. Per essere sicuro che la chiave sia del mittente, confronta la sua impronta con lui, poi contrassegnala come verificata in Impostazioni.
reading-openpgp-mismatch-detail = La firma è valida, ma la sua chiave OpenPGP è per un indirizzo diverso da quello del mittente.
reading-openpgp-locked-detail = Questo messaggio è cifrato con OpenPGP. Aggiungi la tua chiave OpenPGP in Impostazioni per leggerlo.
reading-openpgp-changed = La chiave OpenPGP di { $address } è cambiata. Prima di fidarti, verifica con questa persona che la nuova impronta sia la sua.
reading-openpgp-changed-before = Prima: { $fingerprint }
reading-openpgp-changed-now = Ora: { $fingerprint }
reading-openpgp-attached-key = Questo messaggio ha una chiave OpenPGP allegata. Aggiungila per scrivere al suo proprietario in modo cifrato.
reading-openpgp-add-key = Aggiungi chiave
reading-openpgp-key-added = Chiave OpenPGP di { $address } aggiunta.
reading-openpgp-key-not-added = Impossibile aggiungere quella chiave.

reading-view-eml = Visualizza sorgente
reading-source-title = Sorgente del messaggio
reading-source-tab-full = Messaggio completo
reading-source-tab-headers = Intestazioni
reading-source-copy-eml = Copia sorgente
reading-source-copy-headers = Copia intestazioni
reading-source-save-eml = Salva sorgente
reading-source-loading = Caricamento sorgente…
reading-source-unavailable = Il sorgente non è disponibile per questo messaggio.
reading-source-failed = Impossibile caricare il sorgente: { $error }
reading-source-truncated = Mostro i primi 256 KB per mantenere la vista reattiva. Usa Copia sorgente o Salva sorgente per il messaggio completo.
reading-source-too-large = Questo messaggio supera i 10 MB, quindi non è stato copiato negli appunti. Usa Salva sorgente.
reading-source-copied = Sorgente copiato
reading-source-saved = Salvato: { $name }
notes-add = Aggiungi nota
notes-edit = Modifica nota
notes-placeholder = Scrivi una nota per te…
notes-save = Salva nota
notes-delete = Elimina nota
notes-deleted = Nota eliminata


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = Rispondi più tardi
reply-later-remove = Rimuovi da Rispondi più tardi
reply-later-added = { $n ->
    [one] Aggiunta a Rispondi più tardi
   *[other] { $n } aggiunte a Rispondi più tardi
}
reply-later-removed = { $n ->
    [one] Rimossa da Rispondi più tardi
   *[other] { $n } rimosse da Rispondi più tardi
}
# Over the pile's list.
reply-later-count = { $n ->
    [one] 1 da rispondere
   *[other] { $n } da rispondere
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = Rispondi in fila
reply-later-skip = Salta
reply-later-stop = Ferma
reply-later-all-answered = Tutte risposte
reply-later-empty-title = Niente a cui rispondere
reply-later-empty-line = Le conversazioni che metti in Rispondi più tardi aspettano qui.

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = Messaggio da { $sender }, { $when }
reading-message-draft-a11y = Bozza di { $sender }, { $when }
reading-attachments-a11y = Allegati
reading-more-files = +{ $n } altri
reading-more-files-a11y =
    { $n ->
        [one] Mostra { $n } altro allegato
       *[other] Mostra altri { $n } allegati
    }
reading-labels-a11y = Etichette

reading-also-in = Anche in { $accounts }

screener-ask = { $name } ti scrive per la prima volta. Accettare la sua posta?
screener-yes = Accetta
screener-no = Blocca
screener-yes-tip = Accetta: d’ora in poi la sua posta arriva nella Posta in arrivo
screener-no-tip = Blocca: d’ora in poi la sua posta va in Bloccati
screener-let-in = { $name } ora può scriverti
screener-offline = Sei offline. Per bloccare un mittente serve una connessione.
screener-not-saved = Non è stato possibile modificare questa impostazione.
scam-careful = Fai attenzione a questa email.
scam-title = Questo messaggio potrebbe essere una truffa
scam-title-company = Potrebbe non venire da { $company }
scam-look-alike = Il messaggio è arrivato da { $domain }, che somiglia a { $like } ma è un altro sito.
scam-name-in-domain = Il messaggio è arrivato da { $domain }, che usa il nome di { $like } ma è un altro sito.
scam-other-ending = Il messaggio è arrivato da { $domain }, non da { $like }.
scam-claims-company = Il nome del mittente è “{ $name }”, ma il messaggio è arrivato da { $domain }.
scam-personal-mailbox = Il nome del mittente è “{ $name }”, ma il messaggio è arrivato da una casella personale, { $address }.
scam-unreadable-sender = Il nome del mittente è “{ $name }”, ma il suo indirizzo non è leggibile.
scam-hosted-page = Un link porta a { $opens }, un servizio dove chiunque può creare una pagina.
scam-link-mismatch = Un link mostra { $shown } ma apre { $opens }.
scam-link-look-alike = Un link mostra { $shown } ma apre { $opens }, che sembra soltanto lo stesso sito.
scam-opens-look-alike = Un link apre { $opens }, fatto per somigliare a { $like }.
scam-number-link = Un link apre un indirizzo di soli numeri, { $opens }.
scam-known-name = { $name } di solito scrive da { $usual }, non da { $address }.
scam-failed-checks = Il messaggio dice di venire da { $domain }, ma non ha superato i controlli che lo proverebbero.
scam-address-in-name = Il nome del mittente mostra un indirizzo email che non è il suo: { $name }.
scam-risky-file = Il file { $name } potrebbe danneggiare il tuo computer.
scam-replies-elsewhere = Le risposte vanno a un altro indirizzo, { $address }.
scam-first-from-domain = Di solito non ricevi email da { $domain }.
scam-nameless = Il messaggio è arrivato da { $domain }, ma i suoi link portano a { $opens }, e il testo non cita nessuno dei due.
scam-hidden-text = Il messaggio nasconde molto testo, un trucco per superare i filtri antispam.
scam-impossible-address = L’indirizzo del mittente, { $address }, non può essere reale.
scam-odd-letters = In “{ $text }” sono nascoste lettere invisibili o simili ad altre.
scam-your-name = Il nome del mittente mostra { $name }, che è il tuo, ma il messaggio è arrivato da altrove.
scam-mailbox-notice = Il messaggio riguarda la tua casella di posta, ma nulla indica che l’abbia inviato il tuo provider.
scam-greets-by-address = Il messaggio ti saluta con il tuo indirizzo email, non con il tuo nome.
scam-only-picture = Il messaggio è solo un’immagine, e nulla prova chi l’ha inviato.
scam-to-spam = Sposta in Spam
scam-trust = Considera attendibile il mittente
scam-link-title = Questo link porta altrove
scam-link-detail = Il testo dice { $shown }, ma il link apre { $opens }.
scam-link-stay = Non aprire
scam-link-open = Apri comunque

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = Cronologia con { $name }
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = Mostra tutto
reading-person-none = Nessun’altra conversazione
reading-person-about = Informazioni sul mittente
reading-person-count =
    { $n ->
        [one] { $n } altra conversazione
       *[other] Altre { $n } conversazioni
    }
reading-person-count-over = Oltre { $n } altre conversazioni
reading-person-show-in = Mostra sempre in
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }: { $text }
