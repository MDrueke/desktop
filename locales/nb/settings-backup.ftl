# Settings › General › Backup

settings-backup = Sikkerhetskopi
settings-backup-title = Sikkerhetskopier innstillinger
# Shown under the buttons until one is used.
settings-backup-detail = Valg, kontoer, signaturer, maler, filtre, adresser, notater, etikettfarger, fargeregler, smarte postbokser, snarveier, hurtighandlinger og sveipehandlinger, i én fil. Fargeregler og smarte postbokser inneholder adressene og ordene du har gitt dem. Passord, pålogginger og e-post er ikke med. Filen er ikke kryptert.
settings-backup-export = Eksporter…

# The settings as a file someone edits by hand.
settings-file-title = Innstillingsfil
settings-file-detail = Valgene og snarveiene dine som JSON, til å redigere eller ha sammen med de andre konfigurasjonsfilene dine. Det du endrer i filen, trer i kraft når du kommer tilbake til Nimbra. Kontoer er ikke med.
settings-file-open = Åpne fil
settings-file-not-an-object = den inneholder ingen innstillinger
settings-file-not-read = Innstillingsfilen kunne ikke leses, og ingenting ble endret: { $error }
settings-file-not-made = Innstillingsfilen kunne ikke lages: { $error }
settings-file-not-saved = Innstillingsfilen kunne ikke lagres, så det du endret i Innstillinger, er ikke med i den: { $error }
settings-backup-import = Importer…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importer
# { $error } is the system's reason, in English.
settings-backup-not-made = Sikkerhetskopien kunne ikke lages: { $error }
# { $name } is the file's name.
settings-backup-saved = Lagret som «{ $name }». Oppbevar den et trygt sted.
settings-backup-saved-without-filters = Filtrene for { $accounts } kunne ikke leses, så de er ikke med.
settings-backup-not-saved = «{ $name }» kunne ikke lagres: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Den kunne ikke åpnes: { $error }
settings-backup-not-read = Den kunne ikke leses: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Importert fra «{ $name }».
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Logg på { $accounts } fra sidepanelet.
settings-backup-imported-templates-skipped =
    { $n ->
        [one] { $n } mal kunne ikke legges til.
       *[other] { $n } maler kunne ikke legges til.
    }
settings-backup-imported-filters-skipped =
    { $n ->
        [one] { $n } filter kunne ikke legges til.
       *[other] { $n } filtre kunne ikke legges til.
    }
settings-backup-imported-filters-failed = Filtrene for { $accounts } kunne ikke legges til.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] Importert fra «{ $name }». Legg til { $accounts }, og importer så igjen for å få tilbake signaturene.
       *[other] Importert fra «{ $name }». Legg til { $accounts }, og importer så igjen for å få tilbake signaturene deres.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by ", ".
settings-backup-list = { $rest } og { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Vil du erstatte innstillingene dine?
settings-backup-replace = Erstatt
# { $name } is the file's name.
settings-backup-replace-detail = Valgene, fargereglene, de smarte postboksene, snarveiene, hurtighandlingene og sveipehandlingene dine blir de som er i «{ $name }».
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Valgene, fargereglene, de smarte postboksene, snarveiene, hurtighandlingene og sveipehandlingene dine blir de som er i «{ $name }», og det samme gjelder signaturene, adressene og etikettfargene til { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } finnes ikke på denne { -device }: legg den til, og importer så igjen for å få tilbake signaturene.
       *[other] { $accounts } finnes ikke på denne { -device }: legg dem til, og importer så igjen for å få tilbake signaturene deres.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Den legger også til { $accounts }, avlogget: logg på når den er ferdig.
settings-backup-replace-spaces =
    { $n ->
        [one] Dens { $n } område erstatter dine.
       *[other] Dens { $n } områder erstatter dine.
    }
settings-backup-replace-templates =
    { $n ->
        [one] Den legger til { $n } mal i tillegg til dine.
       *[other] Den legger til { $n } maler i tillegg til dine.
    }
settings-backup-replace-filters =
    { $n ->
        [one] Den legger til { $n } filter i tillegg til dine.
       *[other] Den legger til { $n } filtre i tillegg til dine.
    }
settings-backup-replace-filters-trash = { $n } av dem flytter e-post til papirkurven.
