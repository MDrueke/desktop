# Settings › General › Backup

settings-backup = Kopja rezervë
settings-backup-title = Ruani një kopje të preferencave
# Shown under the buttons until one is used.
settings-backup-detail = Preferencat, llogaritë, nënshkrimet, shabllonet, filtrat, adresat, shënimet, ngjyrat e etiketave, rregullat e ngjyrave, kutitë inteligjente, shkurtoret, veprimet e shpejta dhe veprimet me rrëshqitje, në një skedar. Rregullat e ngjyrave dhe kutitë inteligjente mbajnë adresat dhe fjalët që u keni dhënë. Fjalëkalimet, hyrjet dhe posta mbeten jashtë. Skedari nuk është i enkriptuar.
settings-backup-export = Eksporto…

# The settings as a file someone edits by hand.
settings-file-title = Skedari i preferencave
settings-file-detail = Preferencat dhe shkurtoret tuaja si JSON, për t’i redaktuar ose për t’i mbajtur me skedarët e tjerë të konfigurimit. Ajo që ndryshoni në të hyn në fuqi kur ktheheni te Nimbra. Llogaritë mbeten jashtë.
settings-file-open = Hap skedarin
settings-file-not-an-object = nuk përmban preferenca
settings-file-not-read = Skedari i preferencave nuk u lexua dot dhe asgjë nuk ndryshoi: { $error }
settings-file-not-made = Skedari i preferencave nuk u krijua: { $error }
settings-file-not-saved = Skedari i preferencave nuk u ruajt, ndaj ajo që ndryshuat te Preferencat nuk është në të: { $error }
settings-backup-import = Importo…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importo
# { $error } is the system's reason, in English.
settings-backup-not-made = Kopja rezervë nuk u krijua: { $error }
# { $name } is the file's name.
settings-backup-saved = U ruajt si “{ $name }”. Mbajeni diku të sigurt.
settings-backup-saved-without-filters = Filtrat e { $accounts } nuk mund të lexoheshin, prandaj nuk janë në skedar.
settings-backup-not-saved = “{ $name }” nuk u ruajt: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Nuk u hap dot: { $error }
settings-backup-not-read = Nuk u lexua dot: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = U importua nga “{ $name }”.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Hyni në { $accounts } nga shiriti anësor.
settings-backup-imported-templates-skipped =
    { $n ->
        [one] { $n } shabllon nuk mund të shtohej.
       *[other] { $n } shabllone nuk mund të shtoheshin.
    }
settings-backup-imported-filters-skipped =
    { $n ->
        [one] { $n } filtër nuk mund të shtohej.
       *[other] { $n } filtra nuk mund të shtoheshin.
    }
settings-backup-imported-filters-failed = Filtrat e { $accounts } nuk mund të shtoheshin.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] U importua nga “{ $name }”. Shtoni { $accounts }, pastaj importoni përsëri për të rikthyer nënshkrimet e saj.
       *[other] U importua nga “{ $name }”. Shtoni { $accounts }, pastaj importoni përsëri për të rikthyer nënshkrimet e tyre.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by ", ".
settings-backup-list = { $rest } dhe { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Të zëvendësohen preferencat tuaja?
settings-backup-replace = Zëvendëso
# { $name } is the file's name.
settings-backup-replace-detail = Preferencat, rregullat e ngjyrave, kutitë inteligjente, shkurtoret, veprimet e shpejta dhe veprimet tuaja me rrëshqitje bëhen ato të “{ $name }”.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Preferencat, rregullat e ngjyrave, kutitë inteligjente, shkurtoret, veprimet e shpejta dhe veprimet tuaja me rrëshqitje bëhen ato të “{ $name }”, po ashtu edhe nënshkrimet, adresat dhe ngjyrat e etiketave të { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } nuk është në këtë { -device }: shtojeni, pastaj importoni përsëri për të rikthyer nënshkrimet e saj.
       *[other] { $accounts } nuk janë në këtë { -device }: shtojini, pastaj importoni përsëri për të rikthyer nënshkrimet e tyre.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Shton gjithashtu { $accounts }, pa hyrë: hyni sapo të mbarojë.
settings-backup-replace-spaces =
    { $n ->
        [one] { $n } hapësira e tij zëvendëson tuajat.
       *[other] { $n } hapësirat e tij zëvendësojnë tuajat.
    }
settings-backup-replace-templates =
    { $n ->
        [one] Shton { $n } shabllon te tuajat.
       *[other] Shton { $n } shabllone te tuajat.
    }
settings-backup-replace-filters =
    { $n ->
        [one] Shton { $n } filtër te tuajat.
       *[other] Shton { $n } filtra te tuajat.
    }
settings-backup-replace-filters-trash =
    { $n ->
        [one] { $n } prej tyre zhvendos postë te koshi.
       *[other] { $n } prej tyre zhvendosin postë te koshi.
    }
