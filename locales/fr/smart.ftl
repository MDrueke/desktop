# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = BOÎTES AUX LETTRES INTELLIGENTES
smart-new = Nouvelle boîte aux lettres intelligente
smart-edit = Modifier la boîte aux lettres intelligente…
smart-delete = Supprimer la boîte aux lettres intelligente

smart-title-new = Nouvelle boîte aux lettres intelligente
smart-title-edit = Modifier la boîte aux lettres intelligente
smart-name = Nom
smart-name-hint = Nom de la boîte aux lettres intelligente
# Before and after the choice between any and all.
smart-match-before = Contient les messages qui remplissent
smart-match-after = conditions suivantes :
smart-match = Nombre de conditions à remplir
smart-any = au moins une des
smart-all = toutes les
smart-field = Élément à vérifier
smart-how = Type de correspondance
smart-value = Valeur
smart-value-hint = Valeur
smart-choose = Choisir…
# After a number of days.
smart-days = jours
smart-condition-a11y = Condition { $n }
smart-remove = Retirer la condition { $n }
smart-add = Ajouter une condition
smart-include-trash = Inclure les messages de la corbeille
smart-include-sent = Inclure les messages envoyés
smart-save = Enregistrer
smart-too-long = C’est trop à rechercher d’un coup. Supprimez une condition ou raccourcissez-en une.

## Settings › Smart mailboxes

settings-tab-smart = Boîtes aux lettres intelligentes
settings-smart-what = Affiche les messages qui remplissent ses conditions, où qu’ils soient. Rien n’est déplacé.
settings-smart-none = Aucune boîte aux lettres intelligente
settings-smart-how = Pour en créer une, choisissez Nouvelle boîte aux lettres intelligente ou cliquez sur + dans la barre latérale.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Au moins une de : { $conditions }
settings-smart-all = Toutes : { $conditions }
settings-smart-delete-detail = Les messages qu’elle affiche restent où ils sont.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Importer depuis Apple Mail
smart-import-what = Récupère les boîtes aux lettres intelligentes que vous avez dans Mail sur ce Mac.
smart-import-choose = Importer…
# The button of the window a file is chosen in.
smart-import-prompt = Importer
smart-imported = { $n ->
    [one] Une boîte aux lettres intelligente importée depuis Apple Mail.
   *[other] { $n } boîtes aux lettres intelligentes importées depuis Apple Mail.
}
smart-import-none = Apple Mail n’a aucune boîte aux lettres intelligente qui ne soit déjà ici.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Laissées de côté, pour une condition que Nimbra n’a pas : { $names }.
smart-import-unreadable = Ce fichier ne contient pas les boîtes aux lettres intelligentes d’Apple Mail. Choisissez SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Choisissez SyncedSmartMailboxes.plist dans ~/Library/Mail/V10/MailData. Le dossier Library est masqué : appuyez sur ⇧⌘G et saisissez le chemin.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = C’est la copie que garde iCloud, qui peut être un peu en retard. Choisissez le fichier de Mail pour l’utiliser à la place.
smart-import-file = Choisir un fichier…

## What a condition looks at

smart-field-message = Message entier
smart-field-from = De
smart-field-recipient = Un des destinataires
smart-field-subject = Objet
smart-field-received = Date de réception
smart-field-account = Compte
smart-field-flagged = Message suivi
smart-field-unflagged = Message non suivi
smart-field-read = Message lu
smart-field-unread = Message non lu
smart-field-in-mailbox = Message dans la boîte
smart-field-not-in-mailbox = Message hors de la boîte
smart-field-attachments = Contient des pièces jointes
smart-field-attachment-name = Nom d’une pièce jointe

## How it matches

smart-how-contains = contient
smart-how-contains-not = ne contient pas
smart-how-begins = commence par
smart-how-ends = se termine par
smart-how-is = est égal à
smart-how-is-not = n’est pas
smart-how-today = est aujourd’hui
smart-how-within = remonte à moins de
smart-how-not-within = remonte à plus de
