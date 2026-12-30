# Writing help: the user's own model (on this computer, their API key, or their installed
# Claude Code or Codex) summarizing, translating and editing mail. Settings › AI, the
# reader's card, and what went wrong.
# Ukrainian: -secrets is stored in the genitive, so "in the Keychain" chooses by { $os },
# as settings.ftl does.

## Where requests go

ai-provider-local = На цьому { -device }
ai-provider-anthropic = API Anthropic
ai-provider-openai = API OpenAI
ai-provider-gemini = API Gemini
ai-provider-custom = Інший сервіс
ai-provider-claude-code = Claude Code
ai-provider-codex = Codex
ai-provider-antigravity = Antigravity
# The card's line naming where it ran, before the model: "On this Mac · qwen3.5:9b".
ai-source-local = На цьому { -device }

## Settings › AI

settings-tab-ai = ШІ
settings-ai-on = Допомога з текстом
settings-ai-on-detail = Підсумки, переклади й правки від моделі, яку ви оберете. Nimbra не має власного сервера: запити йдуть лише туди, куди ви вкажете.
settings-ai-missing-model = Виберіть модель нижче. Доти Допомога з текстом не показується в пошті.
settings-ai-missing-key = Додайте нижче свій ключ API. Доти Допомога з текстом не показується в пошті.
settings-ai-missing-program = Програму не встановлено там, де її шукає Nimbra. Установіть її та увійдіть або виберіть іншого постачальника. Доти Допомога з текстом не показується в пошті.
settings-ai-missing-address = Цю адресу не можна використати: потрібен https або звичайний http до localhost. Поки це не виправлено, Допомога з текстом не показується в пошті.
settings-ai-provider = Куди йдуть запити
settings-ai-provider-label = Постачальник
settings-ai-stays-local = Залишається на цьому { -device }: ваша пошта нікуди не надсилається.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-sends-to = Надсилає листи, про які ви питаєте, і листи, які Nimbra знаходить для відповіді на ваші запитання, до { $provider } на його умовах.
settings-ai-voice = Писати як я
settings-ai-voice-detail-local = Показує моделі до 10 надісланих вами листів, щоб її тексти звучали як ваші. Вони залишаються на цьому { -device }.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-voice-detail = Показує моделі до 10 надісланих вами листів, щоб її тексти звучали як ваші. Вони надсилаються до { $provider } разом із запитом.
settings-ai-address = Адреса
settings-ai-address-local-detail = Адреса, на якій Ollama, LM Studio, llama.cpp або Jan працює на цьому { -device }.
settings-ai-address-detail = Адреса сервісу, сумісна з OpenAI, що починається з https://.
settings-ai-address-invalid = Укажіть адресу https:// або http:// на цьому { -device }.
settings-ai-detecting = Пошук Ollama і LM Studio…
# { $runtimes }: the names of what answered, "Ollama, LM Studio".
settings-ai-detected = Зараз працює: { $runtimes }
settings-ai-detected-none = За звичними адресами нічого не працює.
settings-ai-install-hint = Установіть Ollama або LM Studio, потім завантажте модель, наприклад qwen3.5:9b або gemma4:12b.
settings-ai-key = Ключ API
settings-ai-key-placeholder = Вставте ключ API
settings-ai-key-detail = Зберігається { $os ->
        [macos] у Зв’язці ключів
        [windows] у Диспетчері облікових даних Windows
       *[linux] у в’язці ключів входу
    } і більше не показується.
settings-ai-key-optional = Лише якщо сервіс його вимагає. Зберігається { $os ->
        [macos] у Зв’язці ключів
        [windows] у Диспетчері облікових даних Windows
       *[linux] у в’язці ключів входу
    }.
settings-ai-key-saved = Збережено { $os ->
        [macos] у Зв’язці ключів
        [windows] у Диспетчері облікових даних Windows
       *[linux] у в’язці ключів входу
    }.
settings-ai-key-elsewhere = Збережений ключ належить до { $address } і цьому сервісу не надсилається. Вставте ключ цього сервісу, якщо він його вимагає.
settings-ai-key-save = Зберегти
settings-ai-key-forget = Забути
settings-ai-model = Модель
settings-ai-model-default = Стандартна
settings-ai-model-detail = Моделі, які пропонує вам цей постачальник.
settings-ai-models-loading = Завантаження моделей…
settings-ai-models-unavailable = Немає моделей
settings-ai-models-none = Моделей не пропонується.
settings-ai-models-none-local = Моделей поки немає. Завантажте модель, потім натисніть «Оновити».
settings-ai-models-no-runtime = Нічого не запущено. Запустіть Ollama або LM Studio, потім натисніть «Оновити».
settings-ai-models-no-key = Спершу збережіть ключ API.
settings-ai-models-refused = Ключ відхилено.
settings-ai-refresh = Оновити
settings-ai-limit = Обмеження довжини відповіді
settings-ai-limit-detail = Скільки модель може написати в одній відповіді, у токенах, разом з її міркуваннями. Збільште, якщо відповіді обриваються, не закінчившись.
settings-ai-cli-program = Програма
settings-ai-cli-missing = Не знайдено. Установіть програму й увійдіть, потім відкрийте це знову.
settings-ai-cli-model-detail = Стандартна: модель, яку обирає Claude Code. Інші завжди його найновіші моделі свого типу.
settings-ai-codex-model-detail = Модель, яку обирає для вас Codex.
settings-ai-claude-code-note = Працює через ваш власний Claude Code, за вашим планом Claude та на умовах Anthropic. Nimbra ніколи не читає ваші дані входу й не дає йому жодних інструментів.
settings-ai-codex-note = Працює через ваш власний Codex, за вашим планом ChatGPT або ключем та на умовах OpenAI. Nimbra ніколи не читає ваші дані входу й зупиняє його, якщо він намагається використати інструмент.
settings-ai-gemini-note = Отримайте ключ у Google AI Studio, у проєкті Cloud з увімкненою оплатою. На безкоштовному рівні Google надіслане вами може використовуватися для покращення продуктів Google і читатися його рецензентами.
settings-ai-antigravity-model-detail = Моделі, які пропонує ваш Antigravity. Стандартна: та, яку він обирає сам.
settings-ai-antigravity-note = Працює через ваш власний Antigravity, з вашим обліковим записом Google або ключем та на умовах Google. Nimbra ніколи не читає ваші дані входу й зупиняє його, якщо він намагається використати інструмент. Потрібна версія 1.5.1 або новіша.
settings-ai-try = Перевірка
settings-ai-try-detail = Виправляє коротке речення, щоб перевірити, що модель відповідає.
settings-ai-try-button = Перевірити
settings-ai-try-running = Запит…
# { $answer }: the model's answer.
settings-ai-try-worked = Працює: «{ $answer }»
settings-ai-facts = Як це працює
settings-ai-fact-server = Nimbra не має ШІ-сервісу й сервера-посередника: вона звертається напряму до обраного вами постачальника, з вашим ключем або входом.
settings-ai-fact-review = Модель нічого не надсилає, не переміщує й не змінює. Ви спершу бачите кожну відповідь і самі вирішуєте, що залишити.
settings-ai-fact-tools = Моделі отримують лише текст, про який ви питаєте, або листи, які Nimbra знаходить для відповіді на ваше запитання: жодних інструментів чи файлів.

## The reader's card

ai-card-summary = Підсумок
# { $language }: the language's own name, "Deutsch".
ai-card-translation = Переклад · { $language }
ai-card-thinking = Думає…
# After the model's name, on an answer written like the user's own emails ("Haiku · like 8 of your emails").
ai-card-voice = { $count ->
    [one] за { $count } вашим листом
    [few] за { $count } вашими листами
    [many] за { $count } вашими листами
   *[other] за { $count } вашими листами
}
ai-card-copy = Копіювати
ai-card-again = Спробувати ще раз
ai-card-close = Закрити
ai-card-open-settings = Відкрити Параметри
# { $provider }: a company ("Anthropic") or a service's address.
ai-card-notice = Розмову буде надіслано до { $provider } на його умовах. Це питається лише один раз.
ai-card-continue = Продовжити
ai-card-cancel = Скасувати
ai-menu-summarize = Підсумувати
ai-menu-translate = Перекласти лист
ai-menu-translate-to = Перекласти мовою…
ai-language-search = Пошук мов
# The last row of the list of languages while the search names none of them:
# { $language } is what was typed, used as the language.
ai-menu-translate-typed = Перекласти мовою «{ $language }»
ai-review-go = Почати

## The composer's writing help: ⌘J's menu and the card above the message

ai-compose-tip = Допомога з текстом
ai-menu-write = Написати…
ai-menu-tone = Змінити тон…
ai-menu-ask = Змінити…
ai-menu-back = Назад
ai-action-write = Написати
ai-action-reply = Відповісти
ai-action-improve = Покращити
ai-action-fix-grammar = Виправити помилки
ai-action-shorten = Скоротити
ai-action-expand = Розширити
ai-action-ask = Змінити
ai-tone-friendlier = Дружніше
ai-tone-more-formal = Офіційніше
ai-tone-more-direct = Прямолінійніше
ai-tone-more-confident = Упевненіше
ai-card-title = Допомога з текстом
ai-ask-write = Про що написати?
ai-ask-ask = Що змінити?
# { $provider }: a company ("Anthropic") or a service's address.
ai-review-notice = Ваш текст і розмову, на яку ви відповідаєте, буде надіслано до { $provider } на його умовах. Це питається лише один раз.
# The same, with Settings › AI › Write like me on.
ai-review-notice-voice = Ваш текст, розмову, на яку ви відповідаєте, і до 10 раніше надісланих листів як приклади того, як ви пишете, буде надіслано до { $provider } на його умовах. Це питається лише один раз.
ai-review-nothing = Спершу напишіть щось або виділіть текст, який треба змінити.
ai-review-replace = Замінити
ai-review-insert = Вставити
ai-review-apply-tip = Вставити в лист
ai-review-stop = Зупинити
ai-review-discard = Відхилити

## Fix grammar, in the message itself: the bar over it, and each correction's own box

ai-fix-word = Виправлення
ai-fix-working = Виправлення…
ai-fix-previous = Попереднє виправлення
ai-fix-next = Наступне виправлення
ai-fix-original = Оригінал
ai-fix-reject = Відхилити
ai-fix-accept = Прийняти
ai-fix-accepted = Виправлення прийнято
ai-fix-rejected = Ваш текст повернено
ai-fix-none = Помилок не знайдено
ai-fix-put-back = Повернути
ai-fix-correct = Виправити
ai-fix-count = { $count ->
    [one] { $count } виправлення
    [few] { $count } виправлення
    [many] { $count } виправлень
    *[other] { $count } виправлення
}

# The same, once writing help changed the message any other way (shorter, as asked, translated)
ai-edit-word = Зміна
ai-edit-previous = Попередня зміна
ai-edit-next = Наступна зміна
ai-edit-accepted = Зміни прийнято
ai-edit-none = Нічого змінювати
ai-edit-count = { $count ->
    [one] { $count } зміна
    [few] { $count } зміни
    [many] { $count } змін
    *[other] { $count } зміни
}

## What went wrong (`AiError`)

ai-error-not-set-up = Допомогу з текстом ще не налаштовано: оберіть постачальника й модель у розділі «Параметри › ШІ».
ai-error-bad-endpoint = Цю адресу не можна використати. Укажіть https:// або http:// лише на цьому { -device }.
ai-error-unreachable = Ніхто не відповів. Чи запущено модель і чи є підключення до інтернету?
ai-error-unauthorized = Ключ або вхід відхилено.
ai-error-rate-limited = Постачальник перевантажений або вичерпано ліміт вашого плану. Спробуйте пізніше.
ai-error-no-such-model = Ця модель недоступна. Оберіть іншу в розділі «Параметри › ШІ».
ai-error-too-long = Задовго для цієї моделі.
ai-error-provider = Постачальник не зміг відповісти цього разу.
ai-error-bad-answer = Не вдалося прочитати відповідь.
ai-error-cli-missing = Програму не встановлено там, де її шукає Nimbra.
ai-error-cli-signed-out = Вхід не виконано. Відкрийте програму в терміналі й спершу увійдіть.
ai-error-tool-refused = Програма спробувала використати інструмент, тому Nimbra її зупинила.
ai-error-cli-outdated = Ця версія застара для Nimbra. Оновіть її та спробуйте знову.
ai-error-cli-extras = У ньому налаштовано хуки або сервери MCP, які можуть запуститися раніше, ніж Nimbra встигне їх зупинити. Видаліть їх або виберіть іншого постачальника.
ai-error-timed-out = Відповідь не надійшла вчасно.
ai-error-cancelled = Зупинено.

## An answer stopped at the limit (Settings › AI) before it was finished

# { $limit }: the limit in tokens, its thousands grouped ("10,000"); always a round number of thousands.
ai-limit-reached = Відповідь досягла обмеження в { $limit } токенів і обірвалася, не закінчившись.
ai-limit-change = Змінити обмеження

## The panel beside the mail (ask_panel.rs)

ask-title = Запитати
ask-placeholder = Лист, який треба знайти, або запитання…
# The field once something was asked: a correction ("no, the whole year") or another question.
ask-placeholder-next = Уточніть або запитайте про інше…
# Over questions about the email that is open. { $subject }: its subject.
ask-about-open = Про лист «{ $subject }»
# Over questions about every email.
ask-about-all = В усій пошті
ask-new = Нова розмова
ask-send = Запитати
ask-stopped = Зупинено.
ask-suggest-find = Знайди рахунки за минулий місяць
ask-suggest-week = Що важливого надійшло цього тижня?
ask-suggest-todo = Що мені треба зробити?
ask-suggest-reply = Підготуй відповідь
ask-needs-model = Оберіть у розділі «Параметри › ШІ» модель, яка відповідає.
# { $provider }: a company ("Anthropic") or a service's address.
ask-notice = Ваші запитання надсилатимуться до { $provider } на умовах цього сервісу. Якщо для відповіді треба прочитати листи, їх теж буде надіслано туди. Про це запитають лише раз.
ask-replying = Відповідь відкрито. Запропонований текст з’являється в ній: прочитайте його перед надсиланням.
ask-reply-busy = Спершу завершіть або закрийте лист, який ви пишете.
# The model's answer could not be used.
ask-unclear = Модель не зрозуміла. Спробуйте ще раз або скажіть інакше.
ask-looking = Пошук…
ask-found = { $n ->
    [one] Знайдено { $count } лист. Він у списку.
    [few] Знайдено { $count } листи. Вони у списку.
    [many] Знайдено { $count } листів. Вони у списку.
   *[other] Знайдено { $count } листа. Вони у списку.
}
ask-found-about = Знайдено приблизно { $count } листів. Вони у списку.
ask-found-none = Листів не знайдено.
ask-wider-dates = Шукати за весь час
ask-wider-words = Шукати без цих слів
ask-read = { $count ->
    [0] ШІ не читав жодного листа
    [one] ШІ прочитав { $count } лист
    [few] ШІ прочитав { $count } листи
    [many] ШІ прочитав { $count } листів
   *[other] ШІ прочитав { $count } листа
}
# When not all that was found was read. { $found }: how many were found.
ask-read-of = Прочитано ШІ: { $count } із { $found } знайдених листів
# { $found }: how many were counted, and there are more.
ask-read-of-more = Прочитано ШІ: { $count } із понад { $found } знайдених листів
# A button: has the AI read { $count } more of the emails found, and answer again.
ask-read-more = Прочитати ще { $count }
# A button: opens a reply to { $name }, who wrote the email the answer comes from.
ask-reply-to = Відповісти: { $name }
# { $provider }: the company whose model was asked, such as Anthropic.
ask-sealed = { $count ->
    [one] { $count } знайдений лист зашифровано, тож його не надіслано до { $provider }. Відповідь може бути неповною.
    [few] { $count } знайдені листи зашифровано, тож їх не надіслано до { $provider }. Відповідь може бути неповною.
    [many] { $count } знайдених листів зашифровано, тож їх не надіслано до { $provider }. Відповідь може бути неповною.
   *[other] { $count } знайденого листа зашифровано, тож його не надіслано до { $provider }. Відповідь може бути неповною.
}
# { $what }: what was looked for, as the ask-with- messages say it: "from Orange, “invoice”".
ask-step-searched = Пошук: { $what }
ask-step-read = Читання «{ $subject }»
ask-with-word = «{ $word }»
ask-with-from = від { $who }
ask-with-to = кому: { $who }
ask-with-person = за участю { $who }
ask-with-subject = тема «{ $word }»
ask-with-attachment = із вкладенням
ask-with-since = з { $day }
ask-with-before = до { $day }
ask-with-not = не { $what }
ask-with-or = або
