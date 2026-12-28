# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = НЕДАВНИЕ
search-tips = ПОДСКАЗКИ
search-people = ЛЮДИ
search-conversations = ЦЕПОЧКИ
search-places = ПАПКИ И ЯРЛЫКИ

# Empties the list of recent searches.
search-clear-recent = Очистить
search-forget-recent = Убрать из недавних

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = От кого-то
search-tip-subject = В теме
search-tip-in = В папке или ярлыке
search-tip-attachment = С вложениями
search-tip-note = С заметкой
search-tip-unread = Только непрочитанные
search-tip-after = С даты: 2026, 2026-03-15, март 2026
search-tip-combine = Исключить слово или найти любое из двух
search-tip-combine-words = -слово  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Все результаты по запросу «{ $query }»
# Tooltip on a person found.
search-person-tip = Вся переписка с этим человеком

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = По запросу «{ $query }» ничего не найдено

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Показать 1 результат по запросу «{ $query }»
search-see-count =
    { $n ->
        [one] Показать все { $count } результат по запросу «{ $query }»
        [few] Показать все { $count } результата по запросу «{ $query }»
        [many] Показать все { $count } результатов по запросу «{ $query }»
       *[other] Показать все { $count } результата по запросу «{ $query }»
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Показать примерно { $count } результат по запросу «{ $query }»
        [few] Показать примерно { $count } результата по запросу «{ $query }»
        [many] Показать примерно { $count } результатов по запросу «{ $query }»
       *[other] Показать примерно { $count } результата по запросу «{ $query }»
    }
search-see-all = Показать все результаты по запросу «{ $query }»

search-nothing-yet = Здесь пока ничего нет. Нажмите Return, чтобы увидеть все результаты.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Все аккаунты
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Искать во всей почте
search-searching = Поиск в почте
search-clear = Очистить

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Навигация
search-hint-open = Открыть
search-hint-account = Аккаунт
search-hint-close = Закрыть
search-trash-and-spam = Корзина и спам
search-trash-and-spam-tip = Искать также в корзине и спаме

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Искать в почте
search-results-a11y = Результаты
search-count-a11y =
    { $n ->
        [one] Найдена { $n } цепочка
        [few] Найдено { $n } цепочки
        [many] Найдено { $n } цепочек
       *[other] Найдено { $n } цепочки
    }
