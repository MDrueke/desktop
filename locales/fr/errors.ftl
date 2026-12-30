# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Vous êtes hors ligne. Nimbra se mettra à jour au retour de la connexion.
errors-no-answer = { $host } a mis trop de temps à répondre. Réessayez dans un instant.
errors-signed-out = Votre connexion a expiré
errors-rate-limited = Gmail est occupé pour le moment (trop de requêtes). Réessayez dans une minute.
errors-busy = Le serveur de messagerie est occupé. Réessayez dans un instant.
errors-other-mailbox = Impossible pour l’instant de déplacer des messages entre une boîte aux lettres partagée et une autre boîte aux lettres.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Ce message n’a pas de Message-ID, il ne peut donc pas être placé dans un autre compte.
errors-not-kept = Le serveur a accepté ce message, mais il n’est pas dans ce dossier.
errors-all-mail-hidden = Gmail ne peut pas retirer des messages d’une boîte tant que Tous les messages est masqué dans IMAP. Dans les paramètres de Gmail, sous Libellés, activez Afficher dans IMAP pour Tous les messages.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft ne vous a pas laissé ouvrir { $address }. Vérifiez que vous y avez un accès total et qu’IMAP y est activé (votre administrateur peut vérifier les deux). Une nouvelle autorisation peut mettre jusqu’à une heure à prendre effet.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Ce n’est pas une adresse e-mail.
errors-shared-mailbox-own-address = C’est l’adresse de ce compte lui-même. Ajoutez une boîte aux lettres partagée avec lui.
errors-shared-mailbox-already-there = Cette boîte aux lettres partagée est déjà présente.
errors-shared-mailbox-not-microsoft = Seul un compte Microsoft peut ouvrir une boîte aux lettres partagée de cette façon.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Un compte peut ouvrir au plus { $most } boîtes aux lettres partagées.
errors-shared-mailbox-no-id = Nimbra n’a pas pu l’ajouter. Réessayez.
errors-may-have-arrived = La réponse de Gmail n’est pas arrivée. Vérifiez votre connexion.
errors-too-large = Cette conversation est trop volumineuse pour être ouverte dans Nimbra.
errors-draft-gone = Ce brouillon n’est plus dans Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud nécessite ici un mot de passe pour app, pas le mot de passe de votre compte Apple.
       *[other] { $name } nécessite ici un mot de passe d’application, pas le mot de passe du compte.
    }
errors-auth-failed = Le serveur n’a pas accepté le nom d’utilisateur ou le mot de passe.
errors-smtp-turned-off = Reconnectez-vous à Microsoft pour envoyer le courrier de ce compte : son organisation a désactivé l’envoi par SMTP.
errors-needs-full-access = La suppression définitive nécessite une autorisation de plus de Google.
errors-needs-consent = Reconnectez-vous à Microsoft pour afficher la photo du compte.
errors-alias-not-an-address = Ce n’est pas une adresse e-mail.
errors-alias-own-address = C’est l’adresse du compte lui-même.
errors-alias-already-there = Cette adresse est déjà présente.
# A background request stopped because what started it was paused.
errors-held = une requête en arrière-plan a cédé la place
