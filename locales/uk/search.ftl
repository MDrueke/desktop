# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = НЕЩОДАВНІ
search-tips = ПОРАДИ З ПОШУКУ
search-people = ЛЮДИ
search-conversations = РОЗМОВИ
search-places = ПАПКИ Й МІТКИ

# Empties the list of recent searches.
search-clear-recent = Очистити все
search-forget-recent = Вилучити з нещодавніх

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = Від когось
search-tip-subject = У темі
search-tip-in = У папці або мітці
search-tip-attachment = З вкладеннями
search-tip-note = З нотаткою
search-tip-unread = Лише непрочитані
search-tip-after = Від дати: 2026, 2026-03-15, березень 2026
search-tip-combine = Виключити слово або знайти будь-яке з двох
search-tip-combine-words = -слово  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Усі результати для «{ $query }»
# Tooltip on a person found.
search-person-tip = Усе листування з цією людиною

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = Немає результатів для «{ $query }»

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Переглянути 1 результат для «{ $query }»
search-see-count =
    { $n ->
        [one] Переглянути всі { $count } результат для «{ $query }»
        [few] Переглянути всі { $count } результати для «{ $query }»
        [many] Переглянути всі { $count } результатів для «{ $query }»
       *[other] Переглянути всі { $count } результату для «{ $query }»
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Переглянути всі приблизно { $count } результат для «{ $query }»
        [few] Переглянути всі приблизно { $count } результати для «{ $query }»
        [many] Переглянути всі приблизно { $count } результатів для «{ $query }»
       *[other] Переглянути всі приблизно { $count } результату для «{ $query }»
    }
search-see-all = Переглянути всі результати для «{ $query }»

search-nothing-yet = Тут поки нічого. Натисніть Return, щоб побачити всі результати.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Усі облікові записи
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Шукати в усій пошті
search-searching = Пошук у пошті
search-clear = Очистити

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Навігація
search-hint-open = Відкрити
search-hint-account = Обліковий запис
search-hint-close = Закрити
search-trash-and-spam = Кошик і спам
search-trash-and-spam-tip = Шукати також у кошику та спамі

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Шукати в пошті
search-results-a11y = Результати
search-count-a11y =
    { $n ->
        [one] Знайдено { $n } розмову
        [few] Знайдено { $n } розмови
        [many] Знайдено { $n } розмов
       *[other] Знайдено { $n } розмови
    }
