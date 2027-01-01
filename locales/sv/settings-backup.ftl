# Settings › General › Backup

settings-backup = Säkerhetskopia
settings-backup-title = Säkerhetskopiera inställningar
# Shown under the buttons until one is used.
settings-backup-detail = Inställningar, konton, signaturer, mallar, filter, adresser, anteckningar, etikettfärger, färgregler, smarta brevlådor, kortkommandon, snabbåtgärder och svepåtgärder, i en fil. Färgregler och smarta brevlådor innehåller de adresser och ord som du har angett. Lösenord, inloggningar och e-post ingår inte. Filen är inte krypterad.
settings-backup-export = Exportera…

# The settings as a file someone edits by hand.
settings-file-title = Inställningsfil
settings-file-detail = Dina inställningar och kortkommandon som JSON, att redigera eller ha tillsammans med dina andra konfigurationsfiler. Det du ändrar i filen börjar gälla när du kommer tillbaka till Nimbra. Konton ingår inte.
settings-file-open = Öppna fil
settings-file-not-an-object = den innehåller inga inställningar
settings-file-not-read = Inställningsfilen kunde inte läsas och inget ändrades: { $error }
settings-file-not-made = Inställningsfilen kunde inte skapas: { $error }
settings-file-not-saved = Inställningsfilen kunde inte sparas, så det du ändrade i Inställningar finns inte i den: { $error }
settings-backup-import = Importera…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importera
# { $error } is the system's reason, in English.
settings-backup-not-made = Säkerhetskopian kunde inte skapas: { $error }
# { $name } is the file's name.
settings-backup-saved = Sparad som ”{ $name }”. Förvara den på ett säkert ställe.
settings-backup-saved-without-filters = Filtren för { $accounts } kunde inte läsas, så de är inte med.
settings-backup-not-saved = ”{ $name }” kunde inte sparas: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Den kunde inte öppnas: { $error }
settings-backup-not-read = Den kunde inte läsas: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Importerat från ”{ $name }”.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Logga in på { $accounts } från sidofältet.
settings-backup-imported-templates-skipped =
    { $n ->
        [one] { $n } mall kunde inte läggas till.
       *[other] { $n } mallar kunde inte läggas till.
    }
settings-backup-imported-filters-skipped = { $n } filter kunde inte läggas till.
settings-backup-imported-filters-failed = Filtren för { $accounts } kunde inte läggas till.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] Importerat från ”{ $name }”. Lägg till { $accounts } och importera sedan igen för att få tillbaka dess signaturer.
       *[other] Importerat från ”{ $name }”. Lägg till { $accounts } och importera sedan igen för att få tillbaka deras signaturer.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by ", ".
settings-backup-list = { $rest } och { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Ersätta dina inställningar?
settings-backup-replace = Ersätt
# { $name } is the file's name.
settings-backup-replace-detail = Dina inställningar, färgregler, smarta brevlådor, kortkommandon, snabbåtgärder och svepåtgärder ersätts med dem i ”{ $name }”.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Dina inställningar, färgregler, smarta brevlådor, kortkommandon, snabbåtgärder och svepåtgärder ersätts med dem i ”{ $name }”, liksom signaturer, adresser och etikettfärger för { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } finns inte på din { -device }: lägg till kontot och importera sedan igen för att få tillbaka dess signaturer.
       *[other] { $accounts } finns inte på din { -device }: lägg till kontona och importera sedan igen för att få tillbaka deras signaturer.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Den lägger också till { $accounts }, utloggat: logga in när den är klar.
settings-backup-replace-spaces =
    { $n ->
        [one] Dess { $n } område ersätter dina.
       *[other] Dess { $n } områden ersätter dina.
    }
settings-backup-replace-templates =
    { $n ->
        [one] Den lägger till { $n } mall utöver dina.
       *[other] Den lägger till { $n } mallar utöver dina.
    }
settings-backup-replace-filters = Den lägger till { $n } filter utöver dina.
settings-backup-replace-filters-trash = { $n } av dem flyttar e-post till papperskorgen.
