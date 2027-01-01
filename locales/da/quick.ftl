## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } samtale
       *[other] { $n } samtaler
    }
# Everything was as the action would set it.
quick-nothing = { $name }: intet at ændre.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } blev ladt uændret: { $why }.
       *[other] { $n } blev ladt uændret: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
       *[other] { $accounts } har ingen mappe med navnet “{ $folder }”
    }
quick-no-tag =
    { $count ->
       *[other] { $accounts } har ingen etiket med navnet “{ $tag }”
    }
quick-not-connected =
    { $count ->
       *[other] { $accounts } er ikke forbundet
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] mapperne i { $accounts } kendes ikke endnu, åbn kontoen én gang
       *[other] mapperne i { $accounts } kendes ikke endnu, åbn hver konto én gang
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = i Kladder, Spam eller Papirkurv
# Reminders are kept with the mail on this computer.
quick-no-reminders = den mail, der er gemt på denne { -device }, kan ikke åbnes, så intet ville bringe dem tilbage
# Several account names.
quick-two = { $one } og { $two }
quick-more = { $one }, { $two } og { $n } mere

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Ny
quick-edit = Rediger
quick-delete = Slet
quick-delete-question = Slet “{ $name }”?
# The page's title.
quick-title-new = Ny hurtighandling
quick-title-edit = Rediger hurtighandling
quick-name = Navn
# An example of a name.
quick-name-placeholder = Nyhedsbreve
quick-key = Tast
quick-key-detail = Virker på den åbne samtale eller de valgte samtaler.
quick-key-clear = Fjern tasten
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } bruges nu af { $names }. Når du gemmer, overtages tasten.
# The heading over the steps below.
quick-steps = Trin
quick-step-read = Læst eller ulæst
quick-step-star = Stjerne
quick-step-add-tags = Tilføj etiketter
quick-step-remove-tags = Fjern etiketter
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Påmind mig
quick-no-reminder = Ingen påmindelse
quick-remind-detail = Samtalen forlader indbakken og kommer tilbage til den tid.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Udsæt: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Derefter
# A step's options; the first leaves the conversation as it is.
quick-as-is = Lad være uændret
quick-mark-read = Marker som læst
quick-mark-unread = Marker som ulæst
quick-star-on = Stjernemarker
quick-star-off = Fjern stjerne
quick-choose-tag = Vælg en etiket…
quick-no-tags = Ingen etiketter endnu
quick-all-tags = Ingen andre etiketter
# The ✕ on a tag in the list.
quick-tag-off = Fjern “{ $tag }” fra listen
quick-then-stay = Lad den blive
quick-then-archive = Arkivér
quick-then-move = Flyt
quick-folder = Mappe
quick-folder-detail = Findes ud fra navnet i hver samtales egen konto.
quick-choose-folder = Vælg mappe…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Findes ikke i nogen konto nu: { $names }
quick-save = Gem
quick-needs = Den skal have et navn og mindst ét trin.
# Its steps in a line, under its name.
quick-sum-add = Tilføj { $tags }
quick-sum-remove = Fjern { $tags }
quick-sum-move = Flyt til { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Flere i Indstillinger › Genveje
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Rediger hurtighandlinger…

quick-step-copy = Kopiér også til
quick-copy-detail = En ekstra kopi, uanset hvor samtalen selv havner.
quick-no-copy = Ingen kopi
quick-sum-copy = Kopiér til { $folder }
quick-one-folder = hos { $accounts } kan en mail kun ligge i én mappe, så en kopi ville flytte den
quick-step-save = Gem vedhæftede filer i
quick-save-detail = Allerførst; Fortryd lader filerne blive der.
quick-save-off = Gem ikke
quick-save-gone = Findes ikke på denne computer nu: { $folder }
quick-sum-save = Gem vedhæftede filer i { $folder }
quick-saving = { $name }: gemmer vedhæftede filer…
quick-saved = Filer gemt i { $folder }: { $n }. Fortryd lader dem blive der.
quick-saved-before = De vedhæftede filer er allerede i { $folder }.
quick-no-files = Ingen vedhæftede filer at gemme.
quick-saved-only = Listen ændrede sig imens, så de andre trin blev ikke udført.
quick-no-save-folder = mappen “{ $folder }” kan ikke nås
quick-not-saved = “{ $file }” kunne ikke gemmes ({ $error })
quick-not-read = de vedhæftede filer kunne ikke læses ({ $error })
quick-locked = krypteret og kan ikke åbnes her
