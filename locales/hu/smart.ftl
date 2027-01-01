# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = INTELLIGENS POSTAFIÓKOK
smart-new = Új intelligens postafiók
smart-edit = Intelligens postafiók szerkesztése…
smart-delete = Intelligens postafiók törlése

smart-title-new = Új intelligens postafiók
smart-title-edit = Intelligens postafiók szerkesztése
smart-name = Név
smart-name-hint = Az intelligens postafiók neve
# Before and after the choice between any and all.
smart-match-before = Olyan üzeneteket tartalmaz, amelyek megfelelnek
smart-match-after = alábbi feltételnek:
smart-match = Hány feltételnek kell teljesülnie
smart-any = bármely
smart-all = az összes
smart-field = Mit vizsgáljon
smart-how = Hogyan egyezzen
smart-value = Érték
smart-value-hint = Érték
smart-choose = Válasszon…
# After a number of days.
smart-days = napban
smart-condition-a11y = { $n }. feltétel
smart-remove = { $n }. feltétel eltávolítása
smart-add = Feltétel hozzáadása
smart-include-trash = A Kukában lévő üzenetekkel együtt
smart-include-sent = Az Elküldött üzenetekkel együtt
smart-save = Mentés
smart-too-long = Ez túl sok egyetlen kereséshez. Távolíts el egy feltételt, vagy rövidíts meg egyet.

## Settings › Smart mailboxes

settings-tab-smart = Intelligens postafiókok
settings-smart-what = A feltételeinek megfelelő üzeneteket mutatja, bárhol is vannak. Semmi sem kerül áthelyezésre.
settings-smart-none = Nincs intelligens postafiók
settings-smart-how = Létrehozáshoz válassza az Új intelligens postafiók lehetőséget, vagy nyomja meg a + gombot az oldalsávon.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Bármelyik: { $conditions }
settings-smart-all = Mindegyik: { $conditions }
settings-smart-delete-detail = A benne látható üzenetek a helyükön maradnak.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Importálás az Apple Mailből
smart-import-what = Áthozza az ezen a Macen a Mailben lévő intelligens postafiókjait.
smart-import-choose = Importálás…
# The button of the window a file is chosen in.
smart-import-prompt = Importálás
smart-imported = { $n ->
    [one] Egy intelligens postafiók importálva az Apple Mailből.
   *[other] { $n } intelligens postafiók importálva az Apple Mailből.
}
smart-import-none = Az Apple Mailben nincs olyan intelligens postafiók, amely ne lenne már itt.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Kihagyva egy olyan feltétel miatt, amely a Nimbrában nincs meg: { $names }.
smart-import-unreadable = Ez a fájl nem az Apple Mail intelligens postafiókjait tartalmazza. Válassza a(z) SyncedSmartMailboxes.plist fájlt.
# While the window a file is chosen in is open.
smart-import-which = Válassza a(z) SyncedSmartMailboxes.plist fájlt itt: ~/Library/Mail/V10/MailData. A Library mappa rejtett: nyomja meg a ⇧⌘G billentyűket, és írja be az útvonalat.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = Ez az iCloud által őrzött másolat, amely kissé elmaradhat. Ha inkább a Mail saját fájlját használná, válassza ki azt.
smart-import-file = Fájl kiválasztása…

## What a condition looks at

smart-field-message = Teljes üzenet
smart-field-from = Feladó
smart-field-recipient = Bármelyik címzett
smart-field-subject = Tárgy
smart-field-received = Érkezés dátuma
smart-field-account = Fiók
smart-field-flagged = Az üzenet csillagozott
smart-field-unflagged = Az üzenet nem csillagozott
smart-field-read = Az üzenet olvasott
smart-field-unread = Az üzenet olvasatlan
smart-field-in-mailbox = Ebben a postafiókban van
smart-field-not-in-mailbox = Nincs ebben a postafiókban
smart-field-attachments = Mellékletet tartalmaz
smart-field-attachment-name = Bármelyik melléklet neve

## How it matches

smart-how-contains = tartalmazza ezt
smart-how-contains-not = nem tartalmazza ezt
smart-how-begins = ezzel kezdődik
smart-how-ends = ezzel végződik
smart-how-is = pontosan ez
smart-how-is-not = nem ez
smart-how-today = a mai nap
smart-how-within = az elmúlt
smart-how-not-within = nem az elmúlt
