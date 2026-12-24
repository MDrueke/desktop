### The Mac's desktop widgets (macos/Widgets).

# Under the number of unread conversations.
widgets-unread = Ulæste
# The widgets' headings.
widgets-accounts = Konti
widgets-inbox = Indbakke
# Beside the Inbox widget's heading. $count is at least 1.
widgets-unread-count =
    { $count ->
        [one] { $count } ulæst
       *[other] { $count } ulæste
    }

## The gallery where a widget is picked, and what a widget says while Nimbra is closed. Read
## by scripts/widget-strings.py, for macOS: plain text only, no variables or terms.

widgets-gallery-unread = Ulæste
widgets-gallery-unread-about = Hvor meget ulæst mail du har, i alle konti.
widgets-gallery-accounts = Konti
widgets-gallery-accounts-about = Den ulæste mail i hver af dine konti.
widgets-gallery-inbox = Indbakke
widgets-gallery-inbox-about = Din nyeste mail, fra alle konti.
# Subjects of made-up emails, shown in the gallery's pictures.
widgets-gallery-sample-lunch = Frokost på torsdag?
widgets-gallery-sample-photos = Billeder fra weekenden
widgets-gallery-sample-notes = Noter fra i morges
# What a widget says while Nimbra is closed.
widgets-closed = Åbn Nimbra for at se din mail.
