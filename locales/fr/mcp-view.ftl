# Nimbra's cards in an assistant's conversation (Claude, T3 Code…): a list of emails, and a
# draft to change and send. Short: they are often narrow. The buttons Nimbra has elsewhere
# (Archive, Reply, Send…) keep their words from there.

## The list of emails

# While the emails are looked for.
mcp-view-loading = Recherche dans vos e-mails…
# A button: archives every email of the last line, which names who the rest is from.
mcp-view-archive-all = Tout archiver
# For screen readers and as a tooltip: opens a file. { $file } is its name.
mcp-view-open-file = Ouvrir { $file }
# Before the names of who the rest of the mail is from: "3 others: Ana, Bob, Cleo".
mcp-view-others =
    { $n ->
        [one] { $n } autre :
       *[other] { $n } autres :
    }
# For screen readers: the row of tabs, one for each account.
mcp-view-mailboxes = Boîte mail
# A heading: people who write for the first time and wait for Accept or Block.
mcp-view-new-senders = Nouveaux expéditeurs
# After someone new's name: how many more emails of theirs wait.
mcp-view-more-emails =
    { $n ->
        [one] et { $n } autre e-mail
       *[other] et { $n } autres e-mails
    }
# { $name } is a person or a company.
mcp-view-blocked = Bloqué : { $name }
mcp-view-left-list = Désabonné de { $name }
# Nimbra is asking in a small window of its own.
mcp-view-answer-there = Répondez dans la fenêtre de Nimbra.
# The user said no there.
mcp-view-nothing-changed = Rien n’a été modifié.
mcp-view-mailbox-empty = Il ne reste rien dans cette boîte mail.
# Every email shown was dealt with: a title, and the line under it.
mcp-view-all-done = Tout est traité
mcp-view-nothing-left = Il ne reste rien ici.
# The line instead, when some were snoozed.
mcp-view-come-back =
    { $n ->
        [one] { $n } e-mail reviendra plus tard.
       *[other] { $n } e-mails reviendront plus tard.
    }
# { $subject } is the email's subject, or what the assistant called it.
mcp-view-archived = Archivé : { $subject }
# { $name } is who the email is from, { $when } a weekday and a time ("Monday 8:00 AM").
mcp-view-snoozed = { $name } reviendra { $when }
mcp-view-archived-all =
    { $n ->
        [one] { $n } e-mail archivé
       *[other] { $n } e-mails archivés
    }
# After the line above, as a sentence of its own, when the server refused some.
mcp-view-not-all = Certains e-mails n’ont pas pu être archivés.
mcp-view-file-opened = { $file } est ouvert sur votre ordinateur.
# Sent as the user's own words to the assistant, which then writes a draft. A request, as
# one speaks to an assistant.
mcp-view-ask-reply = Répondez à l’e-mail que j’ai choisi dans la liste Nimbra
# The assistant's app can't take that message.
mcp-view-ask-yourself = Pour répondre à cet e-mail, demandez-le dans la conversation.
mcp-view-opening = Ouverture…
mcp-view-cut = La fin de cet e-mail est dans Nimbra.

## The draft

mcp-view-writing = Rédaction du brouillon…
mcp-view-no-subject = Sans objet
# For screen readers: the text field.
mcp-view-draft-text = Texte du brouillon
# { $address } is the account it is sent from.
mcp-view-from = De { $address }
# For screen readers: takes a recipient off. { $name } is their name or address.
mcp-view-remove = Retirer { $name }
# A button, for screen readers and as a tooltip: opens the draft in Nimbra's composer.
mcp-view-open-in-nimbra = Ouvrir dans Nimbra
mcp-view-opened-in-nimbra = Ouvert dans l’éditeur de Nimbra.
# A button: goes on in the conversation after all.
mcp-view-edit-here = Modifier ici
# Under the text: what Nimbra adds below it.
mcp-view-signed-quoted = La signature et le message cité s’ajoutent en dessous.
mcp-view-signed = La signature s’ajoute en dessous.
mcp-view-quoted = Le message cité s’ajoute en dessous.
# What became of the draft.
mcp-view-made = Brouillon créé, disponible dans Nimbra.
# This account doesn't let assistants ask to send.
mcp-view-send-from-nimbra = Brouillon créé, à envoyer depuis Nimbra.
# Seen on a phone, where nothing can be pressed.
mcp-view-send-from-computer = Brouillon créé, à envoyer depuis Nimbra sur votre ordinateur.
mcp-view-edits = Vos modifications partent avec le message. L’ouvrir les conserve dans Nimbra.
mcp-view-edited = Modifié ici
mcp-view-confirm-there = En attente de votre confirmation dans Nimbra…
# The user said yes, and can still undo it for a few seconds.
mcp-view-queued = Confirmé : Nimbra l’envoie.
mcp-view-sent = Envoyé.
mcp-view-not-sent = Non envoyé.
mcp-view-deleted = Brouillon supprimé.
mcp-view-gone = Ce brouillon a été envoyé, supprimé ou repris dans Nimbra.
mcp-view-scheduled = Programmé dans Nimbra : annulez-y la programmation pour le modifier.
# The draft was changed in Nimbra or by the assistant while it was changed here. The two
# buttons after it choose a version.
mcp-view-changed = Ce brouillon a changé ailleurs entre-temps.
mcp-view-see-theirs = Voir la nouvelle version
mcp-view-keep-mine = Garder la mienne

## When something doesn't work

mcp-view-failed = Ça n’a pas marché. Réessayez dans un instant ou faites-le dans Nimbra.
mcp-view-error-level = Ce compte ne le permet pas. Vous pouvez modifier cela dans Réglages › Assistants MCP.
mcp-view-error-busy = Nimbra est occupé. Réessayez dans un instant.
mcp-view-error-too-many = Trop de demandes à la fois. Réessayez dans une minute.
mcp-view-error-asking = Nimbra vous pose déjà une autre question. Répondez-y d’abord.
mcp-view-error-open = Autre chose est ouvert dans Nimbra. Terminez ou fermez-le d’abord.
# Someone new was accepted or blocked already.
mcp-view-error-answered = Plus personne n’y attend de réponse.
