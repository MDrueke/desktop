## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } beszélgetés
       *[other] { $n } beszélgetés
    }
# Everything was as the action would set it.
quick-nothing = { $name }: nincs mit módosítani.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } változatlan maradt: { $why }.
       *[other] { $n } változatlan maradt: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
       *[other] { $accounts } fiókban nincs „{ $folder }” mappa
    }
quick-no-tag =
    { $count ->
       *[other] { $accounts } fiókban nincs „{ $tag }” címke
    }
quick-not-connected =
    { $count ->
        [one] { $accounts } nincs csatlakoztatva
       *[other] { $accounts } nincsenek csatlakoztatva
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] { $accounts } mappái még nem ismertek, nyissa meg egyszer a fiókot
       *[other] { $accounts } mappái még nem ismertek, nyissa meg egyszer mindegyik fiókot
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = a Piszkozatokban, a Spamben vagy a Kukában
# Reminders are kept with the mail on this computer.
quick-no-reminders = az ezen a { -device } tárolt levelek nem nyithatók meg, így semmi sem hozná vissza őket
# Several account names.
quick-two = { $one } és { $two }
quick-more = { $one }, { $two } és még { $n }

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Új
quick-edit = Szerkesztés
quick-delete = Törlés
quick-delete-question = Törli ezt: „{ $name }”?
# The page's title.
quick-title-new = Új gyorsművelet
quick-title-edit = Gyorsművelet szerkesztése
quick-name = Név
# An example of a name.
quick-name-placeholder = Hírlevelek
quick-key = Billentyű
quick-key-detail = A megnyitott vagy a kijelölt beszélgetésekre hat.
quick-key-clear = Billentyű eltávolítása
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } jelenleg ehhez tartozik: { $names }. Mentéskor ez a művelet kapja meg.
# The heading over the steps below.
quick-steps = Lépések
quick-step-read = Olvasott vagy olvasatlan
quick-step-star = Csillag
quick-step-add-tags = Címkék hozzáadása
quick-step-remove-tags = Címkék eltávolítása
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Emlékeztessen
quick-no-reminder = Nincs emlékeztető
quick-remind-detail = Elhagyja a Bejövőt, és akkor visszatér.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Halasztás: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Ezután
# A step's options; the first leaves the conversation as it is.
quick-as-is = Maradjon változatlan
quick-mark-read = Megjelölés olvasottként
quick-mark-unread = Megjelölés olvasatlanként
quick-star-on = Csillagozás
quick-star-off = Csillag eltávolítása
quick-choose-tag = Címke kiválasztása…
quick-no-tags = Még nincsenek címkék
quick-all-tags = Nincs több címke
# The ✕ on a tag in the list.
quick-tag-off = „{ $tag }” levétele a listáról
quick-then-stay = Maradjon a helyén
quick-then-archive = Archiválás
quick-then-move = Áthelyezés
quick-folder = Mappa
quick-folder-detail = Név szerint keresi minden beszélgetés saját fiókjában.
quick-choose-folder = Mappa kiválasztása…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Jelenleg egyik fiókban sincs meg: { $names }
quick-save = Mentés
quick-needs = Név és legalább egy lépés szükséges.
# Its steps in a line, under its name.
quick-sum-add = Hozzáadás: { $tags }
quick-sum-remove = Eltávolítás: { $tags }
quick-sum-move = Áthelyezés ide: { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Továbbiak: Beállítások › Billentyűparancsok
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Gyorsműveletek szerkesztése…

quick-step-copy = Másolás ide is
quick-copy-detail = Egy második másolat, bárhová kerül is maga a beszélgetés.
quick-no-copy = Nincs másolat
quick-sum-copy = Másolás ide: { $folder }
quick-one-folder = itt: { $accounts }, egy e-mail csak egy mappában lehet, így a másolat áthelyezné
quick-step-save = Mellékletek mentése ide
quick-save-detail = Mindenek előtt; a visszavonás ott hagyja a fájlokat.
quick-save-off = Ne mentse
quick-save-gone = Jelenleg nincs ezen a gépen: { $folder }
quick-sum-save = Mellékletek mentése ide: { $folder }
quick-saving = { $name }: mellékletek mentése…
quick-saved = Ide mentett fájlok: { $folder }, számuk { $n }. A visszavonás ott hagyja őket.
quick-saved-before = A mellékletek már itt vannak: { $folder }.
quick-no-files = Nincs menthető melléklet.
quick-saved-only = A lista közben megváltozott, ezért a többi lépés elmaradt.
quick-no-save-folder = a(z) „{ $folder }” mappa nem érhető el
quick-not-saved = a(z) „{ $file }” mentése nem sikerült ({ $error })
quick-not-read = a mellékletek olvasása nem sikerült ({ $error })
quick-locked = titkosított, itt nem nyitható meg
