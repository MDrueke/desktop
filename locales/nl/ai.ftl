# Writing help: the user's own model (on this computer, their API key, or their installed
# Claude Code or Codex) summarizing, translating and editing mail. Settings › AI, the
# reader's card, and what went wrong.

## Where requests go

ai-provider-local = Op deze { -device }
ai-provider-anthropic = Anthropic API
ai-provider-openai = OpenAI API
ai-provider-gemini = Gemini API
ai-provider-custom = Andere dienst
ai-provider-claude-code = Claude Code
ai-provider-codex = Codex
ai-provider-antigravity = Antigravity
# The card's line naming where it ran, before the model: "On this Mac · qwen3.5:9b".
ai-source-local = Op deze { -device }

## Settings › AI

settings-tab-ai = AI
settings-ai-on = Schrijfhulp
settings-ai-on-detail = Samenvattingen, vertalingen en bewerkingen door een model dat je zelf kiest. Nimbra heeft geen eigen server: verzoeken gaan alleen naar wat je kiest.
settings-ai-missing-model = Kies hieronder een model. Tot die tijd blijft Schrijfhulp verborgen in je mail.
settings-ai-missing-key = Voeg hieronder je API-sleutel toe. Tot die tijd blijft Schrijfhulp verborgen in je mail.
settings-ai-missing-program = Het programma is niet geïnstalleerd waar Nimbra zoekt. Installeer het en meld je aan, of kies een andere aanbieder. Tot die tijd blijft Schrijfhulp verborgen in je mail.
settings-ai-missing-address = Dit adres is niet bruikbaar: het moet https zijn, of gewone http naar localhost. Tot dat is opgelost, blijft Schrijfhulp verborgen in je mail.
settings-ai-provider = Waar verzoeken heen gaan
settings-ai-provider-label = Provider
settings-ai-stays-local = Blijft op deze { -device }: je e-mail wordt nergens heen gestuurd.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-sends-to = Stuurt de e-mail waarover je iets vraagt, en de e-mails die Nimbra vindt om je vragen te beantwoorden, naar { $provider }, onder diens voorwaarden.
settings-ai-voice = Schrijven zoals ik
settings-ai-voice-detail-local = Laat het model tot 10 e-mails zien die je hebt verstuurd, zodat wat het schrijft als jou klinkt. Ze blijven op deze { -device }.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-voice-detail = Laat het model tot 10 e-mails zien die je hebt verstuurd, zodat wat het schrijft als jou klinkt. Ze worden met je verzoek naar { $provider } gestuurd.
settings-ai-address = Adres
settings-ai-address-local-detail = Waar Ollama, LM Studio, llama.cpp of Jan op deze { -device } luistert.
settings-ai-address-detail = Het OpenAI-compatibele adres van de dienst, beginnend met https://.
settings-ai-address-invalid = Gebruik een https://-adres, of een http://-adres op deze { -device }.
settings-ai-detecting = Zoeken naar Ollama en LM Studio…
# { $runtimes }: the names of what answered, "Ollama, LM Studio".
settings-ai-detected = Draait nu: { $runtimes }
settings-ai-detected-none = Er draait niets op de gebruikelijke adressen.
settings-ai-install-hint = Installeer Ollama of LM Studio en download dan een model zoals qwen3.5:9b of gemma4:12b.
settings-ai-key = API-sleutel
settings-ai-key-placeholder = Plak je API-sleutel
settings-ai-key-detail = Bewaard in { -secrets }, nooit meer getoond.
settings-ai-key-optional = Alleen als de dienst erom vraagt. Bewaard in { -secrets }.
settings-ai-key-saved = Bewaard in { -secrets }.
settings-ai-key-elsewhere = De bewaarde sleutel is voor { $address } en wordt niet naar deze dienst gestuurd. Plak de sleutel van deze dienst als die erom vraagt.
settings-ai-key-save = Bewaar
settings-ai-key-forget = Vergeet
settings-ai-model = Model
settings-ai-model-default = Standaard
settings-ai-model-detail = De modellen die deze provider je aanbiedt.
settings-ai-models-loading = Modellen laden…
settings-ai-models-unavailable = Geen modellen
settings-ai-models-none = Deze provider biedt geen modellen aan.
settings-ai-models-none-local = Nog geen modellen. Download er een en klik dan op Vernieuw.
settings-ai-models-no-runtime = Er draait niets. Start Ollama of LM Studio en klik dan op Vernieuw.
settings-ai-models-no-key = Bewaar eerst je API-sleutel.
settings-ai-models-refused = De sleutel is geweigerd.
settings-ai-refresh = Vernieuw
settings-ai-limit = Maximale antwoordlengte
settings-ai-limit-detail = Het meeste dat een model in één antwoord mag schrijven, in tokens, het nadenken inbegrepen. Verhoog het als antwoorden stoppen voordat ze af zijn.
settings-ai-cli-program = Programma
settings-ai-cli-missing = Niet gevonden. Installeer het en log in, en open dit dan opnieuw.
settings-ai-cli-model-detail = Standaard is het model dat Claude Code kiest. De andere zijn altijd de nieuwste van hun soort.
settings-ai-codex-model-detail = Het model dat Codex voor je kiest.
settings-ai-claude-code-note = Draait via je eigen Claude Code, op je Claude-abonnement en onder de voorwaarden van Anthropic. Nimbra leest je inloggegevens nooit en geeft het geen tools.
settings-ai-codex-note = Draait via je eigen Codex, op je ChatGPT-abonnement of sleutel en onder de voorwaarden van OpenAI. Nimbra leest je inloggegevens nooit en stopt het als het een tool probeert te gebruiken.
settings-ai-gemini-note = Haal een sleutel op in Google AI Studio, uit een Cloud-project met facturering aan. Op het gratis niveau van Google kan wat je verstuurt worden gebruikt om de producten van Google te verbeteren en door beoordelaars worden gelezen.
settings-ai-antigravity-model-detail = De modellen die je Antigravity aanbiedt. Standaard is het model dat het zelf kiest.
settings-ai-antigravity-note = Draait via je eigen Antigravity, op je Google-account of sleutel en onder de voorwaarden van Google. Nimbra leest je inloggegevens nooit en stopt het als het een tool probeert te gebruiken. Vereist versie 1.5.1 of nieuwer.
settings-ai-try = Probeer het
settings-ai-try-detail = Verbetert een korte zin, om te zien of het antwoordt.
settings-ai-try-button = Probeer
settings-ai-try-running = Bezig met vragen…
# { $answer }: the model's answer.
settings-ai-try-worked = Het werkt: “{ $answer }”
settings-ai-facts = Zo werkt het
settings-ai-fact-server = Nimbra heeft geen AI-dienst en geen server ertussen: het praat rechtstreeks met de provider die je kiest, met je eigen sleutel of inloggegevens.
settings-ai-fact-review = Een model verstuurt, verplaatst of wijzigt niets. Je ziet elk antwoord eerst en kiest zelf wat je houdt.
settings-ai-fact-tools = Modellen krijgen de tekst waarover je iets vraagt, of de e-mails die Nimbra vindt om je vraag te beantwoorden, en verder niets: geen tools, geen bestanden.

## The reader's card

ai-card-summary = Samenvatting
# { $language }: the language's own name, "Deutsch".
ai-card-translation = Vertaling · { $language }
ai-card-thinking = Denkt na…
# After the model's name, on an answer written like the user's own emails ("Haiku · like 8 of your emails").
ai-card-voice = { $count ->
    [one] zoals { $count } van je e-mails
   *[other] zoals { $count } van je e-mails
}
ai-card-copy = Kopieer
ai-card-again = Probeer opnieuw
ai-card-close = Sluit
ai-card-open-settings = Open Instellingen
# { $provider }: a company ("Anthropic") or a service's address.
ai-card-notice = Hiermee wordt het gesprek naar { $provider } gestuurd, onder diens voorwaarden. Dit wordt je maar één keer gevraagd.
ai-card-continue = Ga door
ai-card-cancel = Annuleer
ai-menu-summarize = Vat samen
ai-menu-translate = Vertaal bericht
ai-menu-translate-to = Vertaal naar…
ai-language-search = Zoek talen
# The last row of the list of languages while the search names none of them:
# { $language } is what was typed, used as the language.
ai-menu-translate-typed = Vertaal naar “{ $language }”
ai-review-go = Start

## The composer's writing help: ⌘J's menu and the card above the message

ai-compose-tip = Schrijfhulp
ai-menu-write = Schrijf…
ai-menu-tone = Verander toon…
ai-menu-ask = Wijzig…
ai-menu-back = Terug
ai-action-write = Schrijf
ai-action-reply = Beantwoord
ai-action-improve = Verbeter
ai-action-fix-grammar = Verbeter grammatica
ai-action-shorten = Maak korter
ai-action-expand = Breid uit
ai-action-ask = Wijzig
ai-tone-friendlier = Vriendelijker
ai-tone-more-formal = Formeler
ai-tone-more-direct = Directer
ai-tone-more-confident = Zelfverzekerder
ai-card-title = Schrijfhulp
ai-ask-write = Wat moet erin staan?
ai-ask-ask = Wat moet er veranderen?
# { $provider }: a company ("Anthropic") or a service's address.
ai-review-notice = Hiermee wordt wat je schreef, en het gesprek waarop je antwoordt, naar { $provider } gestuurd, onder diens voorwaarden. Dit wordt je maar één keer gevraagd.
# The same, with Settings › AI › Write like me on.
ai-review-notice-voice = Hiermee worden wat je schreef, het gesprek waarop je antwoordt en tot 10 e-mails die je eerder verstuurde, als voorbeelden van hoe je schrijft, naar { $provider } gestuurd, onder diens voorwaarden. Dit wordt je maar één keer gevraagd.
ai-review-nothing = Schrijf eerst iets, of selecteer de tekst die moet veranderen.
ai-review-replace = Vervang
ai-review-insert = Voeg in
ai-review-apply-tip = Zet het in het bericht
ai-review-stop = Stop
ai-review-discard = Gooi weg

## Fix grammar, in the message itself: the bar over it, and each correction's own box

ai-fix-word = Een correctie
ai-fix-working = Bezig met corrigeren…
ai-fix-previous = Vorige correctie
ai-fix-next = Volgende correctie
ai-fix-original = Origineel
ai-fix-reject = Weigeren
ai-fix-accept = Accepteren
ai-fix-accepted = Correcties geaccepteerd
ai-fix-rejected = Je tekst is terug
ai-fix-none = Geen fouten gevonden
ai-fix-put-back = Terugzetten
ai-fix-correct = Corrigeren
ai-fix-count = { $count ->
    [one] { $count } correctie
    *[other] { $count } correcties
}

# The same, once writing help changed the message any other way (shorter, as asked, translated)
ai-edit-word = Een wijziging
ai-edit-previous = Vorige wijziging
ai-edit-next = Volgende wijziging
ai-edit-accepted = Wijzigingen geaccepteerd
ai-edit-none = Niets te wijzigen
ai-edit-count = { $count ->
    [one] { $count } wijziging
    *[other] { $count } wijzigingen
}

## What went wrong (`AiError`)

ai-error-not-set-up = Schrijfhulp is nog niet ingesteld: kies een provider en een model in Instellingen › AI.
ai-error-bad-endpoint = Dat adres kan niet worden gebruikt. Gebruik https://, of http:// alleen op deze { -device }.
ai-error-unreachable = Er kwam geen antwoord. Draait het model, en ben je online?
ai-error-unauthorized = De sleutel of inloggegevens zijn geweigerd.
ai-error-rate-limited = De provider is druk of de limiet van je abonnement is bereikt. Probeer het later opnieuw.
ai-error-no-such-model = Dat model is niet beschikbaar. Kies een ander in Instellingen › AI.
ai-error-too-long = Dat is te lang voor dit model.
ai-error-provider = De provider kon deze keer niet antwoorden.
ai-error-bad-answer = Het antwoord kon niet worden gelezen.
ai-error-cli-missing = Het programma is niet geïnstalleerd waar Nimbra zoekt.
ai-error-cli-signed-out = Het is niet ingelogd. Open het in een terminal en log eerst in.
ai-error-tool-refused = Het probeerde een tool te gebruiken, dus Nimbra heeft het gestopt.
ai-error-cli-outdated = Deze versie is te oud voor Nimbra. Werk hem bij en probeer het opnieuw.
ai-error-cli-extras = Er zijn hooks of MCP-servers ingesteld, die kunnen starten voordat Nimbra ze kan stoppen. Verwijder ze, of kies een andere provider.
ai-error-timed-out = Niet op tijd een antwoord.
ai-error-cancelled = Gestopt.

## An answer stopped at the limit (Settings › AI) before it was finished

# { $limit }: the limit in tokens, its thousands grouped ("10,000"); always a round number of thousands.
ai-limit-reached = Het antwoord bereikte de limiet van { $limit } tokens en stopte voordat het af was.
ai-limit-change = Limiet wijzigen

## The panel beside the mail (ask_panel.rs)

ask-title = Vraag
ask-placeholder = Een e-mail zoeken, een vraag…
# The field once something was asked: a correction ("no, the whole year") or another question.
ask-placeholder-next = Verduidelijk, of vraag iets anders…
# Over questions about the email that is open. { $subject }: its subject.
ask-about-open = Over ‘{ $subject }’
# Over questions about every email.
ask-about-all = In al je e-mail
ask-new = Nieuw gesprek
ask-send = Vraag
ask-stopped = Gestopt.
ask-suggest-find = Zoek de facturen van vorige maand
ask-suggest-week = Wat kwam er deze week binnen dat belangrijk is?
ask-suggest-todo = Wat moet ik doen?
ask-suggest-reply = Stel een antwoord op
ask-needs-model = Kies in Instellingen › AI het model dat antwoordt.
# { $provider }: a company ("Anthropic") or a service's address.
ask-notice = Je vragen worden naar { $provider } gestuurd, volgens hun voorwaarden. Als er e-mails gelezen moeten worden om te antwoorden, worden die ook daarheen gestuurd. Dit wordt maar één keer gevraagd.
ask-replying = Het antwoord is geopend. De voorgestelde tekst komt daarin te staan: lees die voordat je verstuurt.
ask-reply-busy = Maak eerst het bericht af dat je schrijft, of sluit het.
# The model's answer could not be used.
ask-unclear = Het model begreep het niet. Probeer het opnieuw, of zeg het anders.
ask-looking = Zoeken…
ask-found = { $n ->
    [one] { $count } e-mail gevonden. Die staat in de lijst.
   *[other] { $count } e-mails gevonden. Ze staan in de lijst.
}
ask-found-about = Ongeveer { $count } e-mails gevonden. Ze staan in de lijst.
ask-found-none = Geen e-mail gevonden.
ask-wider-dates = Zoek op elke datum
ask-wider-words = Zoek zonder de woorden
ask-read = { $count ->
    [0] Geen e-mail gelezen door de AI
    [one] { $count } e-mail gelezen door de AI
   *[other] { $count } e-mails gelezen door de AI
}
# When not all that was found was read. { $found }: how many were found.
ask-read-of = Gelezen door de AI: { $count } van { $found } gevonden e-mails
# { $found }: how many were counted, and there are more.
ask-read-of-more = Gelezen door de AI: { $count } van meer dan { $found } gevonden e-mails
# A button: has the AI read { $count } more of the emails found, and answer again.
ask-read-more = Nog { $count } lezen
# A button: opens a reply to { $name }, who wrote the email the answer comes from.
ask-reply-to = Antwoord aan { $name }
# { $provider }: the company whose model was asked, such as Anthropic.
ask-sealed = { $count ->
    [one] Eén gevonden e-mail is versleuteld en is niet naar { $provider } gestuurd. Het antwoord is mogelijk onvolledig.
   *[other] { $count } gevonden e-mails zijn versleuteld en zijn niet naar { $provider } gestuurd. Het antwoord is mogelijk onvolledig.
}
# { $what }: what was looked for, as the ask-with- messages say it: "from Orange, “invoice”".
ask-step-searched = Zoekopdracht: { $what }
ask-step-read = Leest ‘{ $subject }’
ask-with-word = ‘{ $word }’
ask-with-from = van { $who }
ask-with-to = aan { $who }
ask-with-person = met { $who }
ask-with-subject = onderwerp ‘{ $word }’
ask-with-attachment = met een bijlage
ask-with-since = sinds { $day }
ask-with-before = vóór { $day }
ask-with-not = niet { $what }
ask-with-or = of
