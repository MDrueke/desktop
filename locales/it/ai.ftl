# Writing help: the user's own model (on this computer, their API key, or their installed
# Claude Code or Codex) summarizing, translating and editing mail. Settings › AI, the
# reader's card, and what went wrong.

## Where requests go

ai-provider-local = Su questo { -device }
ai-provider-anthropic = API di Anthropic
ai-provider-openai = API di OpenAI
ai-provider-gemini = API di Gemini
ai-provider-custom = Altro servizio
ai-provider-claude-code = Claude Code
ai-provider-codex = Codex
ai-provider-antigravity = Antigravity
# The card's line naming where it ran, before the model: "On this Mac · qwen3.5:9b".
ai-source-local = Su questo { -device }

## Settings › AI

settings-tab-ai = IA
settings-ai-on = Aiuto alla scrittura
settings-ai-on-detail = Riassunti, traduzioni e modifiche da un modello che scegli tu. Nimbra non ha un server suo: le richieste vanno solo dove scegli tu.
settings-ai-missing-model = Scegli un modello qui sotto. Fino ad allora, l’Aiuto alla scrittura resta nascosto nella tua posta.
settings-ai-missing-key = Aggiungi la tua chiave API qui sotto. Fino ad allora, l’Aiuto alla scrittura resta nascosto nella tua posta.
settings-ai-missing-program = Il programma non è installato dove Nimbra lo cerca. Installalo e accedi, oppure scegli un altro fornitore. Fino ad allora, l’Aiuto alla scrittura resta nascosto nella tua posta.
settings-ai-missing-address = Questo indirizzo non si può usare: serve https, oppure http semplice verso localhost. Finché non è corretto, l’Aiuto alla scrittura resta nascosto nella tua posta.
settings-ai-provider = Dove vanno le richieste
settings-ai-provider-label = Fornitore
settings-ai-stays-local = Resta su questo { -device }: la tua posta non viene inviata da nessuna parte.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-sends-to = Invia la posta su cui chiedi, e le email che Nimbra trova per rispondere alle tue domande, a { $provider }, secondo i suoi termini.
settings-ai-voice = Scrivi come me
settings-ai-voice-detail-local = Mostra al modello fino a 10 email che hai inviato, così ciò che scrive suona come te. Restano su questo { -device }.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-voice-detail = Mostra al modello fino a 10 email che hai inviato, così ciò che scrive suona come te. Vengono inviate a { $provider } con la tua richiesta.
settings-ai-address = Indirizzo
settings-ai-address-local-detail = Dove Ollama, LM Studio, llama.cpp o Jan è in ascolto su questo { -device }.
settings-ai-address-detail = L’indirizzo compatibile con OpenAI del servizio, che inizia con https://.
settings-ai-address-invalid = Usa un indirizzo https://, oppure http:// su questo { -device }.
settings-ai-detecting = Ricerca di Ollama e LM Studio…
# { $runtimes }: the names of what answered, "Ollama, LM Studio".
settings-ai-detected = In esecuzione: { $runtimes }
settings-ai-detected-none = Niente è in esecuzione agli indirizzi abituali.
settings-ai-install-hint = Installa Ollama o LM Studio, poi scarica un modello come qwen3.5:9b o gemma4:12b.
settings-ai-key = Chiave API
settings-ai-key-placeholder = Incolla la tua chiave API
settings-ai-key-detail = Conservata { $os ->
        [macos] nel Portachiavi
        [windows] in Gestione credenziali di Windows
       *[linux] nel portachiavi di accesso
    }, non viene più mostrata.
settings-ai-key-optional = Solo se il servizio la chiede. Conservata { $os ->
        [macos] nel Portachiavi
        [windows] in Gestione credenziali di Windows
       *[linux] nel portachiavi di accesso
    }.
settings-ai-key-saved = Salvata { $os ->
        [macos] nel Portachiavi
        [windows] in Gestione credenziali di Windows
       *[linux] nel portachiavi di accesso
    }.
settings-ai-key-elsewhere = La chiave salvata è per { $address } e non viene inviata a questo servizio. Incolla la sua, se la chiede.
settings-ai-key-save = Salva
settings-ai-key-forget = Dimentica
settings-ai-model = Modello
settings-ai-model-default = Predefinito
settings-ai-model-detail = I modelli che questo fornitore ti offre.
settings-ai-models-loading = Caricamento modelli…
settings-ai-models-unavailable = Nessun modello
settings-ai-models-none = Non offre alcun modello.
settings-ai-models-none-local = Ancora nessun modello. Scaricane uno, poi Aggiorna.
settings-ai-models-no-runtime = Niente è in esecuzione. Avvia Ollama o LM Studio, poi Aggiorna.
settings-ai-models-no-key = Prima salva la tua chiave API.
settings-ai-models-refused = La chiave è stata rifiutata.
settings-ai-refresh = Aggiorna
settings-ai-limit = Limite di lunghezza delle risposte
settings-ai-limit-detail = Il massimo che un modello può scrivere in una risposta, in token, compreso il suo ragionamento. Alzalo se le risposte si fermano prima di essere finite.
settings-ai-cli-program = Programma
settings-ai-cli-missing = Non trovato. Installalo e accedi, poi riapri questa pagina.
settings-ai-cli-model-detail = Predefinito è il modello che sceglie Claude Code. Gli altri sono sempre il suo più recente di quel tipo.
settings-ai-codex-model-detail = Il modello che Codex sceglie per te.
settings-ai-claude-code-note = Passa dal tuo Claude Code, con il tuo piano Claude e secondo i termini di Anthropic. Nimbra non legge mai il tuo accesso e non gli dà alcuno strumento.
settings-ai-codex-note = Passa dal tuo Codex, con il tuo piano ChatGPT o la tua chiave e secondo i termini di OpenAI. Nimbra non legge mai il tuo accesso e lo ferma se prova a usare uno strumento.
settings-ai-gemini-note = Ottieni una chiave in Google AI Studio, da un progetto Cloud con la fatturazione attiva. Con il livello gratuito di Google, ciò che invii può essere usato per migliorare i suoi prodotti e letto dai suoi revisori.
settings-ai-antigravity-model-detail = I modelli che offre il tuo Antigravity. Predefinito è quello che sceglie lui.
settings-ai-antigravity-note = Passa dal tuo Antigravity, con il tuo account Google o la tua chiave e secondo i termini di Google. Nimbra non legge mai il tuo accesso e lo ferma se prova a usare uno strumento. Richiede la versione 1.5.1 o successiva.
settings-ai-try = Prova
settings-ai-try-detail = Corregge una frase breve, per verificare che risponda.
settings-ai-try-button = Prova
settings-ai-try-running = Richiesta in corso…
# { $answer }: the model's answer.
settings-ai-try-worked = Funziona: «{ $answer }»
settings-ai-facts = Come funziona
settings-ai-fact-server = Nimbra non ha un servizio di IA né un server intermedio: parla direttamente con il fornitore che scegli, con la tua chiave o il tuo accesso.
settings-ai-fact-review = Nessun modello invia, sposta o modifica nulla. Vedi prima ogni risposta e scegli cosa tenere.
settings-ai-fact-tools = I modelli ricevono il testo su cui chiedi, o le email che Nimbra trova per rispondere alla tua domanda, e nient’altro: nessuno strumento, nessun file.

## The reader's card

ai-card-summary = Riassunto
# { $language }: the language's own name, "Deutsch".
ai-card-translation = Traduzione · { $language }
ai-card-thinking = Sto pensando…
# After the model's name, on an answer written like the user's own emails ("Haiku · like 8 of your emails").
ai-card-voice = { $count ->
    [one] come { $count } delle tue email
   *[other] come { $count } delle tue email
}
ai-card-copy = Copia
ai-card-again = Riprova
ai-card-close = Chiudi
ai-card-open-settings = Apri Impostazioni
# { $provider }: a company ("Anthropic") or a service's address.
ai-card-notice = La conversazione viene inviata a { $provider }, secondo i suoi termini. Te lo chiediamo una volta sola.
ai-card-continue = Continua
ai-card-cancel = Annulla
ai-menu-summarize = Riassumi
ai-menu-translate = Traduci messaggio
ai-menu-translate-to = Traduci in…
ai-language-search = Cerca lingue
# The last row of the list of languages while the search names none of them:
# { $language } is what was typed, used as the language.
ai-menu-translate-typed = Traduci in «{ $language }»
ai-review-go = Genera

## The composer's writing help: ⌘J's menu and the card above the message

ai-compose-tip = Aiuto alla scrittura
ai-menu-write = Scrivi…
ai-menu-tone = Cambia tono…
ai-menu-ask = Modifica…
ai-menu-back = Indietro
ai-action-write = Scrivi
ai-action-reply = Rispondi
ai-action-improve = Migliora
ai-action-fix-grammar = Correggi grammatica
ai-action-shorten = Accorcia
ai-action-expand = Espandi
ai-action-ask = Modifica
ai-tone-friendlier = Più cordiale
ai-tone-more-formal = Più formale
ai-tone-more-direct = Più diretto
ai-tone-more-confident = Più sicuro
ai-card-title = Aiuto alla scrittura
ai-ask-write = Cosa deve dire?
ai-ask-ask = Cosa deve cambiare?
# { $provider }: a company ("Anthropic") or a service's address.
ai-review-notice = Ciò che hai scritto, e la conversazione a cui rispondi, vengono inviati a { $provider }, secondo i suoi termini. Te lo chiediamo una volta sola.
# The same, with Settings › AI › Write like me on.
ai-review-notice-voice = Ciò che hai scritto, la conversazione a cui rispondi e fino a 10 email che hai già inviato, come esempi di come scrivi, vengono inviati a { $provider }, secondo i suoi termini. Te lo chiediamo una volta sola.
ai-review-nothing = Prima scrivi qualcosa, o seleziona il testo da cambiare.
ai-review-replace = Sostituisci
ai-review-insert = Inserisci
ai-review-apply-tip = Mettilo nel messaggio
ai-review-stop = Interrompi
ai-review-discard = Scarta

## Fix grammar, in the message itself: the bar over it, and each correction's own box

ai-fix-word = Una correzione
ai-fix-working = Correzione in corso…
ai-fix-previous = Correzione precedente
ai-fix-next = Correzione successiva
ai-fix-original = Originale
ai-fix-reject = Rifiuta
ai-fix-accept = Accetta
ai-fix-accepted = Correzioni accettate
ai-fix-rejected = Testo di prima ripristinato
ai-fix-none = Nessun errore trovato
ai-fix-put-back = Ripristina
ai-fix-correct = Correggi
ai-fix-count = { $count ->
    [one] { $count } correzione
    *[other] { $count } correzioni
}

# The same, once writing help changed the message any other way (shorter, as asked, translated)
ai-edit-word = Una modifica
ai-edit-previous = Modifica precedente
ai-edit-next = Modifica successiva
ai-edit-accepted = Modifiche accettate
ai-edit-none = Niente da modificare
ai-edit-count = { $count ->
    [one] { $count } modifica
    *[other] { $count } modifiche
}

## What went wrong (`AiError`)

ai-error-not-set-up = L’aiuto alla scrittura non è ancora configurato: scegli un fornitore e un modello in Impostazioni › IA.
ai-error-bad-endpoint = Quell’indirizzo non si può usare. Usa https://, oppure http:// solo su questo { -device }.
ai-error-unreachable = Nessuna risposta. Il modello è in esecuzione, e sei online?
ai-error-unauthorized = La chiave o l’accesso è stato rifiutato.
ai-error-rate-limited = Il fornitore è occupato o hai raggiunto il limite del tuo piano. Riprova più tardi.
ai-error-no-such-model = Quel modello non è disponibile. Scegline un altro in Impostazioni › IA.
ai-error-too-long = È troppo lungo per questo modello.
ai-error-provider = Il fornitore non è riuscito a rispondere questa volta.
ai-error-bad-answer = Impossibile leggere la risposta.
ai-error-cli-missing = Il programma non è installato dove Nimbra lo cerca.
ai-error-cli-signed-out = Non ha eseguito l’accesso. Aprilo in un terminale e accedi prima.
ai-error-tool-refused = Ha provato a usare uno strumento, quindi Nimbra l’ha fermato.
ai-error-cli-outdated = Questa versione è troppo vecchia per Nimbra. Aggiornala, poi riprova.
ai-error-cli-extras = Ha hook o server MCP configurati, che potrebbero avviarsi prima che Nimbra possa fermarli. Rimuovili o scegli un altro fornitore.
ai-error-timed-out = Nessuna risposta in tempo.
ai-error-cancelled = Interrotto.

## An answer stopped at the limit (Settings › AI) before it was finished

# { $limit }: the limit in tokens, its thousands grouped ("10,000"); always a round number of thousands.
ai-limit-reached = La risposta ha raggiunto il limite di { $limit } token e si è fermata prima di essere finita.
ai-limit-change = Cambia limite

## The panel beside the mail (ask_panel.rs)

ask-title = Chiedi
ask-placeholder = Un’email da trovare, una domanda…
# The field once something was asked: a correction ("no, the whole year") or another question.
ask-placeholder-next = Precisa, o chiedi altro…
# Over questions about the email that is open. { $subject }: its subject.
ask-about-open = Su “{ $subject }”
# Over questions about every email.
ask-about-all = In tutta la tua posta
ask-new = Nuova conversazione
ask-send = Chiedi
ask-stopped = Interrotto.
ask-suggest-find = Trova le fatture del mese scorso
ask-suggest-week = Cosa è arrivato di importante questa settimana?
ask-suggest-todo = Cosa devo fare?
ask-suggest-reply = Prepara una risposta
ask-needs-model = Scegli in Impostazioni › IA il modello che risponde.
# { $provider }: a company ("Anthropic") or a service's address.
ask-notice = Le tue domande saranno inviate a { $provider }, secondo le sue condizioni. Se per rispondere serve leggere delle email, saranno inviate anche quelle. Ti verrà chiesto una sola volta.
ask-replying = La risposta è aperta. Il testo proposto viene scritto lì: leggilo prima di inviarlo.
ask-reply-busy = Prima finisci o chiudi il messaggio che stai scrivendo.
# The model's answer could not be used.
ask-unclear = Il modello non ha capito. Riprova, o dillo in un altro modo.
ask-looking = Ricerca in corso…
ask-found = { $n ->
    [one] { $count } email trovata. È nell’elenco.
   *[other] { $count } email trovate. Sono nell’elenco.
}
ask-found-about = Circa { $count } email trovate. Sono nell’elenco.
ask-found-none = Nessuna email trovata.
ask-wider-dates = Cerca in qualsiasi data
ask-wider-words = Cerca senza le parole
ask-read = { $count ->
    [0] Nessuna email letta dall’IA
    [one] { $count } email letta dall’IA
   *[other] { $count } email lette dall’IA
}
# When not all that was found was read. { $found }: how many were found.
ask-read-of = Email lette dall’IA: { $count } su { $found } trovate
# { $found }: how many were counted, and there are more.
ask-read-of-more = Email lette dall’IA: { $count } su oltre { $found } trovate
# A button: has the AI read { $count } more of the emails found, and answer again.
ask-read-more = { $count ->
    [one] Leggine un’altra
   *[other] Leggine altre { $count }
}
# A button: opens a reply to { $name }, who wrote the email the answer comes from.
ask-reply-to = Rispondi a { $name }
# { $provider }: the company whose model was asked, such as Anthropic.
ask-sealed = { $count ->
    [one] Un’email trovata è cifrata: non è stata inviata a { $provider }. La risposta può essere incompleta.
   *[other] { $count } email trovate sono cifrate: non sono state inviate a { $provider }. La risposta può essere incompleta.
}
# { $what }: what was looked for, as the ask-with- messages say it: "from Orange, “invoice”".
ask-step-searched = Ricerca: { $what }
ask-step-read = Lettura di “{ $subject }”
ask-with-word = “{ $word }”
ask-with-from = da { $who }
ask-with-to = a { $who }
ask-with-person = con { $who }
ask-with-subject = oggetto “{ $word }”
ask-with-attachment = con un allegato
ask-with-since = dal { $day }
ask-with-before = prima del { $day }
ask-with-not = non { $what }
ask-with-or = o
