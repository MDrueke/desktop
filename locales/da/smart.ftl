# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = SMARTE POSTKASSER
smart-new = Ny smart postkasse
smart-edit = Rediger smart postkasse…
smart-delete = Slet smart postkasse

smart-title-new = Ny smart postkasse
smart-title-edit = Rediger smart postkasse
smart-name = Navn
smart-name-hint = Navn på smart postkasse
# Before and after the choice between any and all.
smart-match-before = Indeholder beskeder, der opfylder
smart-match-after = følgende betingelser:
smart-match = Hvor mange af betingelserne der skal opfyldes
smart-any = mindst én af
smart-all = alle
smart-field = Hvad der skal tjekkes
smart-how = Hvordan det skal passe
smart-value = Værdi
smart-value-hint = Værdi
smart-choose = Vælg…
# After a number of days.
smart-days = dage
smart-condition-a11y = Betingelse { $n }
smart-remove = Fjern betingelse { $n }
smart-add = Tilføj betingelse
smart-include-trash = Medtag beskeder fra Papirkurv
smart-include-sent = Medtag beskeder fra Sendt
smart-save = Gem
smart-too-long = Det er for meget at søge efter på én gang. Fjern en betingelse eller forkort en.

## Settings › Smart mailboxes

settings-tab-smart = Smarte postkasser
settings-smart-what = Viser de beskeder, der opfylder dens betingelser, uanset hvor de er. Intet flyttes.
settings-smart-none = Ingen smarte postkasser
settings-smart-how = Vælg Ny smart postkasse, eller tryk på + i sidebjælken for at oprette en.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Mindst én af: { $conditions }
settings-smart-all = Alle: { $conditions }
settings-smart-delete-detail = De beskeder, den viser, bliver, hvor de er.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Importér fra Apple Mail
smart-import-what = Henter de smarte postkasser, du har i Mail på denne Mac.
smart-import-choose = Importér…
# The button of the window a file is chosen in.
smart-import-prompt = Importér
smart-imported = { $n ->
    [one] Importerede en smart postkasse fra Apple Mail.
   *[other] Importerede { $n } smarte postkasser fra Apple Mail.
}
smart-import-none = Apple Mail har ingen smart postkasse, der ikke allerede er her.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Udeladt på grund af en betingelse, som Nimbra ikke har: { $names }.
smart-import-unreadable = Den fil indeholder ikke Apple Mails smarte postkasser. Vælg SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Vælg SyncedSmartMailboxes.plist i ~/Library/Mail/V10/MailData. Mappen Library er skjult: Tryk på ⇧⌘G, og skriv stien.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = Dette er kopien, som iCloud gemmer, og den kan være lidt bagud. Vælg Mails egen fil for at bruge den i stedet.
smart-import-file = Vælg fil…

## What a condition looks at

smart-field-message = Hele beskeden
smart-field-from = Fra
smart-field-recipient = En af modtagerne
smart-field-subject = Emne
smart-field-received = Modtagelsesdato
smart-field-account = Konto
smart-field-flagged = Beskeden har stjerne
smart-field-unflagged = Beskeden har ikke stjerne
smart-field-read = Beskeden er læst
smart-field-unread = Beskeden er ulæst
smart-field-in-mailbox = Beskeden er i postkassen
smart-field-not-in-mailbox = Beskeden er ikke i postkassen
smart-field-attachments = Indeholder bilag
smart-field-attachment-name = Navn på et bilag

## How it matches

smart-how-contains = indeholder
smart-how-contains-not = indeholder ikke
smart-how-begins = begynder med
smart-how-ends = slutter med
smart-how-is = er lig med
smart-how-is-not = er ikke
smart-how-today = er i dag
smart-how-within = er inden for de sidste
smart-how-not-within = er ikke inden for de sidste
