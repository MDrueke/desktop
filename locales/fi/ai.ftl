# Writing help: the user's own model (on this computer, their API key, or their installed
# Claude Code or Codex) summarizing, translating and editing mail. Settings › AI, the
# reader's card, and what went wrong.
# Finnish: -secrets is stored in the elative ("from"), so "kept in" chooses by $os in the
# inessive, as settings-smime-keychain does.

## Where requests go

ai-provider-local = Tässä { -device }
ai-provider-anthropic = Anthropic API
ai-provider-openai = OpenAI API
ai-provider-gemini = Gemini API
ai-provider-custom = Muu palvelu
ai-provider-claude-code = Claude Code
ai-provider-codex = Codex
ai-provider-antigravity = Antigravity
# The card's line naming where it ran, before the model: "On this Mac · qwen3.5:9b".
ai-source-local = Tässä { -device }

## Settings › AI

settings-tab-ai = Tekoäly
settings-ai-on = Kirjoitusapu
settings-ai-on-detail = Tiivistelmiä, käännöksiä ja muokkauksia valitsemaltasi mallilta. Nimbralla ei ole omaa palvelinta: pyynnöt menevät vain sinne, minkä valitset.
settings-ai-missing-model = Valitse malli alta. Siihen asti Kirjoitusapu pysyy piilossa sähköpostissasi.
settings-ai-missing-key = Lisää API-avaimesi alle. Siihen asti Kirjoitusapu pysyy piilossa sähköpostissasi.
settings-ai-missing-program = Ohjelmaa ei ole asennettu sinne, mistä Nimbra sitä etsii. Asenna se ja kirjaudu sisään tai valitse toinen palveluntarjoaja. Siihen asti Kirjoitusapu pysyy piilossa sähköpostissasi.
settings-ai-missing-address = Tätä osoitetta ei voi käyttää: se tarvitsee https:n tai pelkän http:n localhostiin. Kunnes se on korjattu, Kirjoitusapu pysyy piilossa sähköpostissasi.
settings-ai-provider = Minne pyynnöt menevät
settings-ai-provider-label = Palveluntarjoaja
settings-ai-stays-local = Pysyy tässä { -device }: sähköpostiasi ei lähetetä minnekään.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-sends-to = Lähettää viestit, joista kysyt, ja viestit, jotka Nimbra löytää kysymyksiisi vastaamiseksi, palveluun { $provider } sen ehdoin.
settings-ai-voice = Kirjoita kuten minä
settings-ai-voice-detail-local = Näyttää mallille enintään 10 lähettämääsi viestiä, jotta sen tekstit kuulostavat sinulta. Ne pysyvät tässä { -device }.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-voice-detail = Näyttää mallille enintään 10 lähettämääsi viestiä, jotta sen tekstit kuulostavat sinulta. Ne lähetetään pyyntösi mukana palveluun { $provider }.
settings-ai-address = Osoite
settings-ai-address-local-detail = Osoite, jossa Ollama, LM Studio, llama.cpp tai Jan kuuntelee tässä { -device }.
settings-ai-address-detail = Palvelun OpenAI-yhteensopiva osoite, joka alkaa https://.
settings-ai-address-invalid = Käytä https://-osoitetta tai http://-osoitetta tässä { -device }.
settings-ai-detecting = Etsitään Ollamaa ja LM Studiota…
# { $runtimes }: the names of what answered, "Ollama, LM Studio".
settings-ai-detected = Käynnissä nyt: { $runtimes }
settings-ai-detected-none = Tavallisissa osoitteissa ei ole mitään käynnissä.
settings-ai-install-hint = Asenna Ollama tai LM Studio ja lataa sitten malli, kuten qwen3.5:9b tai gemma4:12b.
settings-ai-key = API-avain
settings-ai-key-placeholder = Liitä API-avaimesi
settings-ai-key-detail = Säilytetään { $os ->
        [macos] Avainnipussa
        [windows] Windowsin Tunnistetietojen hallinnassa
       *[linux] kirjautumisavainnipussa
    }, eikä sitä näytetä enää.
settings-ai-key-optional = Vain jos palvelu pyytää sellaista. Säilytetään { $os ->
        [macos] Avainnipussa
        [windows] Windowsin Tunnistetietojen hallinnassa
       *[linux] kirjautumisavainnipussa
    }.
settings-ai-key-saved = Tallennettu { $os ->
        [macos] Avainnipussa
        [windows] Windowsin Tunnistetietojen hallinnassa
       *[linux] kirjautumisavainnipussa
    }.
settings-ai-key-elsewhere = Tallennettu avain on palvelulle { $address }, eikä sitä lähetetä tälle palvelulle. Liitä tämän palvelun avain, jos se pyytää sellaista.
settings-ai-key-save = Tallenna
settings-ai-key-forget = Unohda
settings-ai-model = Malli
settings-ai-model-default = Oletus
settings-ai-model-detail = Mallit, joita tämä palveluntarjoaja tarjoaa sinulle.
settings-ai-models-loading = Ladataan malleja…
settings-ai-models-unavailable = Ei malleja
settings-ai-models-none = Palveluntarjoajalla ei ole malleja.
settings-ai-models-none-local = Ei vielä malleja. Lataa jokin ja valitse sitten Päivitä.
settings-ai-models-no-runtime = Mikään ei ole käynnissä. Käynnistä Ollama tai LM Studio ja valitse sitten Päivitä.
settings-ai-models-no-key = Tallenna ensin API-avaimesi.
settings-ai-models-refused = Avain hylättiin.
settings-ai-refresh = Päivitä
settings-ai-limit = Vastauksen pituusraja
settings-ai-limit-detail = Enintään näin paljon malli saa kirjoittaa yhteen vastaukseen, tokeneina, ajattelu mukaan lukien. Nosta rajaa, jos vastaukset loppuvat ennen kuin ne ovat valmiita.
settings-ai-cli-program = Ohjelma
settings-ai-cli-missing = Ei löytynyt. Asenna se ja kirjaudu sisään, ja avaa tämä sitten uudelleen.
settings-ai-cli-model-detail = Oletus on malli, jonka Claude Code valitsee. Muut ovat aina lajinsa uusimpia.
settings-ai-codex-model-detail = Malli, jonka Codex valitsee puolestasi.
settings-ai-claude-code-note = Toimii oman Claude Codesi kautta, Claude-tilauksellasi ja Anthropicin ehdoin. Nimbra ei koskaan lue kirjautumistasi eikä anna sille työkaluja.
settings-ai-codex-note = Toimii oman Codexisi kautta, ChatGPT-tilauksellasi tai avaimellasi ja OpenAI:n ehdoin. Nimbra ei koskaan lue kirjautumistasi ja pysäyttää sen, jos se yrittää käyttää työkalua.
settings-ai-gemini-note = Hanki avain Google AI Studiosta Cloud-projektista, jossa laskutus on käytössä. Googlen ilmaisella tasolla lähettämääsi voidaan käyttää Googlen tuotteiden parantamiseen, ja sen arvioijat voivat lukea sitä.
settings-ai-antigravity-model-detail = Mallit, joita Antigravitysi tarjoaa. Oletus on se, jonka se itse valitsee.
settings-ai-antigravity-note = Toimii oman Antigravitysi kautta, Google-tililläsi tai avaimellasi ja Googlen ehdoin. Nimbra ei koskaan lue kirjautumistasi ja pysäyttää sen, jos se yrittää käyttää työkalua. Vaatii version 1.5.1 tai uudemman.
settings-ai-try = Kokeile
settings-ai-try-detail = Korjaa lyhyen lauseen, jotta näet, että se vastaa.
settings-ai-try-button = Kokeile
settings-ai-try-running = Kysytään…
# { $answer }: the model's answer.
settings-ai-try-worked = Toimii: ”{ $answer }”
settings-ai-facts = Näin se toimii
settings-ai-fact-server = Nimbralla ei ole tekoälypalvelua eikä välissä olevaa palvelinta: se keskustelee suoraan valitsemasi palveluntarjoajan kanssa omalla avaimellasi tai kirjautumisellasi.
settings-ai-fact-review = Malli ei lähetä, siirrä tai muuta mitään. Näet jokaisen vastauksen ensin ja päätät, mitä pidät.
settings-ai-fact-tools = Mallit saavat tekstin, josta kysyt, tai viestit, jotka Nimbra löytää kysymykseesi vastaamiseksi, eivätkä mitään muuta: ei työkaluja, ei tiedostoja.

## The reader's card

ai-card-summary = Tiivistelmä
# { $language }: the language's own name, "Deutsch".
ai-card-translation = Käännös · { $language }
ai-card-thinking = Mietitään…
# After the model's name, on an answer written like the user's own emails ("Haiku · like 8 of your emails").
ai-card-voice = { $count ->
    [one] mallina { $count } viestisi
   *[other] mallina { $count } viestiäsi
}
ai-card-copy = Kopioi
ai-card-again = Yritä uudelleen
ai-card-close = Sulje
ai-card-open-settings = Avaa Asetukset
# { $provider }: a company ("Anthropic") or a service's address.
ai-card-notice = Tämä lähettää keskustelun palveluun { $provider } sen ehdoin. Tätä kysytään vain kerran.
ai-card-continue = Jatka
ai-card-cancel = Peruuta
ai-menu-summarize = Tiivistä
ai-menu-translate = Käännä viesti
ai-menu-translate-to = Käännä kielelle…
ai-language-search = Hae kieliä
# The last row of the list of languages while the search names none of them:
# { $language } is what was typed, used as the language.
ai-menu-translate-typed = Käännä kielelle ”{ $language }”
ai-review-go = Aloita

## The composer's writing help: ⌘J's menu and the card above the message

ai-compose-tip = Kirjoitusapu
ai-menu-write = Kirjoita…
ai-menu-tone = Vaihda sävyä…
ai-menu-ask = Muuta…
ai-menu-back = Takaisin
ai-action-write = Kirjoita
ai-action-reply = Vastaa
ai-action-improve = Paranna
ai-action-fix-grammar = Korjaa kielioppi
ai-action-shorten = Lyhennä
ai-action-expand = Laajenna
ai-action-ask = Muuta
ai-tone-friendlier = Ystävällisemmäksi
ai-tone-more-formal = Muodollisemmaksi
ai-tone-more-direct = Suoremmaksi
ai-tone-more-confident = Varmemmaksi
ai-card-title = Kirjoitusapu
ai-ask-write = Mitä siinä pitäisi sanoa?
ai-ask-ask = Mitä pitäisi muuttaa?
# { $provider }: a company ("Anthropic") or a service's address.
ai-review-notice = Tämä lähettää kirjoittamasi tekstin ja keskustelun, johon vastaat, palveluun { $provider } sen ehdoin. Tätä kysytään vain kerran.
# The same, with Settings › AI › Write like me on.
ai-review-notice-voice = Tämä lähettää kirjoittamasi tekstin, keskustelun, johon vastaat, ja enintään 10 aiemmin lähettämääsi viestiä esimerkkeinä kirjoitustavastasi palveluun { $provider } sen ehdoin. Tätä kysytään vain kerran.
ai-review-nothing = Kirjoita ensin jotain tai valitse muutettava teksti.
ai-review-replace = Korvaa
ai-review-insert = Lisää
ai-review-apply-tip = Lisää viestiin
ai-review-stop = Pysäytä
ai-review-discard = Hylkää

## Fix grammar, in the message itself: the bar over it, and each correction's own box

ai-fix-word = Korjaus
ai-fix-working = Korjataan…
ai-fix-previous = Edellinen korjaus
ai-fix-next = Seuraava korjaus
ai-fix-original = Alkuperäinen
ai-fix-reject = Hylkää
ai-fix-accept = Hyväksy
ai-fix-accepted = Korjaukset hyväksytty
ai-fix-rejected = Tekstisi on palautettu
ai-fix-none = Virheitä ei löytynyt
ai-fix-put-back = Palauta
ai-fix-correct = Korjaa
ai-fix-count = { $count ->
    [one] { $count } korjaus
    *[other] { $count } korjausta
}

# The same, once writing help changed the message any other way (shorter, as asked, translated)
ai-edit-word = Muutos
ai-edit-previous = Edellinen muutos
ai-edit-next = Seuraava muutos
ai-edit-accepted = Muutokset hyväksytty
ai-edit-none = Ei muutettavaa
ai-edit-count = { $count ->
    [one] { $count } muutos
    *[other] { $count } muutosta
}

## What went wrong (`AiError`)

ai-error-not-set-up = Kirjoitusapua ei ole vielä otettu käyttöön: valitse palveluntarjoaja ja malli kohdassa Asetukset › Tekoäly.
ai-error-bad-endpoint = Tätä osoitetta ei voi käyttää. Käytä https://-osoitetta, tai http://-osoitetta vain tässä { -device }.
ai-error-unreachable = Mikään ei vastannut. Onko malli käynnissä ja oletko verkossa?
ai-error-unauthorized = Avain tai kirjautuminen hylättiin.
ai-error-rate-limited = Palveluntarjoaja on kiireinen tai tilauksesi raja on täynnä. Yritä myöhemmin uudelleen.
ai-error-no-such-model = Malli ei ole käytettävissä. Valitse toinen kohdassa Asetukset › Tekoäly.
ai-error-too-long = Tämä on liian pitkä tälle mallille.
ai-error-provider = Palveluntarjoaja ei voinut vastata tällä kertaa.
ai-error-bad-answer = Vastausta ei voitu lukea.
ai-error-cli-missing = Ohjelmaa ei ole asennettu sinne, mistä Nimbra etsii.
ai-error-cli-signed-out = Siihen ei ole kirjauduttu. Avaa se päätteessä ja kirjaudu ensin sisään.
ai-error-tool-refused = Se yritti käyttää työkalua, joten Nimbra pysäytti sen.
ai-error-cli-outdated = Tämä versio on liian vanha Nimbralle. Päivitä se ja yritä sitten uudelleen.
ai-error-cli-extras = Siihen on määritetty koukkuja tai MCP-palvelimia, jotka voisivat käynnistyä ennen kuin Nimbra ehtii pysäyttää ne. Poista ne tai valitse toinen palveluntarjoaja.
ai-error-timed-out = Vastausta ei tullut ajoissa.
ai-error-cancelled = Pysäytetty.

## An answer stopped at the limit (Settings › AI) before it was finished

# { $limit }: the limit in tokens, its thousands grouped ("10,000"); always a round number of thousands.
ai-limit-reached = Vastaus saavutti { $limit } tokenin rajan ja loppui ennen kuin se oli valmis.
ai-limit-change = Muuta rajaa

## The panel beside the mail (ask_panel.rs)

ask-title = Kysy
ask-placeholder = Etsittävä viesti, kysymys…
# The field once something was asked: a correction ("no, the whole year") or another question.
ask-placeholder-next = Tarkenna tai kysy jotain muuta…
# Over questions about the email that is open. { $subject }: its subject.
ask-about-open = Viestistä ”{ $subject }”
# Over questions about every email.
ask-about-all = Kaikista viesteistäsi
ask-new = Uusi keskustelu
ask-send = Kysy
ask-stopped = Pysäytetty.
ask-suggest-find = Etsi viime kuun laskut
ask-suggest-week = Mitä tärkeää tällä viikolla on tullut?
ask-suggest-todo = Mitä minun pitää tehdä?
ask-suggest-reply = Luonnostele vastaus
ask-needs-model = Valitse vastaava malli kohdassa Asetukset › Tekoäly.
# { $provider }: a company ("Anthropic") or a service's address.
ask-notice = Kysymyksesi lähetetään palveluun { $provider } sen ehtojen mukaisesti. Jos vastaamiseen on luettava viestejä, nekin lähetetään sinne. Tätä kysytään vain kerran.
ask-replying = Vastaus on auki. Ehdotettu teksti kirjoitetaan siihen: lue se ennen kuin lähetät.
ask-reply-busy = Viimeistele tai sulje ensin viesti, jota kirjoitat.
# The model's answer could not be used.
ask-unclear = Malli ei ymmärtänyt. Yritä uudelleen tai sano se toisin.
ask-looking = Etsitään…
ask-found = { $n ->
    [one] { $count } viesti löytyi. Se on luettelossa.
   *[other] { $count } viestiä löytyi. Ne ovat luettelossa.
}
ask-found-about = Noin { $count } viestiä löytyi. Ne ovat luettelossa.
ask-found-none = Viestejä ei löytynyt.
ask-wider-dates = Etsi kaikilta päiviltä
ask-wider-words = Etsi ilman sanoja
ask-read = { $count ->
    [0] Tekoäly ei lukenut yhtään viestiä
    [one] Tekoäly luki { $count } viestin
   *[other] Tekoäly luki { $count } viestiä
}
# When not all that was found was read. { $found }: how many were found.
ask-read-of = Tekoälyn lukemat viestit: { $count } / { $found } löydettyä
# { $found }: how many were counted, and there are more.
ask-read-of-more = Tekoälyn lukemat viestit: { $count } / yli { $found } löydettyä
# A button: has the AI read { $count } more of the emails found, and answer again.
ask-read-more = Lue vielä { $count }
# A button: opens a reply to { $name }, who wrote the email the answer comes from.
ask-reply-to = Vastaa: { $name }
# { $provider }: the company whose model was asked, such as Anthropic.
ask-sealed = { $count ->
    [one] Yksi löydetty viesti on salattu, joten sitä ei lähetetty palveluun { $provider }. Vastaus voi olla puutteellinen.
   *[other] { $count } löydettyä viestiä on salattu, joten niitä ei lähetetty palveluun { $provider }. Vastaus voi olla puutteellinen.
}
# { $what }: what was looked for, as the ask-with- messages say it: "from Orange, “invoice”".
ask-step-searched = Haku: { $what }
ask-step-read = Luetaan ”{ $subject }”
ask-with-word = ”{ $word }”
ask-with-from = lähettäjä { $who }
ask-with-to = vastaanottaja { $who }
ask-with-person = osallisena { $who }
ask-with-subject = aihe ”{ $word }”
ask-with-attachment = sisältää liitteen
ask-with-since = alkaen { $day }
ask-with-before = ennen { $day }
ask-with-not = ei { $what }
ask-with-or = tai
