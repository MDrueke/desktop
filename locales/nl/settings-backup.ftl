# Settings › General › Backup

settings-backup = Reservekopie
settings-backup-title = Maak een reservekopie van instellingen
# Shown under the buttons until one is used.
settings-backup-detail = Voorkeuren, accounts, handtekeningen, adressen, notities, labelkleuren, sneltoetsen en veegacties, in één bestand. Wachtwoorden, inloggegevens en e-mail blijven erbuiten. Het bestand is niet versleuteld.
settings-backup-export = Exporteer…
settings-backup-import = Importeer…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importeer
# { $error } is the system's reason, in English.
settings-backup-not-made = De reservekopie kon niet worden gemaakt: { $error }
# { $name } is the file's name.
settings-backup-saved = Bewaard als “{ $name }”. Bewaar het op een veilige plek.
settings-backup-not-saved = “{ $name }” kon niet worden bewaard: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Het kon niet worden geopend: { $error }
settings-backup-not-read = Het kon niet worden gelezen: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Geïmporteerd uit “{ $name }”.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Log in bij { $accounts } vanuit de zijbalk.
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
settings-backup-replace-detail = Je voorkeuren, sneltoetsen en veegacties worden die uit “{ $name }”.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Je voorkeuren, sneltoetsen en veegacties worden die uit “{ $name }”, en dat geldt ook voor de handtekeningen, adressen en labelkleuren van { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } staat niet op deze { -device }: voeg het toe en importeer opnieuw om de handtekeningen ervan terug te halen.
       *[other] { $accounts } staan niet op deze { -device }: voeg ze toe en importeer opnieuw om hun handtekeningen terug te halen.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Het voegt ook { $accounts } toe, uitgelogd: log in zodra het klaar is.
settings-backup-replace-spaces = De { $n } ruimtes erin vervangen de jouwe.
