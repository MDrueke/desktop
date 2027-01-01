# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = ÄLYKKÄÄT POSTILAATIKOT
smart-new = Uusi älykäs postilaatikko
smart-edit = Muokkaa älykästä postilaatikkoa…
smart-delete = Poista älykäs postilaatikko

smart-title-new = Uusi älykäs postilaatikko
smart-title-edit = Muokkaa älykästä postilaatikkoa
smart-name = Nimi
smart-name-hint = Älykkään postilaatikon nimi
# Before and after the choice between any and all.
smart-match-before = Sisältää viestit, jotka täyttävät
smart-match-after = seuraavista ehdoista:
smart-match = Kuinka monen ehdon on täytyttävä
smart-any = vähintään yhden
smart-all = kaikki
smart-field = Mitä tarkistetaan
smart-how = Miten sen on vastattava
smart-value = Arvo
smart-value-hint = Arvo
smart-choose = Valitse…
# After a number of days.
smart-days = päivän aikana
smart-condition-a11y = Ehto { $n }
smart-remove = Poista ehto { $n }
smart-add = Lisää ehto
smart-include-trash = Sisällytä roskakorin viestit
smart-include-sent = Sisällytä lähetetyt viestit
smart-save = Tallenna
smart-too-long = Tämä on liikaa kerralla haettavaksi. Poista ehto tai lyhennä jotakin niistä.

## Settings › Smart mailboxes

settings-tab-smart = Älykkäät postilaatikot
settings-smart-what = Näyttää ehtonsa täyttävät viestit, olivatpa ne missä tahansa. Mitään ei siirretä.
settings-smart-none = Ei älykkäitä postilaatikoita
settings-smart-how = Luo sellainen valitsemalla Uusi älykäs postilaatikko tai painamalla sivupalkin +-painiketta.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Vähintään yksi: { $conditions }
settings-smart-all = Kaikki: { $conditions }
settings-smart-delete-detail = Sen näyttämät viestit pysyvät paikoillaan.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Tuo Apple Mailista
smart-import-what = Tuo älykkäät postilaatikot, jotka sinulla on tämän Macin Mailissa.
smart-import-choose = Tuo…
# The button of the window a file is chosen in.
smart-import-prompt = Tuo
smart-imported = { $n ->
    [one] Apple Mailista tuotiin älykäs postilaatikko.
   *[other] Apple Mailista tuotiin { $n } älykästä postilaatikkoa.
}
smart-import-none = Apple Mailissa ei ole älykästä postilaatikkoa, joka ei olisi jo täällä.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Jätetty pois ehdon vuoksi, jota Nimbrassa ei ole: { $names }.
smart-import-unreadable = Tiedosto ei sisällä Apple Mailin älykkäitä postilaatikoita. Valitse SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Valitse SyncedSmartMailboxes.plist kansiosta ~/Library/Mail/V10/MailData. Library-kansio on piilotettu: paina ⇧⌘G ja kirjoita polku.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = Tämä on iCloudin säilyttämä kopio, joka voi olla hieman jäljessä. Valitse Mailin oma tiedosto, jos haluat käyttää sitä.
smart-import-file = Valitse tiedosto…

## What a condition looks at

smart-field-message = Koko viesti
smart-field-from = Lähettäjä
smart-field-recipient = Joku vastaanottajista
smart-field-subject = Aihe
smart-field-received = Vastaanottopäivä
smart-field-account = Tili
smart-field-flagged = Viesti on tähdellinen
smart-field-unflagged = Viesti ei ole tähdellinen
smart-field-read = Viesti on luettu
smart-field-unread = Viesti on lukematon
smart-field-in-mailbox = Viesti on postilaatikossa
smart-field-not-in-mailbox = Viesti ei ole postilaatikossa
smart-field-attachments = Sisältää liitteitä
smart-field-attachment-name = Jonkin liitteen nimi

## How it matches

smart-how-contains = sisältää
smart-how-contains-not = ei sisällä
smart-how-begins = alkaa tekstillä
smart-how-ends = päättyy tekstiin
smart-how-is = on täsmälleen
smart-how-is-not = ei ole
smart-how-today = on tänään
smart-how-within = on viimeisten
smart-how-not-within = ei ole viimeisten
