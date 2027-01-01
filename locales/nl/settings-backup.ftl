# Settings › General › Backup

settings-backup = Reservekopie
settings-backup-title = Maak een reservekopie van instellingen
# Shown under the buttons until one is used.
settings-backup-detail = Voorkeuren, accounts, handtekeningen, sjablonen, filters, adressen, notities, labelkleuren, kleurregels, slimme postbussen, sneltoetsen, snelle acties en veegacties, in één bestand. Kleurregels en slimme postbussen bevatten de adressen en woorden die je erin hebt gezet. Wachtwoorden, inloggegevens en e-mail blijven erbuiten. Het bestand is niet versleuteld.
settings-backup-export = Exporteer…

# The settings as a file someone edits by hand.
settings-file-title = Instellingenbestand
settings-file-detail = Je voorkeuren en sneltoetsen als JSON, om te bewerken of bij je andere configuratiebestanden te bewaren. Wat je erin wijzigt, geldt zodra je terugkeert naar Nimbra. Accounts blijven erbuiten.
settings-file-open = Open bestand
settings-file-not-an-object = het bevat geen instellingen
settings-file-not-read = Het instellingenbestand kon niet worden gelezen en er is niets gewijzigd: { $error }
settings-file-not-made = Het instellingenbestand kon niet worden gemaakt: { $error }
settings-file-not-saved = Het instellingenbestand kon niet worden bewaard, dus wat je in Instellingen hebt gewijzigd staat er niet in: { $error }
settings-backup-import = Importeer…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importeer
# { $error } is the system's reason, in English.
settings-backup-not-made = De reservekopie kon niet worden gemaakt: { $error }
# { $name } is the file's name.
settings-backup-saved = Bewaard als “{ $name }”. Bewaar het op een veilige plek.
settings-backup-saved-without-filters = De filters van { $accounts } konden niet worden gelezen en staan er dus niet in.
settings-backup-not-saved = “{ $name }” kon niet worden bewaard: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Het kon niet worden geopend: { $error }
settings-backup-not-read = Het kon niet worden gelezen: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Geïmporteerd uit “{ $name }”.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Log in bij { $accounts } vanuit de zijbalk.
settings-backup-imported-templates-skipped =
    { $n ->
        [one] { $n } sjabloon kon niet worden toegevoegd.
       *[other] { $n } sjablonen konden niet worden toegevoegd.
    }
settings-backup-imported-filters-skipped =
    { $n ->
        [one] { $n } filter kon niet worden toegevoegd.
       *[other] { $n } filters konden niet worden toegevoegd.
    }
settings-backup-imported-filters-failed = De filters van { $accounts } konden niet worden toegevoegd.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] Geïmporteerd uit “{ $name }”. Voeg { $accounts } toe en importeer opnieuw om de handtekeningen ervan terug te halen.
       *[other] Geïmporteerd uit “{ $name }”. Voeg { $accounts } toe en importeer opnieuw om hun handtekeningen terug te halen.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by ", ".
settings-backup-list = { $rest } en { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Je instellingen vervangen?
settings-backup-replace = Vervang
# { $name } is the file's name.
settings-backup-replace-detail = Je voorkeuren, kleurregels, slimme postbussen, sneltoetsen, snelle acties en veegacties worden die uit “{ $name }”.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Je voorkeuren, kleurregels, slimme postbussen, sneltoetsen, snelle acties en veegacties worden die uit “{ $name }”, en dat geldt ook voor de handtekeningen, adressen en labelkleuren van { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } staat niet op deze { -device }: voeg het toe en importeer opnieuw om de handtekeningen ervan terug te halen.
       *[other] { $accounts } staan niet op deze { -device }: voeg ze toe en importeer opnieuw om hun handtekeningen terug te halen.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Het voegt ook { $accounts } toe, uitgelogd: log in zodra het klaar is.
settings-backup-replace-spaces =
    { $n ->
        [one] De { $n } ruimte erin vervangt de jouwe.
       *[other] De { $n } ruimtes erin vervangen de jouwe.
    }
settings-backup-replace-templates =
    { $n ->
        [one] Het voegt { $n } sjabloon toe aan de jouwe.
       *[other] Het voegt { $n } sjablonen toe aan de jouwe.
    }
settings-backup-replace-filters =
    { $n ->
        [one] Het voegt { $n } filter toe aan de jouwe.
       *[other] Het voegt { $n } filters toe aan de jouwe.
    }
settings-backup-replace-filters-trash =
    { $n ->
        [one] { $n } daarvan verplaatst mail naar de prullenmand.
       *[other] { $n } daarvan verplaatsen mail naar de prullenmand.
    }
