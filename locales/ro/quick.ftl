## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } conversație
        [few] { $n } conversații
       *[other] { $n } de conversații
    }
# Everything was as the action would set it.
quick-nothing = { $name }: nimic de schimbat.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } a rămas cum era: { $why }.
        [few] { $n } au rămas cum erau: { $why }.
       *[other] { $n } au rămas cum erau: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
        [one] { $accounts } nu are dosarul „{ $folder }”
       *[other] { $accounts } nu au dosarul „{ $folder }”
    }
quick-no-tag =
    { $count ->
        [one] { $accounts } nu are eticheta „{ $tag }”
       *[other] { $accounts } nu au eticheta „{ $tag }”
    }
quick-not-connected =
    { $count ->
        [one] { $accounts } nu este conectat
       *[other] { $accounts } nu sunt conectate
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] dosarele din { $accounts } nu sunt cunoscute încă, deschide contul o dată
       *[other] dosarele din { $accounts } nu sunt cunoscute încă, deschide fiecare cont o dată
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = în Ciorne, Spam sau Coșul de gunoi
# Reminders are kept with the mail on this computer.
quick-no-reminders = mesajele păstrate pe acest { -device } nu pot fi deschise, așa că nimic nu le-ar aduce înapoi
# Several account names.
quick-two = { $one } și { $two }
quick-more = { $one }, { $two } și încă { $n }

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Nouă
quick-edit = Editează
quick-delete = Șterge
quick-delete-question = Ștergi „{ $name }”?
# The page's title.
quick-title-new = Acțiune rapidă nouă
quick-title-edit = Editează acțiunea rapidă
quick-name = Nume
# An example of a name.
quick-name-placeholder = Buletine informative
quick-key = Tastă
quick-key-detail = Se aplică conversației deschise sau celor selectate.
quick-key-clear = Elimină tasta
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } este folosită acum de: { $names }. La salvare trece la această acțiune.
# The heading over the steps below.
quick-steps = Pași
quick-step-read = Citit sau necitit
quick-step-star = Stea
quick-step-add-tags = Adaugă etichete
quick-step-remove-tags = Elimină etichete
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Amintește-mi
quick-no-reminder = Fără memento
quick-remind-detail = Iese din Primite și revine atunci.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Amână: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Apoi
# A step's options; the first leaves the conversation as it is.
quick-as-is = Lasă neschimbat
quick-mark-read = Marchează ca citit
quick-mark-unread = Marchează ca necitit
quick-star-on = Adaugă stea
quick-star-off = Elimină steaua
quick-choose-tag = Alege o etichetă…
quick-no-tags = Nicio etichetă încă
quick-all-tags = Nicio altă etichetă
# The ✕ on a tag in the list.
quick-tag-off = Scoate „{ $tag }” din listă
quick-then-stay = Las-o unde este
quick-then-archive = Arhivează
quick-then-move = Mută
quick-folder = Dosar
quick-folder-detail = Căutat după nume în contul fiecărei conversații.
quick-choose-folder = Alege dosarul…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = În niciun cont acum: { $names }
quick-save = Salvează
quick-needs = Are nevoie de un nume și de cel puțin un pas.
# Its steps in a line, under its name.
quick-sum-add = Adaugă { $tags }
quick-sum-remove = Elimină { $tags }
quick-sum-move = Mută în { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Mai multe în Setări › Scurtături
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Editează acțiunile rapide…

quick-step-copy = Copiază și în
quick-copy-detail = O a doua copie, oriunde ajunge conversația.
quick-no-copy = Fără copie
quick-sum-copy = Copiază în { $folder }
quick-one-folder = pe { $accounts } un e-mail poate fi într-un singur dosar, deci o copie l-ar muta
quick-step-save = Salvează atașamentele în
quick-save-detail = Înainte de toate; Anulare lasă fișierele acolo.
quick-save-off = Nu salva
quick-save-gone = Nu este acum pe acest computer: { $folder }
quick-sum-save = Salvează atașamentele în { $folder }
quick-saving = { $name }: se salvează atașamentele…
quick-saved = Fișiere salvate în { $folder }: { $n }. Anulare le lasă acolo.
quick-saved-before = Atașamentele sunt deja în { $folder }.
quick-no-files = Niciun atașament de salvat.
quick-saved-only = Lista s-a schimbat între timp, așa că ceilalți pași nu au fost făcuți.
quick-no-save-folder = dosarul „{ $folder }” nu poate fi accesat
quick-not-saved = „{ $file }” nu a putut fi salvat ({ $error })
quick-not-read = atașamentele nu au putut fi citite ({ $error })
quick-locked = criptat și nu poate fi deschis aici
