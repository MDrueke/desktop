# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = INTELLIGENTE POSTFÄCHER
smart-new = Neues intelligentes Postfach
smart-edit = Intelligentes Postfach bearbeiten …
smart-delete = Intelligentes Postfach löschen

smart-title-new = Neues intelligentes Postfach
smart-title-edit = Intelligentes Postfach bearbeiten
smart-name = Name
smart-name-hint = Name des intelligenten Postfachs
# Before and after the choice between any and all.
smart-match-before = Enthält Nachrichten, die
smart-match-after = der folgenden Bedingungen erfüllen:
smart-match = Wie viele der Bedingungen zutreffen müssen
smart-any = mindestens eine
smart-all = alle
smart-field = Was geprüft wird
smart-how = Wie es passen muss
smart-value = Wert
smart-value-hint = Wert
smart-choose = Auswählen …
# After a number of days.
smart-days = Tagen
smart-condition-a11y = Bedingung { $n }
smart-remove = Bedingung { $n } entfernen
smart-add = Bedingung hinzufügen
smart-include-trash = Nachrichten aus „Papierkorb“ einbeziehen
smart-include-sent = Nachrichten aus „Gesendet“ einbeziehen
smart-save = Speichern
smart-too-long = Das ist zu viel für eine einzelne Suche. Entferne eine Bedingung oder kürze eine.

## Settings › Smart mailboxes

settings-tab-smart = Intelligente Postfächer
settings-smart-what = Zeigt die Nachrichten, die seine Bedingungen erfüllen, egal wo sie liegen. Nichts wird verschoben.
settings-smart-none = Keine intelligenten Postfächer
settings-smart-how = Wähle zum Erstellen „Neues intelligentes Postfach“ oder klicke in der Seitenleiste auf +.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Mindestens eine von: { $conditions }
settings-smart-all = Alle von: { $conditions }
settings-smart-delete-detail = Die Nachrichten, die es zeigt, bleiben, wo sie sind.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Aus Apple Mail importieren
smart-import-what = Übernimmt die intelligenten Postfächer, die du in Mail auf diesem Mac hast.
smart-import-choose = Importieren …
# The button of the window a file is chosen in.
smart-import-prompt = Importieren
smart-imported = { $n ->
    [one] Ein intelligentes Postfach aus Apple Mail importiert.
   *[other] { $n } intelligente Postfächer aus Apple Mail importiert.
}
smart-import-none = Apple Mail hat kein intelligentes Postfach, das nicht schon hier ist.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Ausgelassen wegen einer Bedingung, die Nimbra nicht hat: { $names }.
smart-import-unreadable = Diese Datei enthält nicht die intelligenten Postfächer von Apple Mail. Wähle SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Wähle SyncedSmartMailboxes.plist in ~/Library/Mail/V10/MailData. Der Ordner „Library“ ist ausgeblendet: Drücke ⇧⌘G und gib den Pfad ein.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = Das ist die Kopie, die iCloud aufbewahrt. Sie kann etwas veraltet sein. Wähle die eigene Datei von Mail, um stattdessen diese zu verwenden.
smart-import-file = Datei auswählen …

## What a condition looks at

smart-field-message = Gesamte Nachricht
smart-field-from = Von
smart-field-recipient = Beliebiger Empfänger
smart-field-subject = Betreff
smart-field-received = Empfangsdatum
smart-field-account = Konto
smart-field-flagged = Nachricht ist markiert
smart-field-unflagged = Nachricht ist nicht markiert
smart-field-read = Nachricht ist gelesen
smart-field-unread = Nachricht ist ungelesen
smart-field-in-mailbox = Nachricht ist im Postfach
smart-field-not-in-mailbox = Nachricht ist nicht im Postfach
smart-field-attachments = Enthält Anhänge
smart-field-attachment-name = Name eines Anhangs

## How it matches

smart-how-contains = enthält
smart-how-contains-not = enthält nicht
smart-how-begins = beginnt mit
smart-how-ends = endet mit
smart-how-is = ist gleich
smart-how-is-not = ist nicht
smart-how-today = ist heute
smart-how-within = liegt in den letzten
smart-how-not-within = liegt nicht in den letzten
