# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = CĂSUȚE POȘTALE INTELIGENTE
smart-new = Căsuță poștală inteligentă nouă
smart-edit = Editează căsuța poștală inteligentă…
smart-delete = Șterge căsuța poștală inteligentă

smart-title-new = Căsuță poștală inteligentă nouă
smart-title-edit = Editează căsuța poștală inteligentă
smart-name = Nume
smart-name-hint = Numele căsuței poștale inteligente
# Before and after the choice between any and all.
smart-match-before = Conține mesaje care îndeplinesc
smart-match-after = următoarele condiții:
smart-match = Câte condiții trebuie îndeplinite
smart-any = oricare dintre
smart-all = toate
smart-field = Ce verifică condiția
smart-how = Cum trebuie să se potrivească
smart-value = Valoare
smart-value-hint = Valoare
smart-choose = Alege…
# After a number of days.
smart-days = zile
smart-condition-a11y = Condiția { $n }
smart-remove = Elimină condiția { $n }
smart-add = Adaugă o condiție
smart-include-trash = Include mesajele din Coșul de gunoi
smart-include-sent = Include mesajele din Trimise
smart-save = Salvează
smart-too-long = Este prea mult pentru o singură căutare. Elimină o condiție sau scurtează una.

## Settings › Smart mailboxes

settings-tab-smart = Căsuțe poștale inteligente
settings-smart-what = Afișează mesajele care îi îndeplinesc condițiile, oriunde s-ar afla. Nimic nu este mutat.
settings-smart-none = Nicio căsuță poștală inteligentă
settings-smart-how = Pentru a crea una, alegeți Căsuță poștală inteligentă nouă sau apăsați + în bara laterală.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Oricare dintre: { $conditions }
settings-smart-all = Toate: { $conditions }
settings-smart-delete-detail = Mesajele pe care le afișează rămân unde sunt.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Importă din Apple Mail
smart-import-what = Aduce căsuțele poștale inteligente pe care le aveți în Mail pe acest Mac.
smart-import-choose = Importă…
# The button of the window a file is chosen in.
smart-import-prompt = Importă
smart-imported = { $n ->
    [one] S-a importat o căsuță poștală inteligentă din Apple Mail.
    [few] S-au importat { $n } căsuțe poștale inteligente din Apple Mail.
   *[other] S-au importat { $n } de căsuțe poștale inteligente din Apple Mail.
}
smart-import-none = Apple Mail nu are nicio căsuță poștală inteligentă care să nu fie deja aici.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Omise din cauza unei condiții pe care Nimbra nu o are: { $names }.
smart-import-unreadable = Acel fișier nu conține căsuțele poștale inteligente din Apple Mail. Alegeți SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Alegeți SyncedSmartMailboxes.plist din ~/Library/Mail/V10/MailData. Dosarul Library este ascuns: apăsați ⇧⌘G și tastați calea.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = Aceasta este copia păstrată de iCloud, care poate fi puțin în urmă. Alegeți fișierul propriu al Mail pentru a-l folosi în locul ei.
smart-import-file = Alege fișierul…

## What a condition looks at

smart-field-message = Întregul mesaj
smart-field-from = Expeditor
smart-field-recipient = Orice destinatar
smart-field-subject = Subiect
smart-field-received = Data primirii
smart-field-account = Cont
smart-field-flagged = Mesajul are stea
smart-field-unflagged = Mesajul nu are stea
smart-field-read = Mesajul este citit
smart-field-unread = Mesajul este necitit
smart-field-in-mailbox = Mesajul este în căsuța
smart-field-not-in-mailbox = Mesajul nu este în căsuța
smart-field-attachments = Conține atașamente
smart-field-attachment-name = Numele unui atașament

## How it matches

smart-how-contains = conține
smart-how-contains-not = nu conține
smart-how-begins = începe cu
smart-how-ends = se termină cu
smart-how-is = este
smart-how-is-not = nu este
smart-how-today = este astăzi
smart-how-within = este în ultimele
smart-how-not-within = nu este în ultimele
