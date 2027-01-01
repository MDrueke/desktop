## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } samtale
       *[other] { $n } samtaler
    }
# Everything was as the action would set it.
quick-nothing = { $name }: ingenting å endre.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } ble stående som den var: { $why }.
       *[other] { $n } ble stående som de var: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
       *[other] { $accounts } har ingen mappe med navnet «{ $folder }»
    }
quick-no-tag =
    { $count ->
       *[other] { $accounts } har ikke etiketten «{ $tag }»
    }
quick-not-connected =
    { $count ->
       *[other] { $accounts } er ikke tilkoblet
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] mappene i { $accounts } er ikke kjent ennå, åpne kontoen én gang
       *[other] mappene i { $accounts } er ikke kjent ennå, åpne hver konto én gang
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = i Utkast, Søppelpost eller Papirkurv
# Reminders are kept with the mail on this computer.
quick-no-reminders = e-posten som er lagret på denne { -device }, kan ikke åpnes, så ingenting ville hentet dem tilbake
# Several account names.
quick-two = { $one } og { $two }
quick-more = { $one }, { $two } og { $n } til

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Ny
quick-edit = Rediger
quick-delete = Slett
quick-delete-question = Slette «{ $name }»?
# The page's title.
quick-title-new = Ny hurtighandling
quick-title-edit = Rediger hurtighandling
quick-name = Navn
# An example of a name.
quick-name-placeholder = Nyhetsbrev
quick-key = Tast
quick-key-detail = Virker på den åpne samtalen eller de valgte samtalene.
quick-key-clear = Fjern tasten
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } brukes nå av { $names }. Når du lagrer, overtas tasten.
# The heading over the steps below.
quick-steps = Trinn
quick-step-read = Lest eller ulest
quick-step-star = Stjerne
quick-step-add-tags = Legg til etiketter
quick-step-remove-tags = Fjern etiketter
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Påminn meg
quick-no-reminder = Ingen påminnelse
quick-remind-detail = Samtalen forlater innboksen og kommer tilbake da.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Slumre: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Deretter
# A step's options; the first leaves the conversation as it is.
quick-as-is = La være uendret
quick-mark-read = Marker som lest
quick-mark-unread = Marker som ulest
quick-star-on = Stjernemerk
quick-star-off = Fjern stjerne
quick-choose-tag = Velg en etikett…
quick-no-tags = Ingen etiketter ennå
quick-all-tags = Ingen andre etiketter
# The ✕ on a tag in the list.
quick-tag-off = Ta «{ $tag }» av listen
quick-then-stay = La den ligge
quick-then-archive = Arkiver
quick-then-move = Flytt
quick-folder = Mappe
quick-folder-detail = Finnes etter navnet i hver samtales egen konto.
quick-choose-folder = Velg mappe…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Finnes ikke i noen konto nå: { $names }
quick-save = Lagre
quick-needs = Den trenger et navn og minst ett trinn.
# Its steps in a line, under its name.
quick-sum-add = Legg til { $tags }
quick-sum-remove = Fjern { $tags }
quick-sum-move = Flytt til { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Flere i Innstillinger › Snarveier
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Rediger hurtighandlinger…

quick-step-copy = Kopier også til
quick-copy-detail = En ekstra kopi, uansett hvor samtalen selv havner.
quick-no-copy = Ingen kopi
quick-sum-copy = Kopier til { $folder }
quick-one-folder = hos { $accounts } kan en e-post bare ligge i én mappe, så en kopi ville flyttet den
quick-step-save = Lagre vedlegg i
quick-save-detail = Aller først; Angre lar filene bli der.
quick-save-off = Ikke lagre
quick-save-gone = Finnes ikke på denne datamaskinen nå: { $folder }
quick-sum-save = Lagre vedlegg i { $folder }
quick-saving = { $name }: lagrer vedlegg…
quick-saved = Filer lagret i { $folder }: { $n }. Angre lar dem bli der.
quick-saved-before = Vedleggene er allerede i { $folder }.
quick-no-files = Ingen vedlegg å lagre.
quick-saved-only = Listen endret seg i mellomtiden, så de andre trinnene ble ikke utført.
quick-no-save-folder = mappen «{ $folder }» kan ikke nås
quick-not-saved = «{ $file }» kunne ikke lagres ({ $error })
quick-not-read = vedleggene kunne ikke leses ({ $error })
quick-locked = kryptert og kan ikke åpnes her
