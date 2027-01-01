## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } konversation
       *[other] { $n } konversationer
    }
# Everything was as the action would set it.
quick-nothing = { $name }: inget att ändra.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } lämnades som den var: { $why }.
       *[other] { $n } lämnades som de var: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
       *[other] { $accounts } har ingen mapp ”{ $folder }”
    }
quick-no-tag =
    { $count ->
       *[other] { $accounts } har ingen etikett ”{ $tag }”
    }
quick-not-connected =
    { $count ->
        [one] { $accounts } är inte anslutet
       *[other] { $accounts } är inte anslutna
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] mapparna i { $accounts } är inte kända än, öppna kontot en gång
       *[other] mapparna i { $accounts } är inte kända än, öppna varje konto en gång
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = i Utkast, Skräppost eller Papperskorg
# Reminders are kept with the mail on this computer.
quick-no-reminders = e-posten som sparas på din { -device } kan inte öppnas, så inget skulle ta tillbaka dem
# Several account names.
quick-two = { $one } och { $two }
quick-more = { $one }, { $two } och { $n } till

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Ny
quick-edit = Redigera
quick-delete = Radera
quick-delete-question = Radera ”{ $name }”?
# The page's title.
quick-title-new = Ny snabbåtgärd
quick-title-edit = Redigera snabbåtgärd
quick-name = Namn
# An example of a name.
quick-name-placeholder = Nyhetsbrev
quick-key = Tangent
quick-key-detail = Gäller den öppna konversationen eller de markerade.
quick-key-clear = Ta bort tangenten
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } används nu av { $names }. När du sparar tas tangenten över.
# The heading over the steps below.
quick-steps = Steg
quick-step-read = Läst eller oläst
quick-step-star = Stjärna
quick-step-add-tags = Lägg till etiketter
quick-step-remove-tags = Ta bort etiketter
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Påminn mig
quick-no-reminder = Ingen påminnelse
quick-remind-detail = Konversationen lämnar inkorgen och kommer tillbaka då.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Snooza: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Sedan
# A step's options; the first leaves the conversation as it is.
quick-as-is = Lämna som det är
quick-mark-read = Markera som läst
quick-mark-unread = Markera som oläst
quick-star-on = Stjärnmärk
quick-star-off = Ta bort stjärna
quick-choose-tag = Välj en etikett…
quick-no-tags = Inga etiketter än
quick-all-tags = Inga andra etiketter
# The ✕ on a tag in the list.
quick-tag-off = Ta bort ”{ $tag }” från listan
quick-then-stay = Låt den ligga kvar
quick-then-archive = Arkivera
quick-then-move = Flytta
quick-folder = Mapp
quick-folder-detail = Söks efter namn i varje konversations eget konto.
quick-choose-folder = Välj mapp…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Finns inte i något konto nu: { $names }
quick-save = Spara
quick-needs = Det behövs ett namn och minst ett steg.
# Its steps in a line, under its name.
quick-sum-add = Lägg till { $tags }
quick-sum-remove = Ta bort { $tags }
quick-sum-move = Flytta till { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Fler i Inställningar › Kortkommandon
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Redigera snabbåtgärder…

quick-step-copy = Kopiera även till
quick-copy-detail = En extra kopia, var konversationen själv än hamnar.
quick-no-copy = Ingen kopia
quick-sum-copy = Kopiera till { $folder }
quick-one-folder = hos { $accounts } kan ett mejl bara ligga i en mapp, så en kopia skulle flytta det
quick-step-save = Spara bilagor i
quick-save-detail = Allra först; Ångra låter filerna ligga kvar.
quick-save-off = Spara inte
quick-save-gone = Finns inte på den här datorn nu: { $folder }
quick-sum-save = Spara bilagor i { $folder }
quick-saving = { $name }: sparar bilagor…
quick-saved = Filer sparade i { $folder }: { $n }. Ångra låter dem ligga kvar.
quick-saved-before = Bilagorna finns redan i { $folder }.
quick-no-files = Inga bilagor att spara.
quick-saved-only = Listan ändrades under tiden, så de andra stegen utfördes inte.
quick-no-save-folder = mappen ”{ $folder }” kan inte nås
quick-not-saved = ”{ $file }” kunde inte sparas ({ $error })
quick-not-read = bilagorna kunde inte läsas ({ $error })
quick-locked = krypterat och kan inte öppnas här
