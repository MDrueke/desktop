# Settings › General › Backup

settings-backup = Backup
settings-backup-title = Einstellungen sichern
# Shown under the buttons until one is used.
settings-backup-detail = Einstellungen, Konten, Signaturen, Vorlagen, Filter, Adressen, Notizen, Labelfarben, Farbregeln, intelligente Postfächer, Kurzbefehle, Schnellaktionen und Wischaktionen in einer Datei. Farbregeln und intelligente Postfächer enthalten die Adressen und Wörter, die du ihnen gegeben hast. Passwörter, Anmeldungen und E-Mails bleiben draußen. Die Datei ist nicht verschlüsselt.
settings-backup-export = Exportieren …

# The settings as a file someone edits by hand.
settings-file-title = Einstellungsdatei
settings-file-detail = Deine Einstellungen und Kurzbefehle als JSON, zum Bearbeiten oder zum Aufbewahren bei deinen anderen Konfigurationsdateien. Was du darin änderst, gilt, sobald du zu Nimbra zurückkehrst. Accounts bleiben draußen.
settings-file-open = Datei öffnen
settings-file-not-an-object = sie enthält keine Einstellungen
settings-file-not-read = Die Einstellungsdatei konnte nicht gelesen werden, und nichts wurde geändert: { $error }
settings-file-not-made = Die Einstellungsdatei konnte nicht erstellt werden: { $error }
settings-file-not-saved = Die Einstellungsdatei konnte nicht gesichert werden. Was du in den Einstellungen geändert hast, steht deshalb nicht darin: { $error }
settings-backup-import = Importieren …
# The button of the system's Open dialog.
settings-backup-import-prompt = Importieren
# { $error } is the system's reason, in English.
settings-backup-not-made = Das Backup konnte nicht erstellt werden: { $error }
# { $name } is the file's name.
settings-backup-saved = Gesichert als „{ $name }“. Bewahre die Datei an einem sicheren Ort auf.
settings-backup-saved-without-filters = Die Filter von { $accounts } konnten nicht gelesen werden und fehlen deshalb in der Datei.
settings-backup-not-saved = „{ $name }“ konnte nicht gesichert werden: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Die Datei konnte nicht geöffnet werden: { $error }
settings-backup-not-read = Die Datei konnte nicht gelesen werden: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Aus „{ $name }“ importiert.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Melde dich in der Seitenleiste bei { $accounts } an.
settings-backup-imported-templates-skipped =
    { $n ->
        [one] { $n } Vorlage konnte nicht hinzugefügt werden.
       *[other] { $n } Vorlagen konnten nicht hinzugefügt werden.
    }
settings-backup-imported-filters-skipped =
    { $n ->
        [one] { $n } Filter konnte nicht hinzugefügt werden.
       *[other] { $n } Filter konnten nicht hinzugefügt werden.
    }
settings-backup-imported-filters-failed = Die Filter von { $accounts } konnten nicht hinzugefügt werden.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] Aus „{ $name }“ importiert. Füge { $accounts } hinzu und importiere dann erneut, um die Signaturen zurückzuholen.
       *[other] Aus „{ $name }“ importiert. Füge { $accounts } hinzu und importiere dann erneut, um ihre Signaturen zurückzuholen.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by ", ".
settings-backup-list = { $rest } und { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Deine Einstellungen ersetzen?
settings-backup-replace = Ersetzen
# { $name } is the file's name.
settings-backup-replace-detail = Deine Einstellungen, Farbregeln, intelligenten Postfächer, Kurzbefehle, Schnellaktionen und Wischaktionen werden durch die aus „{ $name }“ ersetzt.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Deine Einstellungen, Farbregeln, intelligenten Postfächer, Kurzbefehle, Schnellaktionen und Wischaktionen werden durch die aus „{ $name }“ ersetzt, ebenso die Signaturen, Adressen und Labelfarben von { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } ist nicht auf diesem { -device }: Füge das Konto hinzu und importiere dann erneut, um seine Signaturen zurückzuholen.
       *[other] { $accounts } sind nicht auf diesem { -device }: Füge die Konten hinzu und importiere dann erneut, um ihre Signaturen zurückzuholen.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Außerdem wird { $accounts } hinzugefügt, abgemeldet: Melde dich danach an.
settings-backup-replace-spaces =
    { $n ->
        [one] Sein { $n } Bereich ersetzt deine.
       *[other] Seine { $n } Bereiche ersetzen deine.
    }
settings-backup-replace-templates =
    { $n ->
        [one] { $n } Vorlage kommt zu deinen hinzu.
       *[other] { $n } Vorlagen kommen zu deinen hinzu.
    }
settings-backup-replace-filters =
    { $n ->
        [one] { $n } Filter kommt zu deinen hinzu.
       *[other] { $n } Filter kommen zu deinen hinzu.
    }
settings-backup-replace-filters-trash =
    { $n ->
        [one] { $n } davon verschiebt E-Mails in den Papierkorb.
       *[other] { $n } davon verschieben E-Mails in den Papierkorb.
    }
