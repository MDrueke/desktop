# Writing help: the user's own model (on this computer, their API key, or their installed
# Claude Code or Codex) summarizing, translating and editing mail. Settings › AI, the
# reader's card, and what went wrong.

## Where requests go

ai-provider-local = Pe acest { -device }
ai-provider-anthropic = API Anthropic
ai-provider-openai = API OpenAI
ai-provider-gemini = API Gemini
ai-provider-custom = Alt serviciu
ai-provider-claude-code = Claude Code
ai-provider-codex = Codex
ai-provider-antigravity = Antigravity
# The card's line naming where it ran, before the model: "On this Mac · qwen3.5:9b".
ai-source-local = Pe acest { -device }

## Settings › AI

settings-tab-ai = AI
settings-ai-on = Ajutor la scriere
settings-ai-on-detail = Rezumate, traduceri și modificări de la un model ales de dumneavoastră. Nimbra nu are un server propriu: cererile merg doar unde alegeți.
settings-ai-missing-model = Alegeți un model mai jos. Până atunci, Ajutorul la scriere rămâne ascuns în e-mailurile dvs.
settings-ai-missing-key = Adăugați cheia API mai jos. Până atunci, Ajutorul la scriere rămâne ascuns în e-mailurile dvs.
settings-ai-missing-program = Programul nu este instalat unde îl caută Nimbra. Instalați-l și conectați-vă sau alegeți alt furnizor. Până atunci, Ajutorul la scriere rămâne ascuns în e-mailurile dvs.
settings-ai-missing-address = Această adresă nu poate fi folosită: are nevoie de https sau de http simplu către localhost. Până la corectare, Ajutorul la scriere rămâne ascuns în e-mailurile dvs.
settings-ai-provider = Unde merg cererile
settings-ai-provider-label = Furnizor
settings-ai-stays-local = Rămâne pe acest { -device }: e-mailurile dumneavoastră nu sunt trimise nicăieri.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-sends-to = Trimite e-mailurile despre care întrebați și e-mailurile pe care Nimbra le găsește pentru a vă răspunde la întrebări către { $provider }, conform condițiilor sale.
settings-ai-voice = Scrie ca mine
settings-ai-voice-detail-local = Arată modelului până la 10 e-mailuri pe care le-ați trimis, pentru ca textele lui să sune ca ale dumneavoastră. Rămân pe acest { -device }.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-voice-detail = Arată modelului până la 10 e-mailuri pe care le-ați trimis, pentru ca textele lui să sune ca ale dumneavoastră. Sunt trimise către { $provider } odată cu cererea.
settings-ai-address = Adresă
settings-ai-address-local-detail = Unde ascultă Ollama, LM Studio, llama.cpp sau Jan pe acest { -device }.
settings-ai-address-detail = Adresa compatibilă OpenAI a serviciului, care începe cu https://.
settings-ai-address-invalid = Folosiți o adresă https:// sau una http:// pe acest { -device }.
settings-ai-detecting = Se caută Ollama și LM Studio…
# { $runtimes }: the names of what answered, "Ollama, LM Studio".
settings-ai-detected = Rulează acum: { $runtimes }
settings-ai-detected-none = Nu rulează nimic la adresele obișnuite.
settings-ai-install-hint = Instalați Ollama sau LM Studio, apoi descărcați un model precum qwen3.5:9b sau gemma4:12b.
settings-ai-key = Cheie API
settings-ai-key-placeholder = Lipiți cheia API
settings-ai-key-detail = Păstrată în { -secrets }, nu mai este afișată niciodată.
settings-ai-key-optional = Doar dacă serviciul cere una. Păstrată în { -secrets }.
settings-ai-key-saved = Salvată în { -secrets }.
settings-ai-key-elsewhere = Cheia salvată este pentru { $address } și nu este trimisă acestui serviciu. Lipiți cheia acestuia, dacă cere una.
settings-ai-key-save = Salvează
settings-ai-key-forget = Uită
settings-ai-model = Model
settings-ai-model-default = Implicit
settings-ai-model-detail = Modelele pe care vi le oferă acest furnizor.
settings-ai-models-loading = Se încarcă modelele…
settings-ai-models-unavailable = Niciun model
settings-ai-models-none = Nu oferă niciun model.
settings-ai-models-none-local = Încă nu există modele. Descărcați unul, apoi apăsați Reîmprospătează.
settings-ai-models-no-runtime = Nu rulează nimic. Porniți Ollama sau LM Studio, apoi apăsați Reîmprospătează.
settings-ai-models-no-key = Mai întâi salvați cheia API.
settings-ai-models-refused = Cheia a fost refuzată.
settings-ai-refresh = Reîmprospătează
settings-ai-limit = Limita lungimii răspunsului
settings-ai-limit-detail = Cât poate scrie cel mult un model într-un răspuns, în tokenuri, inclusiv gândirea sa. Măriți-o dacă răspunsurile se opresc înainte să fie gata.
settings-ai-cli-program = Program
settings-ai-cli-missing = Nu a fost găsit. Instalați-l și conectați-vă, apoi deschideți din nou această pagină.
settings-ai-cli-model-detail = Implicit este modelul ales de Claude Code. Celelalte sunt mereu cel mai recent model al său de acel tip.
settings-ai-codex-model-detail = Modelul pe care Codex îl alege pentru dumneavoastră.
settings-ai-claude-code-note = Rulează prin propriul Claude Code, pe planul dumneavoastră Claude și conform condițiilor Anthropic. Nimbra nu vă citește niciodată datele de conectare și nu îi oferă niciun instrument.
settings-ai-codex-note = Rulează prin propriul Codex, pe planul dumneavoastră ChatGPT sau cu cheia dumneavoastră și conform condițiilor OpenAI. Nimbra nu vă citește niciodată datele de conectare și îl oprește dacă încearcă să folosească un instrument.
settings-ai-gemini-note = Obțineți o cheie din Google AI Studio, dintr-un proiect Cloud cu facturarea activată. Pe nivelul gratuit Google, ce trimiteți poate fi folosit pentru a îmbunătăți produsele Google și citit de evaluatorii săi.
settings-ai-antigravity-model-detail = Modelele pe care le oferă Antigravity-ul dumneavoastră. Implicit este cel pe care îl alege el.
settings-ai-antigravity-note = Rulează prin propriul Antigravity, cu contul Google sau cheia dumneavoastră și conform condițiilor Google. Nimbra nu vă citește niciodată datele de conectare și îl oprește dacă încearcă să folosească un instrument. Necesită versiunea 1.5.1 sau mai nouă.
settings-ai-try = Testare
settings-ai-try-detail = Corectează o propoziție scurtă, pentru a verifica dacă răspunde.
settings-ai-try-button = Testează
settings-ai-try-running = Se întreabă…
# { $answer }: the model's answer.
settings-ai-try-worked = Funcționează: „{ $answer }”
settings-ai-facts = Cum funcționează
settings-ai-fact-server = Nimbra nu are un serviciu AI și niciun server intermediar: comunică direct cu furnizorul ales de dumneavoastră, cu propria cheie sau conectare.
settings-ai-fact-review = Niciun model nu trimite, nu mută și nu modifică nimic. Vedeți mai întâi fiecare răspuns și alegeți ce păstrați.
settings-ai-fact-tools = Modelele primesc textul despre care întrebați sau e-mailurile pe care Nimbra le găsește pentru a vă răspunde la întrebare și nimic altceva: niciun instrument, niciun fișier.

## The reader's card

ai-card-summary = Rezumat
# { $language }: the language's own name, "Deutsch".
ai-card-translation = Traducere · { $language }
ai-card-thinking = Se gândește…
# After the model's name, on an answer written like the user's own emails ("Haiku · like 8 of your emails").
ai-card-voice = { $count ->
    [one] după { $count } e-mail al dumneavoastră
    [few] după { $count } e-mailuri ale dumneavoastră
   *[other] după { $count } de e-mailuri ale dumneavoastră
}
ai-card-copy = Copiază
ai-card-again = Încearcă din nou
ai-card-close = Închide
ai-card-open-settings = Deschide Setări
# { $provider }: a company ("Anthropic") or a service's address.
ai-card-notice = Conversația va fi trimisă către { $provider }, conform condițiilor sale. Veți fi întrebat o singură dată.
ai-card-continue = Continuă
ai-card-cancel = Anulează
ai-menu-summarize = Rezumă
ai-menu-translate = Traduce mesajul
ai-menu-translate-to = Traduce în…
ai-language-search = Caută limbi
# The last row of the list of languages while the search names none of them:
# { $language } is what was typed, used as the language.
ai-menu-translate-typed = Traduce în „{ $language }”
ai-review-go = Generează

## The composer's writing help: ⌘J's menu and the card above the message

ai-compose-tip = Ajutor la scriere
ai-menu-write = Scrie…
ai-menu-tone = Schimbă tonul…
ai-menu-ask = Modifică…
ai-menu-back = Înapoi
ai-action-write = Scrie
ai-action-reply = Răspunde
ai-action-improve = Îmbunătățește
ai-action-fix-grammar = Corectează gramatica
ai-action-shorten = Scurtează
ai-action-expand = Extinde
ai-action-ask = Modifică
ai-tone-friendlier = Mai prietenos
ai-tone-more-formal = Mai formal
ai-tone-more-direct = Mai direct
ai-tone-more-confident = Mai sigur pe sine
ai-card-title = Ajutor la scriere
ai-ask-write = Ce ar trebui să spună?
ai-ask-ask = Ce ar trebui schimbat?
# { $provider }: a company ("Anthropic") or a service's address.
ai-review-notice = Ce ați scris, împreună cu conversația la care răspundeți, va fi trimis către { $provider }, conform condițiilor sale. Veți fi întrebat o singură dată.
# The same, with Settings › AI › Write like me on.
ai-review-notice-voice = Ce ați scris, conversația la care răspundeți și până la 10 e-mailuri trimise anterior, ca exemple de cum scrieți, vor fi trimise către { $provider }, conform condițiilor sale. Veți fi întrebat o singură dată.
ai-review-nothing = Scrieți mai întâi ceva sau selectați textul de modificat.
ai-review-replace = Înlocuiește
ai-review-insert = Inserează
ai-review-apply-tip = Pune în mesaj
ai-review-stop = Oprește
ai-review-discard = Renunță

## Fix grammar, in the message itself: the bar over it, and each correction's own box

ai-fix-word = O corectură
ai-fix-working = Se corectează…
ai-fix-previous = Corectura anterioară
ai-fix-next = Corectura următoare
ai-fix-original = Original
ai-fix-reject = Respinge
ai-fix-accept = Acceptă
ai-fix-accepted = Corecturi acceptate
ai-fix-rejected = Textul dvs. a fost restabilit
ai-fix-none = Nu s-au găsit greșeli
ai-fix-put-back = Restabilește
ai-fix-correct = Corectează
ai-fix-count = { $count ->
    [one] { $count } corectură
    [few] { $count } corecturi
    *[other] { $count } de corecturi
}

# The same, once writing help changed the message any other way (shorter, as asked, translated)
ai-edit-word = O modificare
ai-edit-previous = Modificarea anterioară
ai-edit-next = Modificarea următoare
ai-edit-accepted = Modificări acceptate
ai-edit-none = Nimic de modificat
ai-edit-count = { $count ->
    [one] { $count } modificare
    [few] { $count } modificări
    *[other] { $count } de modificări
}

## What went wrong (`AiError`)

ai-error-not-set-up = Ajutorul la scriere nu este încă configurat: alegeți un furnizor și un model în Setări › AI.
ai-error-bad-endpoint = Adresa nu poate fi folosită. Folosiți https:// sau http:// doar pe acest { -device }.
ai-error-unreachable = Nu a răspuns nimic. Rulează modelul și sunteți online?
ai-error-unauthorized = Cheia sau conectarea a fost refuzată.
ai-error-rate-limited = Furnizorul este ocupat sau ați atins limita planului. Încercați din nou mai târziu.
ai-error-no-such-model = Modelul nu este disponibil. Alegeți altul în Setări › AI.
ai-error-too-long = Este prea lung pentru acest model.
ai-error-provider = Furnizorul nu a putut răspunde de data aceasta.
ai-error-bad-answer = Răspunsul nu a putut fi citit.
ai-error-cli-missing = Programul nu este instalat unde îl caută Nimbra.
ai-error-cli-signed-out = Nu este conectat. Deschideți-l într-un terminal și conectați-vă mai întâi.
ai-error-tool-refused = A încercat să folosească un instrument, așa că Nimbra l-a oprit.
ai-error-cli-outdated = Această versiune este prea veche pentru Nimbra. Actualizați-o, apoi încercați din nou.
ai-error-cli-extras = Are configurate hooks sau servere MCP, care ar putea rula înainte ca Nimbra să le poată opri. Eliminați-le sau alegeți alt furnizor.
ai-error-timed-out = Niciun răspuns la timp.
ai-error-cancelled = Oprit.

## An answer stopped at the limit (Settings › AI) before it was finished

# { $limit }: the limit in tokens, its thousands grouped ("10,000"); always a round number of thousands.
ai-limit-reached = Răspunsul a atins limita de { $limit } de tokenuri și s-a oprit înainte să fie gata.
ai-limit-change = Schimbă limita

## The panel beside the mail (ask_panel.rs)

ask-title = Întreabă
ask-placeholder = Un e-mail de găsit, o întrebare…
# The field once something was asked: a correction ("no, the whole year") or another question.
ask-placeholder-next = Precizați sau întrebați altceva…
# Over questions about the email that is open. { $subject }: its subject.
ask-about-open = Despre „{ $subject }”
# Over questions about every email.
ask-about-all = În toate e-mailurile
ask-new = Conversație nouă
ask-send = Întreabă
ask-stopped = Oprit.
ask-suggest-find = Găsește facturile de luna trecută
ask-suggest-week = Ce a venit important săptămâna aceasta?
ask-suggest-todo = Ce trebuie să fac?
ask-suggest-reply = Pregătește un răspuns
ask-needs-model = Alegeți în Setări › AI modelul care răspunde.
# { $provider }: a company ("Anthropic") or a service's address.
ask-notice = Întrebările dumneavoastră vor fi trimise către { $provider }, conform termenilor acestuia. Dacă trebuie citite e-mailuri pentru a răspunde, vor fi trimise și ele acolo. Veți fi întrebat o singură dată.
ask-replying = Răspunsul este deschis. Textul propus se scrie acolo: citiți-l înainte de a-l trimite.
ask-reply-busy = Terminați sau închideți mai întâi mesajul pe care îl scrieți.
# The model's answer could not be used.
ask-unclear = Modelul nu a înțeles. Încercați din nou sau spuneți altfel.
ask-looking = Se caută…
ask-found = { $n ->
    [one] { $count } e-mail găsit. Este în listă.
    [few] { $count } e-mailuri găsite. Sunt în listă.
   *[other] { $count } de e-mailuri găsite. Sunt în listă.
}
ask-found-about = E-mailuri găsite: aproximativ { $count }. Sunt în listă.
ask-found-none = Niciun e-mail găsit.
ask-wider-dates = Caută la orice dată
ask-wider-words = Caută fără cuvinte
ask-read = { $count ->
    [0] Niciun e-mail citit de AI
    [one] { $count } e-mail citit de AI
    [few] { $count } e-mailuri citite de AI
   *[other] { $count } de e-mailuri citite de AI
}
# When not all that was found was read. { $found }: how many were found.
ask-read-of = E-mailuri citite de AI: { $count } din { $found } găsite
# { $found }: how many were counted, and there are more.
ask-read-of-more = E-mailuri citite de AI: { $count } din peste { $found } găsite
# A button: has the AI read { $count } more of the emails found, and answer again.
ask-read-more = Citește încă { $count }
# A button: opens a reply to { $name }, who wrote the email the answer comes from.
ask-reply-to = Răspunde: { $name }
# { $provider }: the company whose model was asked, such as Anthropic.
ask-sealed = { $count ->
    [one] Un e-mail găsit este criptat și nu a fost trimis către { $provider }. Răspunsul poate fi incomplet.
    [few] { $count } e-mailuri găsite sunt criptate și nu au fost trimise către { $provider }. Răspunsul poate fi incomplet.
   *[other] { $count } de e-mailuri găsite sunt criptate și nu au fost trimise către { $provider }. Răspunsul poate fi incomplet.
}
# { $what }: what was looked for, as the ask-with- messages say it: "from Orange, “invoice”".
ask-step-searched = Căutare: { $what }
ask-step-read = Se citește „{ $subject }”
ask-with-word = „{ $word }”
ask-with-from = de la { $who }
ask-with-to = către { $who }
ask-with-person = cu { $who }
ask-with-subject = subiect „{ $word }”
ask-with-attachment = cu un atașament
ask-with-since = din { $day }
ask-with-before = înainte de { $day }
ask-with-not = nu { $what }
ask-with-or = sau
