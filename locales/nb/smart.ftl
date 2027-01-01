# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = SMARTE POSTBOKSER
smart-new = Ny smart postboks
smart-edit = Rediger smart postboks…
smart-delete = Slett smart postboks

smart-title-new = Ny smart postboks
smart-title-edit = Rediger smart postboks
smart-name = Navn
smart-name-hint = Navn på smart postboks
# Before and after the choice between any and all.
smart-match-before = Inneholder meldinger som oppfyller
smart-match-after = følgende vilkår:
smart-match = Hvor mange av vilkårene som må oppfylles
smart-any = minst ett av
smart-all = alle
smart-field = Hva som skal sjekkes
smart-how = Hvordan det skal stemme
smart-value = Verdi
smart-value-hint = Verdi
smart-choose = Velg…
# After a number of days.
smart-days = dager
smart-condition-a11y = Vilkår { $n }
smart-remove = Fjern vilkår { $n }
smart-add = Legg til vilkår
smart-include-trash = Ta med meldinger fra Papirkurv
smart-include-sent = Ta med meldinger fra Sendt
smart-save = Lagre
smart-too-long = Det er for mye å søke etter på én gang. Fjern en betingelse eller gjør en kortere.

## Settings › Smart mailboxes

settings-tab-smart = Smarte postbokser
settings-smart-what = Viser meldingene som oppfyller vilkårene, uansett hvor de er. Ingenting flyttes.
settings-smart-none = Ingen smarte postbokser
settings-smart-how = Velg Ny smart postboks, eller trykk på + i sidepanelet, for å lage en.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Minst ett av: { $conditions }
settings-smart-all = Alle: { $conditions }
settings-smart-delete-detail = Meldingene den viser, blir der de er.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Importer fra Apple Mail
smart-import-what = Henter de smarte postboksene du har i Mail på denne Macen.
smart-import-choose = Importer…
# The button of the window a file is chosen in.
smart-import-prompt = Importer
smart-imported = { $n ->
    [one] Importerte en smart postboks fra Apple Mail.
   *[other] Importerte { $n } smarte postbokser fra Apple Mail.
}
smart-import-none = Apple Mail har ingen smart postboks som ikke allerede er her.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Utelatt på grunn av et vilkår Nimbra ikke har: { $names }.
smart-import-unreadable = Den filen inneholder ikke de smarte postboksene i Apple Mail. Velg SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Velg SyncedSmartMailboxes.plist i ~/Library/Mail/V10/MailData. Mappen Library er skjult: Trykk på ⇧⌘G og skriv inn banen.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = Dette er kopien iCloud har, og den kan ligge litt etter. Velg Mails egen fil for å bruke den i stedet.
smart-import-file = Velg fil…

## What a condition looks at

smart-field-message = Hele meldingen
smart-field-from = Fra
smart-field-recipient = En av mottakerne
smart-field-subject = Emne
smart-field-received = Mottaksdato
smart-field-account = Konto
smart-field-flagged = Meldingen har stjerne
smart-field-unflagged = Meldingen har ikke stjerne
smart-field-read = Meldingen er lest
smart-field-unread = Meldingen er ulest
smart-field-in-mailbox = Meldingen er i postboksen
smart-field-not-in-mailbox = Meldingen er ikke i postboksen
smart-field-attachments = Inneholder vedlegg
smart-field-attachment-name = Navn på et vedlegg

## How it matches

smart-how-contains = inneholder
smart-how-contains-not = inneholder ikke
smart-how-begins = begynner med
smart-how-ends = slutter med
smart-how-is = er lik
smart-how-is-not = er ikke
smart-how-today = er i dag
smart-how-within = er innenfor de siste
smart-how-not-within = er ikke innenfor de siste
