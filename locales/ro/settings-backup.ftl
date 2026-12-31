# Settings › General › Backup

settings-backup = Backup
settings-backup-title = Fă backup setărilor
# Shown under the buttons until one is used.
settings-backup-detail = Preferințe, conturi, semnături, șabloane, filtre, adrese, note, culorile etichetelor, reguli de culoare, căsuțe poștale inteligente, scurtături, acțiuni rapide și acțiuni de glisare, într-un singur fișier. Regulile de culoare și căsuțele poștale inteligente conțin adresele și cuvintele pe care le-ați dat. Parolele, conectările și e-mailurile nu sunt incluse. Fișierul nu este criptat.
settings-backup-export = Exportă…

# The settings as a file someone edits by hand.
settings-file-title = Fișierul de setări
settings-file-detail = Preferințele și scurtăturile dvs. în format JSON, de editat sau de păstrat alături de celelalte fișiere de configurare. Ce modificați în el se aplică atunci când reveniți în Nimbra. Conturile nu sunt incluse.
settings-file-open = Deschide fișierul
settings-file-not-an-object = nu conține setări
settings-file-not-read = Fișierul de setări nu a putut fi citit și nu s-a modificat nimic: { $error }
settings-file-not-made = Fișierul de setări nu a putut fi creat: { $error }
settings-file-not-saved = Fișierul de setări nu a putut fi salvat, așa că nu conține ce ați modificat în Setări: { $error }
settings-backup-import = Importă…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importă
# { $error } is the system's reason, in English.
settings-backup-not-made = Backupul nu a putut fi creat: { $error }
# { $name } is the file's name.
settings-backup-saved = Salvat ca „{ $name }”. Păstrați-l într-un loc sigur.
settings-backup-saved-without-filters = Filtrele pentru { $accounts } nu au putut fi citite, așa că nu sunt incluse.
settings-backup-not-saved = „{ $name }” nu a putut fi salvat: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Nu a putut fi deschis: { $error }
settings-backup-not-read = Nu a putut fi citit: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Importat din „{ $name }”.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Conectați-vă la { $accounts } din bara laterală.
settings-backup-imported-templates-skipped =
    { $n ->
        [one] { $n } șablon nu a putut fi adăugat.
        [few] { $n } șabloane nu au putut fi adăugate.
       *[other] { $n } de șabloane nu au putut fi adăugate.
    }
settings-backup-imported-filters-skipped =
    { $n ->
        [one] { $n } filtru nu a putut fi adăugat.
        [few] { $n } filtre nu au putut fi adăugate.
       *[other] { $n } de filtre nu au putut fi adăugate.
    }
settings-backup-imported-filters-failed = Filtrele pentru { $accounts } nu au putut fi adăugate.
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
settings-backup-replace-detail = Preferințele, regulile de culoare, căsuțele poștale inteligente, scurtăturile, acțiunile rapide și acțiunile de glisare devin cele din „{ $name }”.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Preferințele, regulile de culoare, căsuțele poștale inteligente, scurtăturile, acțiunile rapide și acțiunile de glisare devin cele din „{ $name }”, la fel și semnăturile, adresele și culorile etichetelor pentru { $accounts }.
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
        [one] Spațiul său ({ $n }) le înlocuiește pe ale dvs.
        [few] Cele { $n } spații ale sale le înlocuiesc pe ale dvs.
       *[other] Cele { $n } de spații ale sale le înlocuiesc pe ale dvs.
    }
settings-backup-replace-templates =
    { $n ->
        [one] Adaugă { $n } șablon la ale dvs.
        [few] Adaugă { $n } șabloane la ale dvs.
       *[other] Adaugă { $n } de șabloane la ale dvs.
    }
settings-backup-replace-filters =
    { $n ->
        [one] Adaugă { $n } filtru la ale dvs.
        [few] Adaugă { $n } filtre la ale dvs.
       *[other] Adaugă { $n } de filtre la ale dvs.
    }
settings-backup-replace-filters-trash = { $n } dintre ele mută e-mailuri în coșul de gunoi.
