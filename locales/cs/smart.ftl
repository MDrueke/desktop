# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = DYNAMICKÉ SCHRÁNKY
smart-new = Nová dynamická schránka
smart-edit = Upravit dynamickou schránku…
smart-delete = Smazat dynamickou schránku

smart-title-new = Nová dynamická schránka
smart-title-edit = Upravit dynamickou schránku
smart-name = Název
smart-name-hint = Název dynamické schránky
# Before and after the choice between any and all.
smart-match-before = Obsahuje zprávy, které splňují
smart-match-after = z následujících podmínek:
smart-match = Kolik podmínek musí platit
smart-any = kteroukoli
smart-all = všechny
smart-field = Co se kontroluje
smart-how = Jak se to má shodovat
smart-value = Hodnota
smart-value-hint = Hodnota
smart-choose = Vybrat…
# After a number of days.
smart-days = dnech
smart-condition-a11y = Podmínka { $n }
smart-remove = Odebrat podmínku { $n }
smart-add = Přidat podmínku
smart-include-trash = Zahrnout zprávy z Koše
smart-include-sent = Zahrnout zprávy z Odeslaných
smart-save = Uložit
smart-too-long = Toho je na jedno vyhledávání příliš mnoho. Odeberte podmínku nebo některou zkraťte.

## Settings › Smart mailboxes

settings-tab-smart = Dynamické schránky
settings-smart-what = Zobrazuje zprávy, které splňují její podmínky, ať jsou kdekoli. Nic se nepřesouvá.
settings-smart-none = Žádné dynamické schránky
settings-smart-how = Vytvoříš ji volbou Nová dynamická schránka nebo stisknutím + v postranním panelu.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Kterákoli z: { $conditions }
settings-smart-all = Všechny z: { $conditions }
settings-smart-delete-detail = Zprávy, které zobrazuje, zůstanou tam, kde jsou.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Importovat z Apple Mailu
smart-import-what = Přenese dynamické schránky, které máš v Mailu na tomto Macu.
smart-import-choose = Importovat…
# The button of the window a file is chosen in.
smart-import-prompt = Importovat
smart-imported = { $n ->
    [one] Z Apple Mailu byla importována dynamická schránka.
    [few] Z Apple Mailu byly importovány { $n } dynamické schránky.
    [many] Z Apple Mailu bylo importováno { $n } dynamické schránky.
   *[other] Z Apple Mailu bylo importováno { $n } dynamických schránek.
}
smart-import-none = Apple Mail nemá žádnou dynamickou schránku, která by tu už nebyla.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Vynecháno kvůli podmínce, kterou Nimbra nemá: { $names }.
smart-import-unreadable = Tento soubor neobsahuje dynamické schránky Apple Mailu. Vyber SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Vyber SyncedSmartMailboxes.plist v ~/Library/Mail/V10/MailData. Složka Library je skrytá: stiskni ⇧⌘G a zadej cestu.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = Toto je kopie, kterou uchovává iCloud, a může být trochu pozadu. Chceš-li místo ní použít vlastní soubor Mailu, vyber ho.
smart-import-file = Vybrat soubor…

## What a condition looks at

smart-field-message = Celá zpráva
smart-field-from = Od
smart-field-recipient = Libovolný příjemce
smart-field-subject = Předmět
smart-field-received = Datum přijetí
smart-field-account = Účet
smart-field-flagged = Zpráva má hvězdičku
smart-field-unflagged = Zpráva nemá hvězdičku
smart-field-read = Zpráva je přečtená
smart-field-unread = Zpráva je nepřečtená
smart-field-in-mailbox = Zpráva je ve schránce
smart-field-not-in-mailbox = Zpráva není ve schránce
smart-field-attachments = Obsahuje přílohy
smart-field-attachment-name = Název libovolné přílohy

## How it matches

smart-how-contains = obsahuje
smart-how-contains-not = neobsahuje
smart-how-begins = začíná na
smart-how-ends = končí na
smart-how-is = se rovná
smart-how-is-not = není
smart-how-today = je dnes
smart-how-within = je v posledních
smart-how-not-within = není v posledních
