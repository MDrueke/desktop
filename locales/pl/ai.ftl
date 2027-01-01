# Writing help: the user's own model (on this computer, their API key, or their installed
# Claude Code or Codex) summarizing, translating and editing mail. Settings › AI, the
# reader's card, and what went wrong.

## Where requests go

ai-provider-local = Na tym { -device }
ai-provider-anthropic = API Anthropic
ai-provider-openai = API OpenAI
ai-provider-gemini = API Gemini
ai-provider-custom = Inna usługa
ai-provider-claude-code = Claude Code
ai-provider-codex = Codex
ai-provider-antigravity = Antigravity
# The card's line naming where it ran, before the model: "On this Mac · qwen3.5:9b".
ai-source-local = Na tym { -device }

## Settings › AI

settings-tab-ai = AI
settings-ai-on = Pomoc w pisaniu
settings-ai-on-detail = Podsumowania, tłumaczenia i poprawki od wybranego przez ciebie modelu. Nimbra nie ma własnego serwera: zapytania trafiają tylko tam, gdzie wskażesz.
settings-ai-missing-model = Wybierz model poniżej. Do tego czasu Pomoc w pisaniu pozostaje ukryta w poczcie.
settings-ai-missing-key = Dodaj poniżej swój klucz API. Do tego czasu Pomoc w pisaniu pozostaje ukryta w poczcie.
settings-ai-missing-program = Program nie jest zainstalowany tam, gdzie szuka go Nimbra. Zainstaluj go i zaloguj się albo wybierz innego dostawcę. Do tego czasu Pomoc w pisaniu pozostaje ukryta w poczcie.
settings-ai-missing-address = Tego adresu nie można użyć: wymaga https albo zwykłego http do localhost. Dopóki nie zostanie poprawiony, Pomoc w pisaniu pozostaje ukryta w poczcie.
settings-ai-provider = Dokąd trafiają zapytania
settings-ai-provider-label = Dostawca
settings-ai-stays-local = Zostaje na tym { -device }: twoja poczta nigdzie nie jest wysyłana.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-sends-to = Wysyła pocztę, o którą pytasz, i e-maile, które Nimbra znajdzie, by odpowiedzieć na twoje pytania, do: { $provider }, na jego warunkach.
settings-ai-voice = Pisz jak ja
settings-ai-voice-detail-local = Pokazuje modelowi do 10 wysłanych przez ciebie e-maili, żeby jego teksty brzmiały jak twoje. Zostają na tym { -device }.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-voice-detail = Pokazuje modelowi do 10 wysłanych przez ciebie e-maili, żeby jego teksty brzmiały jak twoje. Są wysyłane z twoją prośbą do: { $provider }.
settings-ai-address = Adres
settings-ai-address-local-detail = Adres, pod którym Ollama, LM Studio, llama.cpp lub Jan nasłuchuje na tym { -device }.
settings-ai-address-detail = Adres usługi zgodny z OpenAI, zaczynający się od https://.
settings-ai-address-invalid = Użyj adresu https:// albo http:// na tym { -device }.
settings-ai-detecting = Szukam Ollamy i LM Studio…
# { $runtimes }: the names of what answered, "Ollama, LM Studio".
settings-ai-detected = Działa teraz: { $runtimes }
settings-ai-detected-none = Pod zwykłymi adresami nic nie działa.
settings-ai-install-hint = Zainstaluj Ollamę lub LM Studio, a potem pobierz model, na przykład qwen3.5:9b lub gemma4:12b.
settings-ai-key = Klucz API
settings-ai-key-placeholder = Wklej swój klucz API
settings-ai-key-detail = Zapisywany do { -secrets }, nigdy więcej nie jest wyświetlany.
settings-ai-key-optional = Tylko jeśli usługa go wymaga. Zapisywany do { -secrets }.
settings-ai-key-saved = Zapisano do { -secrets }.
settings-ai-key-elsewhere = Zapisany klucz jest dla { $address } i nie jest wysyłany do tej usługi. Wklej klucz tej usługi, jeśli go wymaga.
settings-ai-key-save = Zapisz
settings-ai-key-forget = Zapomnij
settings-ai-model = Model
settings-ai-model-default = Domyślny
settings-ai-model-detail = Modele, które oferuje ci ten dostawca.
settings-ai-models-loading = Wczytywanie modeli…
settings-ai-models-unavailable = Brak modeli
settings-ai-models-none = Nie oferuje żadnych modeli.
settings-ai-models-none-local = Nie ma jeszcze modeli. Pobierz jakiś, a potem kliknij Odśwież.
settings-ai-models-no-runtime = Nic nie działa. Uruchom Ollamę lub LM Studio, a potem kliknij Odśwież.
settings-ai-models-no-key = Najpierw zapisz swój klucz API.
settings-ai-models-refused = Klucz został odrzucony.
settings-ai-refresh = Odśwież
settings-ai-limit = Limit długości odpowiedzi
settings-ai-limit-detail = Najwięcej, ile model może napisać w jednej odpowiedzi, w tokenach, łącznie z jego rozumowaniem. Zwiększ go, jeśli odpowiedzi urywają się przed końcem.
settings-ai-cli-program = Program
settings-ai-cli-missing = Nie znaleziono. Zainstaluj go i zaloguj się, a potem otwórz to ponownie.
settings-ai-cli-model-detail = Domyślny to model wybrany przez Claude Code. Pozostałe to zawsze jego najnowsze modele danego rodzaju.
settings-ai-codex-model-detail = Model, który wybiera dla ciebie Codex.
settings-ai-claude-code-note = Działa przez twoje Claude Code, w ramach twojego planu Claude i na warunkach Anthropic. Nimbra nigdy nie odczytuje twoich danych logowania i nie daje mu żadnych narzędzi.
settings-ai-codex-note = Działa przez twój Codex, w ramach twojego planu ChatGPT lub klucza i na warunkach OpenAI. Nimbra nigdy nie odczytuje twoich danych logowania i zatrzymuje go, gdy próbuje użyć narzędzia.
settings-ai-gemini-note = Klucz zdobędziesz w Google AI Studio, z projektu Cloud z włączonymi płatnościami. W bezpłatnym planie Google to, co wysyłasz, może służyć do ulepszania produktów Google i być czytane przez jego weryfikatorów.
settings-ai-antigravity-model-detail = Modele, które oferuje twój Antigravity. Domyślny to ten, który wybiera sam.
settings-ai-antigravity-note = Działa przez twój Antigravity, w ramach twojego konta Google lub klucza i na warunkach Google. Nimbra nigdy nie odczytuje twoich danych logowania i zatrzymuje go, gdy próbuje użyć narzędzia. Wymaga wersji 1.5.1 lub nowszej.
settings-ai-try = Wypróbuj
settings-ai-try-detail = Poprawia krótkie zdanie, aby sprawdzić, czy odpowiada.
settings-ai-try-button = Wypróbuj
settings-ai-try-running = Pytam…
# { $answer }: the model's answer.
settings-ai-try-worked = Działa: „{ $answer }”
settings-ai-facts = Jak to działa
settings-ai-fact-server = Nimbra nie ma usługi AI ani serwera pośredniczącego: łączy się prosto z wybranym przez ciebie dostawcą, przy użyciu twojego klucza lub logowania.
settings-ai-fact-review = Model niczego nie wysyła, nie przenosi ani nie zmienia. Najpierw widzisz każdą odpowiedź i decydujesz, co zachować.
settings-ai-fact-tools = Modele dostają tekst, o który pytasz, albo e-maile, które Nimbra znajdzie, by odpowiedzieć na twoje pytanie, i nic więcej: żadnych narzędzi ani plików.

## The reader's card

ai-card-summary = Podsumowanie
# { $language }: the language's own name, "Deutsch".
ai-card-translation = Tłumaczenie · { $language }
ai-card-thinking = Myślę…
# After the model's name, on an answer written like the user's own emails ("Haiku · like 8 of your emails").
ai-card-voice = { $count ->
    [one] na wzór { $count } twojego e-maila
    [few] na wzór { $count } twoich e-maili
    [many] na wzór { $count } twoich e-maili
   *[other] na wzór { $count } twoich e-maili
}
ai-card-copy = Kopiuj
ai-card-again = Spróbuj ponownie
ai-card-close = Zamknij
ai-card-open-settings = Otwórz Ustawienia
# { $provider }: a company ("Anthropic") or a service's address.
ai-card-notice = Ten wątek zostanie wysłany do: { $provider }, na jego warunkach. Zapytamy o to tylko raz.
ai-card-continue = Kontynuuj
ai-card-cancel = Anuluj
ai-menu-summarize = Podsumuj
ai-menu-translate = Przetłumacz wiadomość
ai-menu-translate-to = Przetłumacz na…
ai-language-search = Szukaj języków
# The last row of the list of languages while the search names none of them:
# { $language } is what was typed, used as the language.
ai-menu-translate-typed = Przetłumacz na: „{ $language }”
ai-review-go = Dalej

## The composer's writing help: ⌘J's menu and the card above the message

ai-compose-tip = Pomoc w pisaniu
ai-menu-write = Napisz…
ai-menu-tone = Zmień ton…
ai-menu-ask = Zmień…
ai-menu-back = Wstecz
ai-action-write = Napisz
ai-action-reply = Odpowiedz
ai-action-improve = Ulepsz
ai-action-fix-grammar = Popraw gramatykę
ai-action-shorten = Skróć
ai-action-expand = Rozwiń
ai-action-ask = Zmień
ai-tone-friendlier = Przyjaźniej
ai-tone-more-formal = Bardziej formalnie
ai-tone-more-direct = Bardziej bezpośrednio
ai-tone-more-confident = Pewniej
ai-card-title = Pomoc w pisaniu
ai-ask-write = Co ma być napisane?
ai-ask-ask = Co zmienić?
# { $provider }: a company ("Anthropic") or a service's address.
ai-review-notice = Twój tekst i wątek, na który odpowiadasz, zostaną wysłane do: { $provider }, na jego warunkach. Zapytamy o to tylko raz.
# The same, with Settings › AI › Write like me on.
ai-review-notice-voice = Twój tekst, wątek, na który odpowiadasz, i do 10 wysłanych wcześniej e-maili jako przykłady tego, jak piszesz, zostaną wysłane do: { $provider }, na jego warunkach. Zapytamy o to tylko raz.
ai-review-nothing = Najpierw coś napisz albo zaznacz tekst do zmiany.
ai-review-replace = Zastąp
ai-review-insert = Wstaw
ai-review-apply-tip = Wstaw do wiadomości
ai-review-stop = Zatrzymaj
ai-review-discard = Odrzuć

## Fix grammar, in the message itself: the bar over it, and each correction's own box

ai-fix-word = Poprawka
ai-fix-working = Poprawianie…
ai-fix-previous = Poprzednia poprawka
ai-fix-next = Następna poprawka
ai-fix-original = Oryginał
ai-fix-reject = Odrzuć
ai-fix-accept = Zaakceptuj
ai-fix-accepted = Poprawki zaakceptowane
ai-fix-rejected = Przywrócono Twój tekst
ai-fix-none = Nie znaleziono błędów
ai-fix-put-back = Przywróć
ai-fix-correct = Popraw
ai-fix-count = { $count ->
    [one] { $count } poprawka
    [few] { $count } poprawki
    [many] { $count } poprawek
    *[other] { $count } poprawki
}

# The same, once writing help changed the message any other way (shorter, as asked, translated)
ai-edit-word = Zmiana
ai-edit-previous = Poprzednia zmiana
ai-edit-next = Następna zmiana
ai-edit-accepted = Zmiany zaakceptowane
ai-edit-none = Nie ma nic do zmiany
ai-edit-count = { $count ->
    [one] { $count } zmiana
    [few] { $count } zmiany
    [many] { $count } zmian
    *[other] { $count } zmiany
}

## What went wrong (`AiError`)

ai-error-not-set-up = Pomoc w pisaniu nie jest jeszcze skonfigurowana: wybierz dostawcę i model w Ustawieniach › AI.
ai-error-bad-endpoint = Tego adresu nie można użyć. Użyj https:// albo http:// tylko na tym { -device }.
ai-error-unreachable = Nic nie odpowiedziało. Czy model działa i czy jesteś online?
ai-error-unauthorized = Klucz lub logowanie zostały odrzucone.
ai-error-rate-limited = Dostawca jest zajęty albo wyczerpano limit twojego planu. Spróbuj ponownie później.
ai-error-no-such-model = Ten model jest niedostępny. Wybierz inny w Ustawieniach › AI.
ai-error-too-long = To za długie dla tego modelu.
ai-error-provider = Dostawca nie mógł tym razem odpowiedzieć.
ai-error-bad-answer = Nie udało się odczytać odpowiedzi.
ai-error-cli-missing = Program nie jest zainstalowany tam, gdzie szuka go Nimbra.
ai-error-cli-signed-out = Nie jest zalogowany. Otwórz go w terminalu i najpierw się zaloguj.
ai-error-tool-refused = Próbował użyć narzędzia, więc Nimbra go zatrzymała.
ai-error-cli-outdated = Ta wersja jest za stara dla Nimbry. Zaktualizuj ją i spróbuj ponownie.
ai-error-cli-extras = Ma skonfigurowane hooki lub serwery MCP, które mogłyby się uruchomić, zanim Nimbra je zatrzyma. Usuń je albo wybierz innego dostawcę.
ai-error-timed-out = Brak odpowiedzi na czas.
ai-error-cancelled = Zatrzymano.

## An answer stopped at the limit (Settings › AI) before it was finished

# { $limit }: the limit in tokens, its thousands grouped ("10,000"); always a round number of thousands.
ai-limit-reached = Odpowiedź osiągnęła limit { $limit } tokenów i urwała się przed końcem.
ai-limit-change = Zmień limit

## The panel beside the mail (ask_panel.rs)

ask-title = Zapytaj
ask-placeholder = E-mail do znalezienia, pytanie…
# The field once something was asked: a correction ("no, the whole year") or another question.
ask-placeholder-next = Doprecyzuj albo zapytaj o coś innego…
# Over questions about the email that is open. { $subject }: its subject.
ask-about-open = O „{ $subject }”
# Over questions about every email.
ask-about-all = W całej poczcie
ask-new = Nowa rozmowa
ask-send = Zapytaj
ask-stopped = Zatrzymano.
ask-suggest-find = Znajdź faktury z zeszłego miesiąca
ask-suggest-week = Co ważnego przyszło w tym tygodniu?
ask-suggest-todo = Co mam zrobić?
ask-suggest-reply = Przygotuj odpowiedź
ask-needs-model = Wybierz w Ustawieniach › AI model, który odpowiada.
# { $provider }: a company ("Anthropic") or a service's address.
ask-notice = Twoje pytania będą wysyłane do { $provider } na warunkach tego dostawcy. Gdy do odpowiedzi trzeba przeczytać e-maile, one też zostaną tam wysłane. To pytanie zobaczysz tylko raz.
ask-replying = Odpowiedź jest otwarta. Pojawia się w niej proponowany tekst: przeczytaj go przed wysłaniem.
ask-reply-busy = Najpierw dokończ lub zamknij wiadomość, którą piszesz.
# The model's answer could not be used.
ask-unclear = Model nie zrozumiał. Spróbuj ponownie albo powiedz to inaczej.
ask-looking = Szukam…
ask-found = { $n ->
    [one] Znaleziono { $count } e-mail. Jest na liście.
    [few] Znaleziono { $count } e-maile. Są na liście.
    [many] Znaleziono { $count } e-maili. Są na liście.
   *[other] Znaleziono { $count } e-maila. Są na liście.
}
ask-found-about = Znaleziono około { $count } e-maili. Są na liście.
ask-found-none = Nie znaleziono żadnego e-maila.
ask-wider-dates = Szukaj bez względu na datę
ask-wider-words = Szukaj bez tych słów
ask-read = { $count ->
    [0] AI nie przeczytała żadnego e-maila
    [one] { $count } e-mail przeczytany przez AI
    [few] { $count } e-maile przeczytane przez AI
    [many] { $count } e-maili przeczytanych przez AI
   *[other] { $count } e-maila przeczytane przez AI
}
# When not all that was found was read. { $found }: how many were found.
ask-read-of = Przeczytane przez AI: { $count } z { $found } znalezionych e-maili
# { $found }: how many were counted, and there are more.
ask-read-of-more = Przeczytane przez AI: { $count } z ponad { $found } znalezionych e-maili
# A button: has the AI read { $count } more of the emails found, and answer again.
ask-read-more = Przeczytaj jeszcze { $count }
# A button: opens a reply to { $name }, who wrote the email the answer comes from.
ask-reply-to = Odpowiedz: { $name }
# { $provider }: the company whose model was asked, such as Anthropic.
ask-sealed = { $count ->
    [one] { $count } znaleziony e-mail jest zaszyfrowany i nie został wysłany do { $provider }. Odpowiedź może być niepełna.
    [few] { $count } znalezione e-maile są zaszyfrowane i nie zostały wysłane do { $provider }. Odpowiedź może być niepełna.
    [many] { $count } znalezionych e-maili jest zaszyfrowanych i nie zostało wysłanych do { $provider }. Odpowiedź może być niepełna.
   *[other] { $count } znalezionego e-maila jest zaszyfrowane i nie zostało wysłane do { $provider }. Odpowiedź może być niepełna.
}
# { $what }: what was looked for, as the ask-with- messages say it: "from Orange, “invoice”".
ask-step-searched = Wyszukiwanie: { $what }
ask-step-read = Czytam „{ $subject }”
ask-with-word = „{ $word }”
ask-with-from = od { $who }
ask-with-to = do { $who }
ask-with-person = z { $who }
ask-with-subject = temat „{ $word }”
ask-with-attachment = z załącznikiem
ask-with-since = od { $day }
ask-with-before = przed { $day }
ask-with-not = nie { $what }
ask-with-or = lub
