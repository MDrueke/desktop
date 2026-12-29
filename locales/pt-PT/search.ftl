# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = RECENTES
search-tips = SUGESTÕES DE PESQUISA
search-people = PESSOAS
search-conversations = CONVERSAS
search-places = PASTAS E ETIQUETAS

# Empties the list of recent searches.
search-clear-recent = Limpar tudo
search-forget-recent = Remover dos recentes

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = De alguém
search-tip-subject = No assunto
search-tip-in = Numa pasta ou etiqueta
search-tip-attachment = Com anexos
search-tip-note = Com uma nota
search-tip-unread = Só não lidas
search-tip-after = A partir de uma data: 2026, 2026-03-15, março 2026
search-tip-combine = Excluir uma palavra ou encontrar qualquer uma
search-tip-combine-words = -palavra  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Todos os resultados para “{ $query }”
# Tooltip on a person found.
search-person-tip = Todo o e-mail trocado com esta pessoa

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = Sem resultados para “{ $query }”

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Ver o único resultado para “{ $query }”
search-see-count =
    { $n ->
        [one] Ver { $count } resultado para “{ $query }”
       *[other] Ver os { $count } resultados para “{ $query }”
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Ver cerca de { $count } resultado para “{ $query }”
       *[other] Ver cerca de { $count } resultados para “{ $query }”
    }
search-see-all = Ver todos os resultados para “{ $query }”

search-nothing-yet = Ainda não há nada aqui. Prima Return para ver todos os resultados.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Todas as contas
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Pesquisar em todo o correio
search-searching = A pesquisar no correio
search-clear = Limpar

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Navegar
search-hint-open = Abrir
search-hint-account = Conta
search-hint-close = Fechar
search-trash-and-spam = Lixo e spam
search-trash-and-spam-tip = Pesquisar também no lixo e no spam

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Pesquisar no correio
search-results-a11y = Resultados
search-count-a11y =
    { $n ->
        [one] { $n } conversa encontrada
       *[other] { $n } conversas encontradas
    }
