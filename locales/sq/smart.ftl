# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = KUTITË INTELIGJENTE
smart-new = Kuti e re inteligjente
smart-edit = Redakto kutinë inteligjente…
smart-delete = Fshi kutinë inteligjente

smart-title-new = Kuti e re inteligjente
smart-title-edit = Redakto kutinë inteligjente
smart-name = Emri
smart-name-hint = Emri i kutisë inteligjente
# Before and after the choice between any and all.
smart-match-before = Përmban mesazhe që plotësojnë
smart-match-after = kushtet e mëposhtme:
smart-match = Sa kushte duhet të plotësohen
smart-any = të paktën një nga
smart-all = të gjitha
smart-field = Çfarë kontrollon kushti
smart-how = Si duhet të përputhet
smart-value = Vlera
smart-value-hint = Vlera
smart-choose = Zgjidh…
# After a number of days.
smart-days = ditët e fundit
smart-condition-a11y = Kushti { $n }
smart-remove = Hiq kushtin { $n }
smart-add = Shto kusht
smart-include-trash = Përfshi mesazhet nga Koshi
smart-include-sent = Përfshi mesazhet nga Të dërguarat
smart-save = Ruaj
smart-too-long = Kjo është tepër për një kërkim të vetëm. Hiq një kusht ose shkurto një prej tyre.

## Settings › Smart mailboxes

settings-tab-smart = Kutitë inteligjente
settings-smart-what = Shfaq mesazhet që plotësojnë kushtet e saj, kudo që të jenë. Asgjë nuk zhvendoset.
settings-smart-none = Asnjë kuti inteligjente
settings-smart-how = Për të krijuar një, zgjidh Kuti e re inteligjente ose shtyp + në shiritin anësor.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Të paktën një nga: { $conditions }
settings-smart-all = Të gjitha: { $conditions }
settings-smart-delete-detail = Mesazhet që shfaq mbeten aty ku janë.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Importo nga Apple Mail
smart-import-what = Sjell kutitë inteligjente që ke në Mail në këtë Mac.
smart-import-choose = Importo…
# The button of the window a file is chosen in.
smart-import-prompt = Importo
smart-imported = { $n ->
    [one] U importua një kuti inteligjente nga Apple Mail.
   *[other] U importuan { $n } kuti inteligjente nga Apple Mail.
}
smart-import-none = Apple Mail nuk ka asnjë kuti inteligjente që nuk është tashmë këtu.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = U lanë jashtë, për një kusht që Nimbra nuk e ka: { $names }.
smart-import-unreadable = Ai skedar nuk përmban kutitë inteligjente të Apple Mail. Zgjidh SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Zgjidh SyncedSmartMailboxes.plist te ~/Library/Mail/V10/MailData. Dosja Library është e fshehur: shtyp ⇧⌘G dhe shkruaj shtegun.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = Kjo është kopja që ruan iCloud, e cila mund të jetë pak e vonuar. Zgjidh skedarin e vetë Mail për ta përdorur atë në vend të saj.
smart-import-file = Zgjidh skedarin…

## What a condition looks at

smart-field-message = I gjithë mesazhi
smart-field-from = Dërguesi
smart-field-recipient = Cilido marrës
smart-field-subject = Subjekti
smart-field-received = Data e marrjes
smart-field-account = Llogaria
smart-field-flagged = Mesazhi ka yll
smart-field-unflagged = Mesazhi nuk ka yll
smart-field-read = Mesazhi është i lexuar
smart-field-unread = Mesazhi është i palexuar
smart-field-in-mailbox = Mesazhi është në kutinë
smart-field-not-in-mailbox = Mesazhi nuk është në kutinë
smart-field-attachments = Ka bashkëngjitje
smart-field-attachment-name = Emri i një bashkëngjitjeje

## How it matches

smart-how-contains = përmban
smart-how-contains-not = nuk përmban
smart-how-begins = fillon me
smart-how-ends = mbaron me
smart-how-is = është
smart-how-is-not = nuk është
smart-how-today = është sot
smart-how-within = është në
smart-how-not-within = nuk është në
