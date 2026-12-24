# Settings › General › Backup

settings-backup = Backup
settings-backup-title = Fă backup setărilor
# Shown under the buttons until one is used.
settings-backup-detail = Preferințe, conturi, semnături, adrese, note, culorile etichetelor, scurtături și acțiuni de glisare, într-un singur fișier. Parolele, conectările și e-mailurile nu sunt incluse. Fișierul nu este criptat.
settings-backup-export = Exportă…
settings-backup-import = Importă…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importă
# { $error } is the system's reason, in English.
settings-backup-not-made = Backupul nu a putut fi creat: { $error }
# { $name } is the file's name.
settings-backup-saved = Salvat ca „{ $name }”. Păstrați-l într-un loc sigur.
settings-backup-not-saved = „{ $name }” nu a putut fi salvat: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Nu a putut fi deschis: { $error }
settings-backup-not-read = Nu a putut fi citit: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Importat din „{ $name }”.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Conectați-vă la { $accounts } din bara laterală.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] Importat din „{ $name }”. Adăugați { $accounts }, apoi importați din nou pentru a-i recupera semnăturile.
        [few] Importat din „{ $name }”. Adăugați { $accounts }, apoi importați din nou pentru a le recupera semnăturile.
       *[other] Importat din „{ $name }”. Adăugați { $accounts }, apoi importați din nou pentru a le recupera semnăturile.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by the
# separator below.
settings-backup-list = { $rest } și { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Înlocuiți setările?
settings-backup-replace = Înlocuiește
# { $name } is the file's name.
settings-backup-replace-detail = Preferințele, scurtăturile și acțiunile de glisare devin cele din „{ $name }”.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Preferințele, scurtăturile și acțiunile de glisare devin cele din „{ $name }”, la fel și semnăturile, adresele și culorile etichetelor pentru { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } nu este pe acest { -device }: adăugați-l, apoi importați din nou pentru a-i recupera semnăturile.
        [few] { $accounts } nu sunt pe acest { -device }: adăugați-le, apoi importați din nou pentru a le recupera semnăturile.
       *[other] { $accounts } nu sunt pe acest { -device }: adăugați-le, apoi importați din nou pentru a le recupera semnăturile.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Adaugă și { $accounts }, deconectat: conectați-vă după ce se termină.
settings-backup-replace-spaces =
    { $n ->
        [few] Cele { $n } spații ale sale le înlocuiesc pe ale dvs.
       *[other] Cele { $n } de spații ale sale le înlocuiesc pe ale dvs.
    }
