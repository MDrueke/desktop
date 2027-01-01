## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } konverzace
        [few] { $n } konverzace
        [many] { $n } konverzace
       *[other] { $n } konverzací
    }
# Everything was as the action would set it.
quick-nothing = { $name }: nic ke změně.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } zůstala beze změny: { $why }.
        [few] { $n } zůstaly beze změny: { $why }.
        [many] { $n } zůstalo beze změny: { $why }.
       *[other] { $n } zůstalo beze změny: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
        [one] { $accounts } nemá složku „{ $folder }“
       *[other] { $accounts } nemají složku „{ $folder }“
    }
quick-no-tag =
    { $count ->
        [one] { $accounts } nemá štítek „{ $tag }“
       *[other] { $accounts } nemají štítek „{ $tag }“
    }
quick-not-connected =
    { $count ->
        [one] { $accounts } není připojený
       *[other] { $accounts } nejsou připojené
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] složky účtu { $accounts } ještě nejsou známé, jednou ho otevři
       *[other] složky účtů { $accounts } ještě nejsou známé, každý jednou otevři
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = v Konceptech, Spamu nebo Koši
# Reminders are kept with the mail on this computer.
quick-no-reminders = poštu uloženou na tomto zařízení ({ -device }) nelze otevřít, takže by je nic nevrátilo
# Several account names.
quick-two = { $one } a { $two }
quick-more = { $one }, { $two } a další ({ $n })

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Nová
quick-edit = Upravit
quick-delete = Smazat
quick-delete-question = Smazat „{ $name }“?
# The page's title.
quick-title-new = Nová rychlá akce
quick-title-edit = Upravit rychlou akci
quick-name = Název
# An example of a name.
quick-name-placeholder = Newslettery
quick-key = Klávesa
quick-key-detail = Působí na otevřenou konverzaci nebo na vybrané konverzace.
quick-key-clear = Odebrat klávesu
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } teď používá { $names }. Uložením ji převezmeš.
# The heading over the steps below.
quick-steps = Kroky
quick-step-read = Přečtené nebo nepřečtené
quick-step-star = Hvězdička
quick-step-add-tags = Přidat štítky
quick-step-remove-tags = Odebrat štítky
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Připomenout
quick-no-reminder = Bez připomenutí
quick-remind-detail = Konverzace opustí doručenou poštu a pak se vrátí.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Odložit: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Potom
# A step's options; the first leaves the conversation as it is.
quick-as-is = Beze změny
quick-mark-read = Označit jako přečtené
quick-mark-unread = Označit jako nepřečtené
quick-star-on = Označit hvězdičkou
quick-star-off = Odebrat hvězdičku
quick-choose-tag = Vybrat štítek…
quick-no-tags = Zatím žádné štítky
quick-all-tags = Žádné další štítky
# The ✕ on a tag in the list.
quick-tag-off = Odebrat „{ $tag }“ ze seznamu
quick-then-stay = Nechat na místě
quick-then-archive = Archivovat
quick-then-move = Přesunout
quick-folder = Složka
quick-folder-detail = Hledá se podle názvu v účtu každé konverzace.
quick-choose-folder = Vybrat složku…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Teď není v žádném účtu: { $names }
quick-save = Uložit
quick-needs = Potřebuje název a aspoň jeden krok.
# Its steps in a line, under its name.
quick-sum-add = Přidat { $tags }
quick-sum-remove = Odebrat { $tags }
quick-sum-move = Přesunout do { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Další v Nastavení › Zkratky
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Upravit rychlé akce…

quick-step-copy = Zkopírovat také do
quick-copy-detail = Druhá kopie, ať už konverzace sama skončí kdekoli.
quick-no-copy = Bez kopie
quick-sum-copy = Zkopírovat do { $folder }
quick-one-folder = na { $accounts } může být e-mail jen v jedné složce, takže by ho kopie přesunula
quick-step-save = Uložit přílohy do
quick-save-detail = Úplně nejdřív; Zpět tam soubory nechá.
quick-save-off = Neukládat
quick-save-gone = Na tomto počítači teď není: { $folder }
quick-sum-save = Uložit přílohy do { $folder }
quick-saving = { $name }: ukládání příloh…
quick-saved = Soubory uložené do { $folder }: { $n }. Zpět je tam nechá.
quick-saved-before = Přílohy už jsou v { $folder }.
quick-no-files = Žádné přílohy k uložení.
quick-saved-only = Seznam se mezitím změnil, takže ostatní kroky se neprovedly.
quick-no-save-folder = složka „{ $folder }“ není dostupná
quick-not-saved = soubor „{ $file }“ se nepodařilo uložit ({ $error })
quick-not-read = přílohy se nepodařilo načíst ({ $error })
quick-locked = zašifrováno a nelze zde otevřít
