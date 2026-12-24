# Settings › General › Backup

settings-backup = Backup
settings-backup-title = Backup delle impostazioni
# Shown under the buttons until one is used.
settings-backup-detail = Preferenze, account, firme, indirizzi, note, colori delle etichette, scorciatoie e azioni di scorrimento, in un unico file. Password, accessi e posta restano fuori. Il file non è crittografato.
settings-backup-export = Esporta…
settings-backup-import = Importa…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importa
# { $error } is the system's reason, in English.
settings-backup-not-made = Impossibile creare il backup: { $error }
# { $name } is the file's name.
settings-backup-saved = Salvato come «{ $name }». Conservalo in un posto sicuro.
settings-backup-not-saved = Impossibile salvare «{ $name }»: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Impossibile aprirlo: { $error }
settings-backup-not-read = Impossibile leggerlo: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Importato da «{ $name }».
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Accedi a { $accounts } dalla barra laterale.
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
settings-backup-replace-detail = Preferenze, scorciatoie e azioni di scorrimento diventano quelle di «{ $name }».
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Preferenze, scorciatoie e azioni di scorrimento diventano quelle di «{ $name }», così come firme, indirizzi e colori delle etichette di { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } non è su questo { -device }: aggiungilo, poi importa di nuovo per recuperarne le firme.
       *[other] { $accounts } non sono su questo { -device }: aggiungili, poi importa di nuovo per recuperarne le firme.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Aggiunge anche { $accounts }, senza accesso: accedi al termine.
settings-backup-replace-spaces = I suoi { $n } spazi sostituiscono i tuoi.
