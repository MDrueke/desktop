# Settings › General › Backup

settings-backup = Backup
settings-backup-title = Backup delle impostazioni
# Shown under the buttons until one is used.
settings-backup-detail = Preferenze, account, firme, modelli, filtri, indirizzi, note, colori delle etichette, regole di colore, caselle smart, scorciatoie, azioni rapide e azioni di scorrimento, in un unico file. Le regole di colore e le caselle smart contengono gli indirizzi e le parole che hai indicato. Password, accessi e posta restano fuori. Il file non è crittografato.
settings-backup-export = Esporta…

# The settings as a file someone edits by hand.
settings-file-title = File delle impostazioni
settings-file-detail = Le tue preferenze e scorciatoie in formato JSON, da modificare o tenere con gli altri tuoi file di configurazione. Ciò che cambi nel file ha effetto quando torni in Nimbra. Gli account restano fuori.
settings-file-open = Apri file
settings-file-not-an-object = non contiene impostazioni
settings-file-not-read = Impossibile leggere il file delle impostazioni; non è stato modificato nulla: { $error }
settings-file-not-made = Impossibile creare il file delle impostazioni: { $error }
settings-file-not-saved = Impossibile salvare il file delle impostazioni, quindi non contiene ciò che hai cambiato in Impostazioni: { $error }
settings-backup-import = Importa…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importa
# { $error } is the system's reason, in English.
settings-backup-not-made = Impossibile creare il backup: { $error }
# { $name } is the file's name.
settings-backup-saved = Salvato come «{ $name }». Conservalo in un posto sicuro.
settings-backup-saved-without-filters = Non è stato possibile leggere i filtri di { $accounts }, quindi non sono inclusi.
settings-backup-not-saved = Impossibile salvare «{ $name }»: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Impossibile aprirlo: { $error }
settings-backup-not-read = Impossibile leggerlo: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Importato da «{ $name }».
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Accedi a { $accounts } dalla barra laterale.
settings-backup-imported-templates-skipped =
    { $n ->
        [one] Non è stato possibile aggiungere { $n } modello.
       *[other] Non è stato possibile aggiungere { $n } modelli.
    }
settings-backup-imported-filters-skipped =
    { $n ->
        [one] Non è stato possibile aggiungere { $n } filtro.
       *[other] Non è stato possibile aggiungere { $n } filtri.
    }
settings-backup-imported-filters-failed = Non è stato possibile aggiungere i filtri di { $accounts }.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] Importato da «{ $name }». Aggiungi { $accounts }, poi importa di nuovo per recuperarne le firme.
       *[other] Importato da «{ $name }». Aggiungi { $accounts }, poi importa di nuovo per recuperarne le firme.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by ", ".
settings-backup-list = { $rest } e { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Sostituire le tue impostazioni?
settings-backup-replace = Sostituisci
# { $name } is the file's name.
settings-backup-replace-detail = Preferenze, regole di colore, caselle smart, scorciatoie, azioni rapide e azioni di scorrimento diventano quelle di «{ $name }».
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Preferenze, regole di colore, caselle smart, scorciatoie, azioni rapide e azioni di scorrimento diventano quelle di «{ $name }», così come firme, indirizzi e colori delle etichette di { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } non è su questo { -device }: aggiungilo, poi importa di nuovo per recuperarne le firme.
       *[other] { $accounts } non sono su questo { -device }: aggiungili, poi importa di nuovo per recuperarne le firme.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Aggiunge anche { $accounts }, senza accesso: accedi al termine.
settings-backup-replace-spaces =
    { $n ->
        [one] Il suo { $n } spazio sostituisce i tuoi.
       *[other] I suoi { $n } spazi sostituiscono i tuoi.
    }
settings-backup-replace-templates =
    { $n ->
        [one] Aggiunge { $n } modello ai tuoi.
       *[other] Aggiunge { $n } modelli ai tuoi.
    }
settings-backup-replace-filters =
    { $n ->
        [one] Aggiunge { $n } filtro ai tuoi.
       *[other] Aggiunge { $n } filtri ai tuoi.
    }
settings-backup-replace-filters-trash =
    { $n ->
        [one] { $n } di questi sposta la posta nel cestino.
       *[other] { $n } di questi spostano la posta nel cestino.
    }
