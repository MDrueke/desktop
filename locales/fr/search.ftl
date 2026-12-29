# The search panel (⌘K): sections, rows and footer.

# Section headings, drawn in capitals.
search-recent = RÉCENTES
search-tips = ASTUCES DE RECHERCHE
search-people = PERSONNES
search-conversations = CONVERSATIONS
search-places = DOSSIERS ET LIBELLÉS

# Empties the list of recent searches.
search-clear-recent = Tout effacer
search-forget-recent = Retirer des récentes

# What each search tip finds. The operator before it (from:, has:attachment) is typed
# as is and stays in English.
search-tip-from = D’une personne
search-tip-subject = Dans l’objet
search-tip-in = Dans un dossier ou un libellé
search-tip-attachment = Avec pièces jointes
search-tip-note = Avec une note
search-tip-unread = Non lus seulement
search-tip-after = À partir d’une date : 2026, 2026-03-15, mars 2026
search-tip-combine = Exclure un mot, ou trouver l’un ou l’autre
search-tip-combine-words = -mot  a OR b

# The first row once something is typed. { $query } is what was typed.
search-all-results = Tous les résultats pour « { $query } »
# Tooltip on a person found.
search-person-tip = Tous les messages échangés avec cette personne

# The first row, in place of “All results”, once the accounts said there are none.
search-no-results = Aucun résultat pour « { $query } »

# The last row, when there are more results than the panel shows. { $query } is what was
# typed; { $count } is how many results, already written with thousands separators.
search-see-one = Voir le résultat pour « { $query } »
search-see-count =
    { $n ->
        [one] Voir { $count } résultat pour « { $query } »
       *[other] Voir les { $count } résultats pour « { $query } »
    }
# When an account could only estimate how many results there are.
search-see-about =
    { $n ->
        [one] Voir environ { $count } résultat pour « { $query } »
       *[other] Voir les quelque { $count } résultats pour « { $query } »
    }
search-see-all = Voir tous les résultats pour « { $query } »

search-nothing-yet = Rien pour l’instant. Appuyez sur Entrée pour voir tous les résultats.
# The accounts searched: all of them, or one (an address).
search-all-accounts = Tous les comptes
# The ✕ on the chip of the folder or label searched: search everywhere instead.
search-everywhere = Chercher dans tout le courrier
search-searching = Recherche dans les e-mails
search-clear = Effacer

# The footer's key hints: what the keys shown beside them do.
search-hint-navigate = Naviguer
search-hint-open = Ouvrir
search-hint-account = Compte
search-hint-close = Fermer
search-trash-and-spam = Corbeille et spam
search-trash-and-spam-tip = Chercher aussi dans la corbeille et les spams

# For screen readers: the search panel and its field, its list of results, and how many
# conversations it lists, said as it changes.
search-a11y = Chercher dans le courrier
search-results-a11y = Résultats
search-count-a11y =
    { $n ->
        [one] { $n } conversation trouvée
       *[other] { $n } conversations trouvées
    }
