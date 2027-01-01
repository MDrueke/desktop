## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } gesprek
       *[other] { $n } gesprekken
    }
# Everything was as the action would set it.
quick-nothing = { $name }: niets te wijzigen.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } bleef zoals het was: { $why }.
       *[other] { $n } bleven zoals ze waren: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
        [one] { $accounts } heeft geen map “{ $folder }”
       *[other] { $accounts } hebben geen map “{ $folder }”
    }
quick-no-tag =
    { $count ->
        [one] { $accounts } heeft geen label “{ $tag }”
       *[other] { $accounts } hebben geen label “{ $tag }”
    }
quick-not-connected =
    { $count ->
        [one] { $accounts } is niet verbonden
       *[other] { $accounts } zijn niet verbonden
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] de mappen van { $accounts } zijn nog niet bekend, open het account één keer
       *[other] de mappen van { $accounts } zijn nog niet bekend, open elk account één keer
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = in Concepten, Spam of Prullenmand
# Reminders are kept with the mail on this computer.
quick-no-reminders = de e-mail op deze { -device } kan niet worden geopend, dus niets zou ze terugbrengen
# Several account names.
quick-two = { $one } en { $two }
quick-more = { $one }, { $two } en nog { $n }

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Nieuw
quick-edit = Wijzig
quick-delete = Verwijder
quick-delete-question = “{ $name }” verwijderen?
# The page's title.
quick-title-new = Nieuwe snelle actie
quick-title-edit = Wijzig snelle actie
quick-name = Naam
# An example of a name.
quick-name-placeholder = Nieuwsbrieven
quick-key = Toets
quick-key-detail = Werkt op het open gesprek of de geselecteerde gesprekken.
quick-key-clear = Verwijder de toets
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } wordt nu gebruikt door { $names }. Bij het bewaren wordt de toets overgenomen.
# The heading over the steps below.
quick-steps = Stappen
quick-step-read = Gelezen of ongelezen
quick-step-star = Ster
quick-step-add-tags = Voeg labels toe
quick-step-remove-tags = Verwijder labels
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Herinner me
quick-no-reminder = Geen herinnering
quick-remind-detail = Het gesprek verlaat de inbox en komt dan terug.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Stel uit: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Daarna
# A step's options; the first leaves the conversation as it is.
quick-as-is = Laat zoals het is
quick-mark-read = Markeer als gelezen
quick-mark-unread = Markeer als ongelezen
quick-star-on = Markeer met ster
quick-star-off = Verwijder ster
quick-choose-tag = Kies een label…
quick-no-tags = Nog geen labels
quick-all-tags = Geen andere labels
# The ✕ on a tag in the list.
quick-tag-off = Haal “{ $tag }” van de lijst
quick-then-stay = Laat het staan
quick-then-archive = Archiveer
quick-then-move = Verplaats
quick-folder = Map
quick-folder-detail = Wordt op naam gezocht in het account van elk gesprek.
quick-choose-folder = Kies map…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Nu in geen enkel account: { $names }
quick-save = Bewaar
quick-needs = Er zijn een naam en minstens één stap nodig.
# Its steps in a line, under its name.
quick-sum-add = Voeg { $tags } toe
quick-sum-remove = Verwijder { $tags }
quick-sum-move = Verplaats naar { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Meer in Instellingen › Sneltoetsen
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Wijzig snelle acties…

quick-step-copy = Ook kopiëren naar
quick-copy-detail = Een tweede kopie, waar het gesprek zelf ook heen gaat.
quick-no-copy = Geen kopie
quick-sum-copy = Kopieer naar { $folder }
quick-one-folder = bij { $accounts } kan een e-mail maar in één map staan, een kopie zou hem verplaatsen
quick-step-save = Bijlagen opslaan in
quick-save-detail = Als allereerste; na ongedaan maken blijven de bestanden daar.
quick-save-off = Niet opslaan
quick-save-gone = Nu niet op deze computer: { $folder }
quick-sum-save = Bijlagen opslaan in { $folder }
quick-saving = { $name }: bijlagen opslaan…
quick-saved = Bestanden opgeslagen in { $folder }: { $n }. Ongedaan maken laat ze daar.
quick-saved-before = De bijlagen staan al in { $folder }.
quick-no-files = Geen bijlagen om op te slaan.
quick-saved-only = De lijst is intussen veranderd, dus de andere stappen zijn niet uitgevoerd.
quick-no-save-folder = de map ‘{ $folder }’ is niet bereikbaar
quick-not-saved = ‘{ $file }’ kon niet worden opgeslagen ({ $error })
quick-not-read = de bijlagen konden niet worden gelezen ({ $error })
quick-locked = versleuteld en hier niet te openen
