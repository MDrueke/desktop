# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = SLIMME POSTBUSSEN
smart-new = Nieuwe slimme postbus
smart-edit = Wijzig slimme postbus…
smart-delete = Verwijder slimme postbus

smart-title-new = Nieuwe slimme postbus
smart-title-edit = Wijzig slimme postbus
smart-name = Naam
smart-name-hint = Naam van slimme postbus
# Before and after the choice between any and all.
smart-match-before = Bevat berichten die voldoen aan
smart-match-after = volgende voorwaarden:
smart-match = Aan hoeveel voorwaarden moet worden voldaan
smart-any = minstens een van de
smart-all = alle
smart-field = Waar de voorwaarde naar kijkt
smart-how = Hoe het moet overeenkomen
smart-value = Waarde
smart-value-hint = Waarde
smart-choose = Kies…
# After a number of days.
smart-days = dagen
smart-condition-a11y = Voorwaarde { $n }
smart-remove = Verwijder voorwaarde { $n }
smart-add = Voeg voorwaarde toe
smart-include-trash = Neem berichten uit Prullenmand op
smart-include-sent = Neem berichten uit Verstuurd op
smart-save = Bewaar
smart-too-long = Dat is te veel om in één keer te zoeken. Verwijder een voorwaarde of kort er een in.

## Settings › Smart mailboxes

settings-tab-smart = Slimme postbussen
settings-smart-what = Toont de berichten die aan de voorwaarden voldoen, waar ze ook staan. Er wordt niets verplaatst.
settings-smart-none = Geen slimme postbussen
settings-smart-how = Kies om er een te maken Nieuwe slimme postbus, of klik op + in de zijbalk.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Minstens een van: { $conditions }
settings-smart-all = Alle: { $conditions }
settings-smart-delete-detail = De berichten die erin staan, blijven waar ze zijn.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Importeer uit Apple Mail
smart-import-what = Haalt de slimme postbussen over die je in Mail op deze Mac hebt.
smart-import-choose = Importeer…
# The button of the window a file is chosen in.
smart-import-prompt = Importeer
smart-imported = { $n ->
    [one] Eén slimme postbus geïmporteerd uit Apple Mail.
   *[other] { $n } slimme postbussen geïmporteerd uit Apple Mail.
}
smart-import-none = Apple Mail heeft geen slimme postbus die hier niet al is.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Weggelaten vanwege een voorwaarde die Nimbra niet heeft: { $names }.
smart-import-unreadable = Dat bestand bevat niet de slimme postbussen van Apple Mail. Kies SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Kies SyncedSmartMailboxes.plist in ~/Library/Mail/V10/MailData. De map Library is verborgen: druk op ⇧⌘G en typ het pad.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = Dit is de kopie die iCloud bewaart, en die kan wat achterlopen. Kies het bestand van Mail zelf om dat te gebruiken.
smart-import-file = Kies bestand…

## What a condition looks at

smart-field-message = Hele bericht
smart-field-from = Afzender
smart-field-recipient = Een van de ontvangers
smart-field-subject = Onderwerp
smart-field-received = Ontvangstdatum
smart-field-account = Account
smart-field-flagged = Bericht heeft ster
smart-field-unflagged = Bericht heeft geen ster
smart-field-read = Bericht is gelezen
smart-field-unread = Bericht is ongelezen
smart-field-in-mailbox = Bericht in postbus
smart-field-not-in-mailbox = Bericht niet in postbus
smart-field-attachments = Bevat bijlagen
smart-field-attachment-name = Naam van een bijlage

## How it matches

smart-how-contains = bevat
smart-how-contains-not = bevat niet
smart-how-begins = begint met
smart-how-ends = eindigt op
smart-how-is = is
smart-how-is-not = is niet
smart-how-today = is vandaag
smart-how-within = valt in de laatste
smart-how-not-within = valt niet in de laatste
