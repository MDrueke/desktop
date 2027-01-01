# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = CASELLE SMART
smart-new = Nuova casella smart
smart-edit = Modifica casella smart…
smart-delete = Elimina casella smart

smart-title-new = Nuova casella smart
smart-title-edit = Modifica casella smart
smart-name = Nome
smart-name-hint = Nome della casella smart
# Before and after the choice between any and all.
smart-match-before = Contiene i messaggi che soddisfano
smart-match-after = seguenti condizioni:
smart-match = Quante condizioni devono essere soddisfatte
smart-any = almeno una delle
smart-all = tutte le
smart-field = Che cosa controllare
smart-how = Come deve corrispondere
smart-value = Valore
smart-value-hint = Valore
smart-choose = Scegli…
# After a number of days.
smart-days = giorni
smart-condition-a11y = Condizione { $n }
smart-remove = Rimuovi condizione { $n }
smart-add = Aggiungi condizione
smart-include-trash = Includi i messaggi nel Cestino
smart-include-sent = Includi i messaggi in Inviati
smart-save = Salva
smart-too-long = È troppo da cercare in una sola volta. Rimuovi una condizione o accorciane una.

## Settings › Smart mailboxes

settings-tab-smart = Caselle smart
settings-smart-what = Mostra i messaggi che soddisfano le sue condizioni, ovunque si trovino. Non viene spostato nulla.
settings-smart-none = Nessuna casella smart
settings-smart-how = Per crearne una, scegli Nuova casella smart o premi + nella barra laterale.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Almeno una di: { $conditions }
settings-smart-all = Tutte: { $conditions }
settings-smart-delete-detail = I messaggi che mostra restano dove sono.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Importa da Apple Mail
smart-import-what = Porta qui le caselle smart che hai in Mail su questo Mac.
smart-import-choose = Importa…
# The button of the window a file is chosen in.
smart-import-prompt = Importa
smart-imported = { $n ->
    [one] Importata una casella smart da Apple Mail.
   *[other] Importate { $n } caselle smart da Apple Mail.
}
smart-import-none = Apple Mail non ha caselle smart che non siano già qui.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Escluse per una condizione che Nimbra non ha: { $names }.
smart-import-unreadable = Quel file non contiene le caselle smart di Apple Mail. Scegli SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Scegli SyncedSmartMailboxes.plist in ~/Library/Mail/V10/MailData. La cartella Library è nascosta: premi ⇧⌘G e digita il percorso.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = Questa è la copia conservata da iCloud, che può essere un po’ indietro. Scegli il file di Mail per usare quello.
smart-import-file = Scegli file…

## What a condition looks at

smart-field-message = Intero messaggio
smart-field-from = Da
smart-field-recipient = Qualsiasi destinatario
smart-field-subject = Oggetto
smart-field-received = Data di ricezione
smart-field-account = Account
smart-field-flagged = Messaggio speciale
smart-field-unflagged = Messaggio non speciale
smart-field-read = Messaggio letto
smart-field-unread = Messaggio da leggere
smart-field-in-mailbox = Messaggio nella casella
smart-field-not-in-mailbox = Messaggio non nella casella
smart-field-attachments = Contiene allegati
smart-field-attachment-name = Nome di un allegato

## How it matches

smart-how-contains = contiene
smart-how-contains-not = non contiene
smart-how-begins = inizia con
smart-how-ends = finisce con
smart-how-is = è uguale a
smart-how-is-not = non è
smart-how-today = è oggi
smart-how-within = è negli ultimi
smart-how-not-within = non è negli ultimi
