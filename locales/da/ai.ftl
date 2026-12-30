# Writing help: the user's own model (on this computer, their API key, or their installed
# Claude Code or Codex) summarizing, translating and editing mail. Settings › AI, the
# reader's card, and what went wrong.

## Where requests go

ai-provider-local = På denne { -device }
ai-provider-anthropic = Anthropic API
ai-provider-openai = OpenAI API
ai-provider-gemini = Gemini API
ai-provider-custom = Anden tjeneste
ai-provider-claude-code = Claude Code
ai-provider-codex = Codex
ai-provider-antigravity = Antigravity
# The card's line naming where it ran, before the model: "On this Mac · qwen3.5:9b".
ai-source-local = På denne { -device }

## Settings › AI

settings-tab-ai = AI
settings-ai-on = Skrivehjælp
settings-ai-on-detail = Resuméer, oversættelser og redigeringer fra en model, du selv vælger. Nimbra har ingen server selv: forespørgsler går kun derhen, hvor du vælger.
settings-ai-missing-model = Vælg en model herunder. Indtil da er Skrivehjælp skjult i din mail.
settings-ai-missing-key = Tilføj din API-nøgle herunder. Indtil da er Skrivehjælp skjult i din mail.
settings-ai-missing-program = Programmet er ikke installeret, hvor Nimbra leder. Installer det og log ind, eller vælg en anden udbyder. Indtil da er Skrivehjælp skjult i din mail.
settings-ai-missing-address = Denne adresse kan ikke bruges: den skal bruge https eller almindelig http til localhost. Indtil det er rettet, er Skrivehjælp skjult i din mail.
settings-ai-provider = Hvor forespørgsler går hen
settings-ai-provider-label = Udbyder
settings-ai-stays-local = Bliver på denne { -device }: din mail sendes ingen steder hen.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-sends-to = Sender den mail, du spørger om, og de mails, Nimbra finder for at besvare dine spørgsmål, til { $provider } på deres vilkår.
settings-ai-voice = Skriv som mig
settings-ai-voice-detail-local = Viser modellen op til 10 mails, du har sendt, så det, den skriver, lyder som dig. De bliver på denne { -device }.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-voice-detail = Viser modellen op til 10 mails, du har sendt, så det, den skriver, lyder som dig. De sendes til { $provider } sammen med din anmodning.
settings-ai-address = Adresse
settings-ai-address-local-detail = Hvor Ollama, LM Studio, llama.cpp eller Jan lytter på denne { -device }.
settings-ai-address-detail = Tjenestens OpenAI-kompatible adresse, der starter med https://.
settings-ai-address-invalid = Brug en https://-adresse eller en http://-adresse på denne { -device }.
settings-ai-detecting = Leder efter Ollama og LM Studio…
# { $runtimes }: the names of what answered, "Ollama, LM Studio".
settings-ai-detected = Kører nu: { $runtimes }
settings-ai-detected-none = Intet kører på de sædvanlige adresser.
settings-ai-install-hint = Installér Ollama eller LM Studio, og hent derefter en model som qwen3.5:9b eller gemma4:12b.
settings-ai-key = API-nøgle
settings-ai-key-placeholder = Indsæt din API-nøgle
settings-ai-key-detail = Gemmes i { -secrets } og vises aldrig igen.
settings-ai-key-optional = Kun hvis tjenesten beder om en. Gemmes i { -secrets }.
settings-ai-key-saved = Gemt i { -secrets }.
settings-ai-key-elsewhere = Den gemte nøgle er til { $address } og sendes ikke til denne tjeneste. Indsæt denne tjenestes nøgle, hvis den beder om en.
settings-ai-key-save = Gem
settings-ai-key-forget = Glem
settings-ai-model = Model
settings-ai-model-default = Standard
settings-ai-model-detail = De modeller, denne udbyder tilbyder dig.
settings-ai-models-loading = Indlæser modeller…
settings-ai-models-unavailable = Ingen modeller
settings-ai-models-none = Udbyderen tilbyder ingen modeller.
settings-ai-models-none-local = Ingen modeller endnu. Hent en, og klik så på Opdater.
settings-ai-models-no-runtime = Intet kører. Start Ollama eller LM Studio, og klik så på Opdater.
settings-ai-models-no-key = Gem din API-nøgle først.
settings-ai-models-refused = Nøglen blev afvist.
settings-ai-refresh = Opdater
settings-ai-limit = Grænse for svarlængde
settings-ai-limit-detail = Det meste, en model må skrive i ét svar, i tokens, inklusive dens tænkning. Hæv den, hvis svarene stopper, før de er færdige.
settings-ai-cli-program = Program
settings-ai-cli-missing = Ikke fundet. Installér det, log ind, og åbn så dette igen.
settings-ai-cli-model-detail = Standard er den model, Claude Code vælger. De andre er altid den nyeste af deres slags.
settings-ai-codex-model-detail = Den model, Codex vælger for dig.
settings-ai-claude-code-note = Kører gennem din egen Claude Code, på dit Claude-abonnement og på Anthropics vilkår. Nimbra læser aldrig dit login og giver det ingen værktøjer.
settings-ai-codex-note = Kører gennem din egen Codex, på dit ChatGPT-abonnement eller din nøgle og på OpenAIs vilkår. Nimbra læser aldrig dit login og stopper det, hvis det prøver at bruge et værktøj.
settings-ai-gemini-note = Hent en nøgle i Google AI Studio fra et Cloud-projekt med fakturering slået til. På Googles gratis niveau kan det, du sender, bruges til at forbedre Googles produkter og læses af dets bedømmere.
settings-ai-antigravity-model-detail = De modeller, din Antigravity tilbyder. Standard er den, den selv vælger.
settings-ai-antigravity-note = Kører gennem din egen Antigravity, på din Google-konto eller nøgle og på Googles vilkår. Nimbra læser aldrig dit login og stopper det, hvis det prøver at bruge et værktøj. Kræver version 1.5.1 eller nyere.
settings-ai-try = Prøv det
settings-ai-try-detail = Retter en kort sætning for at se, om den svarer.
settings-ai-try-button = Prøv
settings-ai-try-running = Spørger…
# { $answer }: the model's answer.
settings-ai-try-worked = Det virker: “{ $answer }”
settings-ai-facts = Sådan virker det
settings-ai-fact-server = Nimbra har ingen AI-tjeneste og ingen server imellem: den taler direkte med den udbyder, du vælger, med din egen nøgle eller dit eget login.
settings-ai-fact-review = En model sender, flytter eller ændrer intet. Du ser hvert svar først og vælger, hvad du vil beholde.
settings-ai-fact-tools = Modeller får den tekst, du spørger om, eller de mails, Nimbra finder for at besvare dit spørgsmål, og intet andet: ingen værktøjer, ingen filer.

## The reader's card

ai-card-summary = Resumé
# { $language }: the language's own name, "Deutsch".
ai-card-translation = Oversættelse · { $language }
ai-card-thinking = Tænker…
# After the model's name, on an answer written like the user's own emails ("Haiku · like 8 of your emails").
ai-card-voice = { $count ->
    [one] som { $count } af dine mails
   *[other] som { $count } af dine mails
}
ai-card-copy = Kopiér
ai-card-again = Prøv igen
ai-card-close = Luk
ai-card-open-settings = Åbn Indstillinger
# { $provider }: a company ("Anthropic") or a service's address.
ai-card-notice = Dette sender samtalen til { $provider } på deres vilkår. Du bliver kun spurgt én gang.
ai-card-continue = Fortsæt
ai-card-cancel = Annuller
ai-menu-summarize = Opsummer
ai-menu-translate = Oversæt besked
ai-menu-translate-to = Oversæt til…
ai-language-search = Søg efter sprog
# The last row of the list of languages while the search names none of them:
# { $language } is what was typed, used as the language.
ai-menu-translate-typed = Oversæt til “{ $language }”
ai-review-go = Start

## The composer's writing help: ⌘J's menu and the card above the message

ai-compose-tip = Skrivehjælp
ai-menu-write = Skriv…
ai-menu-tone = Skift tone…
ai-menu-ask = Rediger…
ai-menu-back = Tilbage
ai-action-write = Skriv
ai-action-reply = Svar
ai-action-improve = Forbedr
ai-action-fix-grammar = Ret grammatik
ai-action-shorten = Forkort
ai-action-expand = Uddyb
ai-action-ask = Rediger
ai-tone-friendlier = Venligere
ai-tone-more-formal = Mere formel
ai-tone-more-direct = Mere direkte
ai-tone-more-confident = Mere selvsikker
ai-card-title = Skrivehjælp
ai-ask-write = Hvad skal der stå?
ai-ask-ask = Hvad skal ændres?
# { $provider }: a company ("Anthropic") or a service's address.
ai-review-notice = Dette sender det, du har skrevet, og samtalen, du svarer på, til { $provider } på deres vilkår. Du bliver kun spurgt én gang.
# The same, with Settings › AI › Write like me on.
ai-review-notice-voice = Dette sender det, du har skrevet, samtalen, du svarer på, og op til 10 mails, du tidligere har sendt, som eksempler på, hvordan du skriver, til { $provider } på deres vilkår. Du bliver kun spurgt én gang.
ai-review-nothing = Skriv noget først, eller marker den tekst, der skal ændres.
ai-review-replace = Erstat
ai-review-insert = Indsæt
ai-review-apply-tip = Sæt det ind i beskeden
ai-review-stop = Stop
ai-review-discard = Kassér

## Fix grammar, in the message itself: the bar over it, and each correction's own box

ai-fix-word = En rettelse
ai-fix-working = Retter…
ai-fix-previous = Forrige rettelse
ai-fix-next = Næste rettelse
ai-fix-original = Original
ai-fix-reject = Afvis
ai-fix-accept = Acceptér
ai-fix-accepted = Rettelser accepteret
ai-fix-rejected = Din tekst er tilbage
ai-fix-none = Ingen fejl fundet
ai-fix-put-back = Sæt tilbage
ai-fix-correct = Ret
ai-fix-count = { $count ->
    [one] { $count } rettelse
    *[other] { $count } rettelser
}

# The same, once writing help changed the message any other way (shorter, as asked, translated)
ai-edit-word = En ændring
ai-edit-previous = Forrige ændring
ai-edit-next = Næste ændring
ai-edit-accepted = Ændringer accepteret
ai-edit-none = Intet at ændre
ai-edit-count = { $count ->
    [one] { $count } ændring
    *[other] { $count } ændringer
}

## What went wrong (`AiError`)

ai-error-not-set-up = Skrivehjælp er ikke sat op endnu: vælg en udbyder og en model i Indstillinger › AI.
ai-error-bad-endpoint = Den adresse kan ikke bruges. Brug https://, eller kun http:// på denne { -device }.
ai-error-unreachable = Intet svarede. Kører modellen, og er du online?
ai-error-unauthorized = Nøglen eller login blev afvist.
ai-error-rate-limited = Udbyderen har travlt, eller dit abonnements grænse er nået. Prøv igen senere.
ai-error-no-such-model = Den model er ikke tilgængelig. Vælg en anden i Indstillinger › AI.
ai-error-too-long = Det er for langt til denne model.
ai-error-provider = Udbyderen kunne ikke svare denne gang.
ai-error-bad-answer = Svaret kunne ikke læses.
ai-error-cli-missing = Programmet er ikke installeret der, hvor Nimbra leder.
ai-error-cli-signed-out = Det er ikke logget ind. Åbn det i en terminal, og log ind først.
ai-error-tool-refused = Det prøvede at bruge et værktøj, så Nimbra stoppede det.
ai-error-cli-outdated = Denne version er for gammel til Nimbra. Opdater den, og prøv igen.
ai-error-cli-extras = Den har hooks eller MCP-servere sat op, som kan køre, før Nimbra kan stoppe dem. Fjern dem, eller vælg en anden udbyder.
ai-error-timed-out = Intet svar i tide.
ai-error-cancelled = Stoppet.

## An answer stopped at the limit (Settings › AI) before it was finished

# { $limit }: the limit in tokens, its thousands grouped ("10,000"); always a round number of thousands.
ai-limit-reached = Svaret nåede grænsen på { $limit } tokens og stoppede, før det var færdigt.
ai-limit-change = Skift grænse

## The panel beside the mail (ask_panel.rs)

ask-title = Spørg
ask-placeholder = En mail at finde, et spørgsmål…
# The field once something was asked: a correction ("no, the whole year") or another question.
ask-placeholder-next = Uddyb, eller spørg om noget andet…
# Over questions about the email that is open. { $subject }: its subject.
ask-about-open = Om “{ $subject }”
# Over questions about every email.
ask-about-all = I al din mail
ask-new = Ny samtale
ask-send = Spørg
ask-stopped = Stoppet.
ask-suggest-find = Find fakturaerne fra sidste måned
ask-suggest-week = Hvad er der kommet af vigtigt i denne uge?
ask-suggest-todo = Hvad skal jeg gøre?
ask-suggest-reply = Lav et udkast til et svar
ask-needs-model = Vælg modellen, der svarer, i Indstillinger › AI.
# { $provider }: a company ("Anthropic") or a service's address.
ask-notice = Dine spørgsmål sendes til { $provider } på deres vilkår. Når mails skal læses for at svare, sendes de også dertil. Du bliver kun spurgt én gang.
ask-replying = Svaret er åbent. Den foreslåede tekst skrives der: læs den, før du sender.
ask-reply-busy = Skriv først den besked færdig, du er i gang med, eller luk den.
# The model's answer could not be used.
ask-unclear = Modellen forstod det ikke. Prøv igen, eller sig det på en anden måde.
ask-looking = Søger…
ask-found = { $n ->
    [one] { $count } mail fundet. Den er på listen.
   *[other] { $count } mails fundet. De er på listen.
}
ask-found-about = Omkring { $count } mails fundet. De er på listen.
ask-found-none = Ingen mail fundet.
ask-wider-dates = Søg på alle datoer
ask-wider-words = Søg uden ordene
ask-read = { $count ->
    [0] Ingen mail læst af AI’en
    [one] { $count } mail læst af AI’en
   *[other] { $count } mails læst af AI’en
}
# When not all that was found was read. { $found }: how many were found.
ask-read-of = Læst af AI’en: { $count } af { $found } fundne mails
# { $found }: how many were counted, and there are more.
ask-read-of-more = Læst af AI’en: { $count } af mere end { $found } fundne mails
# A button: has the AI read { $count } more of the emails found, and answer again.
ask-read-more = Læs { $count } til
# A button: opens a reply to { $name }, who wrote the email the answer comes from.
ask-reply-to = Svar { $name }
# { $provider }: the company whose model was asked, such as Anthropic.
ask-sealed = { $count ->
    [one] En fundet mail er krypteret og er ikke sendt til { $provider }. Svaret kan være ufuldstændigt.
   *[other] { $count } fundne mails er krypterede og er ikke sendt til { $provider }. Svaret kan være ufuldstændigt.
}
# { $what }: what was looked for, as the ask-with- messages say it: "from Orange, “invoice”".
ask-step-searched = Søgning: { $what }
ask-step-read = Læser “{ $subject }”
ask-with-word = “{ $word }”
ask-with-from = fra { $who }
ask-with-to = til { $who }
ask-with-person = med { $who }
ask-with-subject = emne “{ $word }”
ask-with-attachment = med en vedhæftet fil
ask-with-since = siden { $day }
ask-with-before = før { $day }
ask-with-not = ikke { $what }
ask-with-or = eller
