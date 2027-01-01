# Settings › General › Backup

settings-backup = Sauvegarde
settings-backup-title = Sauvegarder les réglages
# Shown under the buttons until one is used.
settings-backup-detail = Préférences, comptes, signatures, modèles, filtres, adresses, notes, couleurs des libellés, règles de couleur, boîtes aux lettres intelligentes, raccourcis, actions rapides et actions de balayage, dans un seul fichier. Les règles de couleur et les boîtes aux lettres intelligentes contiennent les adresses et les mots que vous leur avez donnés. Les mots de passe, les connexions et les messages n’y sont pas. Le fichier n’est pas chiffré.
settings-backup-export = Exporter…

# The settings as a file someone edits by hand.
settings-file-title = Fichier de réglages
settings-file-detail = Vos préférences et raccourcis au format JSON, à modifier ou à garder avec vos autres fichiers de configuration. Ce que vous y changez prend effet quand vous revenez dans Nimbra. Les comptes n’y sont pas.
settings-file-open = Ouvrir le fichier
settings-file-not-an-object = il ne contient aucun réglage
settings-file-not-read = Impossible de lire le fichier de réglages, et rien n’a été modifié : { $error }
settings-file-not-made = Le fichier de réglages n’a pas pu être créé : { $error }
settings-file-not-saved = Le fichier de réglages n’a pas pu être enregistré ; ce que vous avez changé dans Réglages n’y est donc pas : { $error }
settings-backup-import = Importer…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importer
# { $error } is the system's reason, in English.
settings-backup-not-made = La sauvegarde n’a pas pu être créée : { $error }
# { $name } is the file's name.
settings-backup-saved = Enregistrée sous « { $name } ». Conservez-la en lieu sûr.
settings-backup-saved-without-filters = Les filtres de { $accounts } n’ont pas pu être lus et n’y figurent donc pas.
settings-backup-not-saved = « { $name } » n’a pas pu être enregistré : { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Impossible de l’ouvrir : { $error }
settings-backup-not-read = Impossible de le lire : { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Importé depuis « { $name } ».
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Connectez-vous à { $accounts } depuis la barre latérale.
settings-backup-imported-templates-skipped =
    { $n ->
        [one] { $n } modèle n’a pas pu être ajouté.
       *[other] { $n } modèles n’ont pas pu être ajoutés.
    }
settings-backup-imported-filters-skipped =
    { $n ->
        [one] { $n } filtre n’a pas pu être ajouté.
       *[other] { $n } filtres n’ont pas pu être ajoutés.
    }
settings-backup-imported-filters-failed = Les filtres de { $accounts } n’ont pas pu être ajoutés.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] Importé depuis « { $name } ». Ajoutez { $accounts }, puis importez à nouveau pour récupérer ses signatures.
       *[other] Importé depuis « { $name } ». Ajoutez { $accounts }, puis importez à nouveau pour récupérer leurs signatures.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by ", ".
settings-backup-list = { $rest } et { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Remplacer vos réglages ?
settings-backup-replace = Remplacer
# { $name } is the file's name.
settings-backup-replace-detail = Vos préférences, règles de couleur, boîtes aux lettres intelligentes, raccourcis, actions rapides et actions de balayage deviennent ceux de « { $name } ».
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Vos préférences, règles de couleur, boîtes aux lettres intelligentes, raccourcis, actions rapides et actions de balayage deviennent ceux de « { $name } », tout comme les signatures, adresses et couleurs des libellés de { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } n’est pas sur votre { -device } : ajoutez-le, puis importez à nouveau pour récupérer ses signatures.
       *[other] { $accounts } ne sont pas sur votre { -device } : ajoutez-les, puis importez à nouveau pour récupérer leurs signatures.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Il ajoute aussi { $accounts }, déconnecté : connectez-vous une fois l’import terminé.
settings-backup-replace-spaces =
    { $n ->
        [one] Son { $n } espace remplace les vôtres.
       *[other] Ses { $n } espaces remplacent les vôtres.
    }
settings-backup-replace-templates =
    { $n ->
        [one] Il ajoute { $n } modèle aux vôtres.
       *[other] Il ajoute { $n } modèles aux vôtres.
    }
settings-backup-replace-filters =
    { $n ->
        [one] Il ajoute { $n } filtre aux vôtres.
       *[other] Il ajoute { $n } filtres aux vôtres.
    }
settings-backup-replace-filters-trash =
    { $n ->
        [one] { $n } d’entre eux place des e-mails dans la corbeille.
       *[other] { $n } d’entre eux placent des e-mails dans la corbeille.
    }
