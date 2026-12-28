# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = RECIENTES
search-tips = CONSEJOS DE BÚSQUEDA
search-people = PERSONAS
search-conversations = CONVERSACIONES
search-places = CARPETAS Y ETIQUETAS

# Empties the list of recent searches.
search-clear-recent = Borrar todo
search-forget-recent = Quitar de recientes

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = De alguien
search-tip-subject = En el asunto
search-tip-in = En una carpeta o etiqueta
search-tip-attachment = Con adjuntos
search-tip-note = Con una nota
search-tip-unread = Solo no leídos
search-tip-after = Desde una fecha: 2026, 2026-03-15, marzo 2026
search-tip-combine = Excluir una palabra o encontrar cualquiera
search-tip-combine-words = -palabra  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Todos los resultados de «{ $query }»
# Tooltip on a person found.
search-person-tip = Todo el correo intercambiado con esta persona

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = Sin resultados de «{ $query }»

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Ver el resultado de «{ $query }»
search-see-count =
    { $n ->
        [one] Ver { $count } resultado de «{ $query }»
       *[other] Ver los { $count } resultados de «{ $query }»
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Ver aproximadamente { $count } resultado de «{ $query }»
       *[other] Ver los aproximadamente { $count } resultados de «{ $query }»
    }
search-see-all = Ver todos los resultados de «{ $query }»

search-nothing-yet = Aún no hay nada aquí. Pulsa Intro para ver todos los resultados.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Todas las cuentas
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Buscar en todo el correo
search-searching = Buscando en el correo
search-clear = Borrar

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Navegar
search-hint-open = Abrir
search-hint-account = Cuenta
search-hint-close = Cerrar
search-trash-and-spam = Papelera y spam
search-trash-and-spam-tip = Buscar también en la papelera y el spam

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Buscar en el correo
search-results-a11y = Resultados
search-count-a11y =
    { $n ->
        [one] { $n } conversación encontrada
       *[other] { $n } conversaciones encontradas
    }
