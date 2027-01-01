# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = SMARTA BREVLÅDOR
smart-new = Ny smart brevlåda
smart-edit = Redigera smart brevlåda…
smart-delete = Radera smart brevlåda

smart-title-new = Ny smart brevlåda
smart-title-edit = Redigera smart brevlåda
smart-name = Namn
smart-name-hint = Namn på smart brevlåda
# Before and after the choice between any and all.
smart-match-before = Innehåller meddelanden som uppfyller
smart-match-after = följande villkor:
smart-match = Hur många av villkoren som ska uppfyllas
smart-any = något av
smart-all = alla
smart-field = Vad villkoret kontrollerar
smart-how = Hur det ska stämma
smart-value = Värde
smart-value-hint = Värde
smart-choose = Välj…
# After a number of days.
smart-days = dagarna
smart-condition-a11y = Villkor { $n }
smart-remove = Ta bort villkor { $n }
smart-add = Lägg till villkor
smart-include-trash = Ta med meddelanden från Papperskorg
smart-include-sent = Ta med meddelanden från Skickat
smart-save = Spara
smart-too-long = Det är för mycket att söka efter på en gång. Ta bort ett villkor eller korta ner ett.

## Settings › Smart mailboxes

settings-tab-smart = Smarta brevlådor
settings-smart-what = Visar de meddelanden som uppfyller villkoren, var de än finns. Inget flyttas.
settings-smart-none = Inga smarta brevlådor
settings-smart-how = Välj Ny smart brevlåda, eller tryck på + i sidofältet, för att skapa en.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Något av: { $conditions }
settings-smart-all = Alla: { $conditions }
settings-smart-delete-detail = Meddelandena den visar ligger kvar där de är.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Importera från Apple Mail
smart-import-what = Hämtar de smarta brevlådor du har i Mail på den här datorn.
smart-import-choose = Importera…
# The button of the window a file is chosen in.
smart-import-prompt = Importera
smart-imported = { $n ->
    [one] Importerade en smart brevlåda från Apple Mail.
   *[other] Importerade { $n } smarta brevlådor från Apple Mail.
}
smart-import-none = Apple Mail har ingen smart brevlåda som inte redan finns här.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Utelämnade på grund av ett villkor som Nimbra inte har: { $names }.
smart-import-unreadable = Filen innehåller inte Apple Mails smarta brevlådor. Välj SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Välj SyncedSmartMailboxes.plist i ~/Library/Mail/V10/MailData. Mappen Library är dold: tryck på ⇧⌘G och skriv sökvägen.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = Det här är kopian som iCloud har, och den kan ligga lite efter. Välj Mails egen fil om du vill använda den i stället.
smart-import-file = Välj fil…

## What a condition looks at

smart-field-message = Hela meddelandet
smart-field-from = Avsändare
smart-field-recipient = Någon mottagare
smart-field-subject = Ämne
smart-field-received = Mottagningsdatum
smart-field-account = Konto
smart-field-flagged = Är stjärnmärkt
smart-field-unflagged = Är inte stjärnmärkt
smart-field-read = Är läst
smart-field-unread = Är oläst
smart-field-in-mailbox = Finns i brevlådan
smart-field-not-in-mailbox = Finns inte i brevlådan
smart-field-attachments = Innehåller bilagor
smart-field-attachment-name = Namn på någon bilaga

## How it matches

smart-how-contains = innehåller
smart-how-contains-not = innehåller inte
smart-how-begins = börjar med
smart-how-ends = slutar med
smart-how-is = är
smart-how-is-not = är inte
smart-how-today = är i dag
smart-how-within = är de senaste
smart-how-not-within = är inte de senaste
