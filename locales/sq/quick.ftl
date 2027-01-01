## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } bisedë
       *[other] { $n } biseda
    }
# Everything was as the action would set it.
quick-nothing = { $name }: asgjë për të ndryshuar.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } mbeti siç ishte: { $why }.
       *[other] { $n } mbetën siç ishin: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
        [one] { $accounts } nuk ka dosje “{ $folder }”
       *[other] { $accounts } nuk kanë dosje “{ $folder }”
    }
quick-no-tag =
    { $count ->
        [one] { $accounts } nuk ka etiketë “{ $tag }”
       *[other] { $accounts } nuk kanë etiketë “{ $tag }”
    }
quick-not-connected =
    { $count ->
        [one] { $accounts } nuk është e lidhur
       *[other] { $accounts } nuk janë të lidhura
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] dosjet e { $accounts } nuk njihen ende, hapeni llogarinë një herë
       *[other] dosjet e { $accounts } nuk njihen ende, hapeni secilën llogari një herë
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = te Skicat, Spam ose Koshi
# Reminders are kept with the mail on this computer.
quick-no-reminders = posta e mbajtur në këtë { -device } nuk hapet dot, ndaj asgjë nuk do t’i kthente
# Several account names.
quick-two = { $one } dhe { $two }
quick-more = { $one }, { $two } dhe { $n } të tjera

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = I ri
quick-edit = Redakto
quick-delete = Fshi
quick-delete-question = Të fshihet “{ $name }”?
# The page's title.
quick-title-new = Veprim i ri i shpejtë
quick-title-edit = Redakto veprimin e shpejtë
quick-name = Emri
# An example of a name.
quick-name-placeholder = Buletine
quick-key = Tasti
quick-key-detail = Vepron mbi bisedën e hapur ose mbi ato të zgjedhura.
quick-key-clear = Hiq tastin
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } përdoret tani nga: { $names }. Me ruajtjen kalon te ky veprim.
# The heading over the steps below.
quick-steps = Hapat
quick-step-read = E lexuar ose e palexuar
quick-step-star = Ylli
quick-step-add-tags = Shto etiketa
quick-step-remove-tags = Hiq etiketa
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Më kujto
quick-no-reminder = Pa kujtesë
quick-remind-detail = Largohet nga posta hyrëse dhe kthehet atëherë.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Shtyj: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Pastaj
# A step's options; the first leaves the conversation as it is.
quick-as-is = Lëre siç është
quick-mark-read = Shëno si të lexuar
quick-mark-unread = Shëno si të palexuar
quick-star-on = Vendos yll
quick-star-off = Hiq yllin
quick-choose-tag = Zgjidh një etiketë…
quick-no-tags = Ende pa etiketa
quick-all-tags = Nuk ka etiketa të tjera
# The ✕ on a tag in the list.
quick-tag-off = Hiqe “{ $tag }” nga lista
quick-then-stay = Lëre aty ku është
quick-then-archive = Arkivo
quick-then-move = Zhvendos
quick-folder = Dosja
quick-folder-detail = Gjendet sipas emrit në llogarinë e secilës bisedë.
quick-choose-folder = Zgjidh dosjen…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Tani në asnjë llogari: { $names }
quick-save = Ruaj
quick-needs = Duhen një emër dhe të paktën një hap.
# Its steps in a line, under its name.
quick-sum-add = Shto { $tags }
quick-sum-remove = Hiq { $tags }
quick-sum-move = Zhvendos te { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Më shumë te Preferencat › Shkurtoret
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Redakto veprimet e shpejta…

quick-step-copy = Kopjo edhe te
quick-copy-detail = Një kopje e dytë, kudo që të shkojë vetë biseda.
quick-no-copy = Pa kopje
quick-sum-copy = Kopjo te { $folder }
quick-one-folder = te { $accounts } një email mund të jetë vetëm në një dosje, ndaj një kopje do ta zhvendoste
quick-step-save = Ruaj bashkëngjitjet te
quick-save-detail = Para së gjithash; Zhbërja i lë skedarët aty.
quick-save-off = Mos ruaj
quick-save-gone = Nuk është tani në këtë kompjuter: { $folder }
quick-sum-save = Ruaj bashkëngjitjet te { $folder }
quick-saving = { $name }: po ruhen bashkëngjitjet…
quick-saved = Skedarë të ruajtur te { $folder }: { $n }. Zhbërja i lë aty.
quick-saved-before = Bashkëngjitjet janë tashmë te { $folder }.
quick-no-files = Asnjë bashkëngjitje për t’u ruajtur.
quick-saved-only = Lista ndryshoi ndërkohë, ndaj hapat e tjerë nuk u kryen.
quick-no-save-folder = dosja “{ $folder }” nuk arrihet
quick-not-saved = “{ $file }” nuk u ruajt dot ({ $error })
quick-not-read = bashkëngjitjet nuk u lexuan dot ({ $error })
quick-locked = i koduar dhe nuk hapet dot këtu
