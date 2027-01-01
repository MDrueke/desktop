# Settings › General › Backup

settings-backup = Sikkerhedskopi
settings-backup-title = Sikkerhedskopiér indstillinger
# Shown under the buttons until one is used.
settings-backup-detail = Præferencer, konti, signaturer, skabeloner, filtre, adresser, noter, etiketfarver, farveregler, smarte postkasser, genveje, hurtighandlinger og strygehandlinger i én fil. Farveregler og smarte postkasser indeholder de adresser og ord, du har givet dem. Adgangskoder, logins og mail er ikke med. Filen er ikke krypteret.
settings-backup-export = Eksportér…

# The settings as a file someone edits by hand.
settings-file-title = Indstillingsfil
settings-file-detail = Dine præferencer og genveje som JSON, så du kan redigere dem eller have dem sammen med dine andre konfigurationsfiler. Det, du ændrer i filen, træder i kraft, når du vender tilbage til Nimbra. Konti er ikke med.
settings-file-open = Åbn fil
settings-file-not-an-object = den indeholder ingen indstillinger
settings-file-not-read = Indstillingsfilen kunne ikke læses, og intet blev ændret: { $error }
settings-file-not-made = Indstillingsfilen kunne ikke laves: { $error }
settings-file-not-saved = Indstillingsfilen kunne ikke gemmes, så det, du ændrede i Indstillinger, er ikke med i den: { $error }
settings-backup-import = Importér…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importér
# { $error } is the system's reason, in English.
settings-backup-not-made = Sikkerhedskopien kunne ikke laves: { $error }
# { $name } is the file's name.
settings-backup-saved = Gemt som “{ $name }”. Opbevar den et sikkert sted.
settings-backup-saved-without-filters = Filtrene for { $accounts } kunne ikke læses, så de er ikke med.
settings-backup-not-saved = “{ $name }” kunne ikke gemmes: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Den kunne ikke åbnes: { $error }
settings-backup-not-read = Den kunne ikke læses: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Importeret fra “{ $name }”.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Log ind på { $accounts } fra sidebjælken.
settings-backup-imported-templates-skipped =
    { $n ->
        [one] { $n } skabelon kunne ikke tilføjes.
       *[other] { $n } skabeloner kunne ikke tilføjes.
    }
settings-backup-imported-filters-skipped =
    { $n ->
        [one] { $n } filter kunne ikke tilføjes.
       *[other] { $n } filtre kunne ikke tilføjes.
    }
settings-backup-imported-filters-failed = Filtrene for { $accounts } kunne ikke tilføjes.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] Importeret fra “{ $name }”. Tilføj { $accounts }, og importér igen for at få kontoens signaturer tilbage.
       *[other] Importeret fra “{ $name }”. Tilføj { $accounts }, og importér igen for at få deres signaturer tilbage.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by ", ".
settings-backup-list = { $rest } og { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Erstat dine indstillinger?
settings-backup-replace = Erstat
# { $name } is the file's name.
settings-backup-replace-detail = Dine præferencer, farveregler, smarte postkasser, genveje, hurtighandlinger og strygehandlinger bliver dem i “{ $name }”.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Dine præferencer, farveregler, smarte postkasser, genveje, hurtighandlinger og strygehandlinger bliver dem i “{ $name }”, og det samme gør signaturer, adresser og etiketfarver for { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } er ikke på denne { -device }: tilføj kontoen, og importér igen for at få dens signaturer tilbage.
       *[other] { $accounts } er ikke på denne { -device }: tilføj dem, og importér igen for at få deres signaturer tilbage.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Den tilføjer også { $accounts }, logget ud: log ind, når den er færdig.
settings-backup-replace-spaces =
    { $n ->
        [one] Dens { $n } område erstatter dine.
       *[other] Dens { $n } områder erstatter dine.
    }
settings-backup-replace-templates =
    { $n ->
        [one] Den føjer { $n } skabelon til dine.
       *[other] Den føjer { $n } skabeloner til dine.
    }
settings-backup-replace-filters =
    { $n ->
        [one] Den føjer { $n } filter til dine.
       *[other] Den føjer { $n } filtre til dine.
    }
settings-backup-replace-filters-trash = { $n } af dem flytter mail til papirkurven.
