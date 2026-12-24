### The Mac's desktop widgets (macos/Widgets).

# Under the number of unread conversations.
widgets-unread = Non lus
# The widgets' headings.
widgets-accounts = Comptes
widgets-inbox = Boîte de réception
# Beside the Inbox widget's heading. $count is at least 1.
widgets-unread-count =
    { $count ->
        [one] { $count } non lu
       *[other] { $count } non lus
    }

## The gallery where a widget is picked, and what a widget says while Nimbra is closed. Read
## by scripts/widget-strings.py, for macOS: plain text only, no variables or terms.

widgets-gallery-unread = Non lus
widgets-gallery-unread-about = Vos e-mails non lus, tous comptes confondus.
widgets-gallery-accounts = Comptes
widgets-gallery-accounts-about = Les e-mails non lus de chacun de vos comptes.
widgets-gallery-inbox = Boîte de réception
widgets-gallery-inbox-about = Vos derniers e-mails, tous comptes confondus.
# Subjects of made-up emails, shown in the gallery's pictures.
widgets-gallery-sample-lunch = On déjeune jeudi ?
widgets-gallery-sample-photos = Photos du week-end
widgets-gallery-sample-notes = Notes de ce matin
# What a widget says while Nimbra is closed.
widgets-closed = Ouvrez Nimbra pour voir vos e-mails.
