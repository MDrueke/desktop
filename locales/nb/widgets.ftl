### The Mac's desktop widgets (macos/Widgets).

# Under the number of unread conversations.
widgets-unread = Uleste
# The widgets' headings.
widgets-accounts = Kontoer
widgets-inbox = Innboks
# Beside the Inbox widget's heading. $count is at least 1.
widgets-unread-count =
    { $count ->
        [one] { $count } ulest
       *[other] { $count } uleste
    }

## The gallery where a widget is picked, and what a widget says while Nimbra is closed. Read
## by scripts/widget-strings.py, for macOS: plain text only, no variables or terms.

widgets-gallery-unread = Uleste
widgets-gallery-unread-about = Hvor mye ulest e-post du har, i alle kontoer.
widgets-gallery-accounts = Kontoer
widgets-gallery-accounts-about = Den uleste e-posten i hver av kontoene dine.
widgets-gallery-inbox = Innboks
widgets-gallery-inbox-about = Den nyeste e-posten din, fra alle kontoer.
# Subjects of made-up emails, shown in the gallery's pictures.
widgets-gallery-sample-lunch = Lunsj på torsdag?
widgets-gallery-sample-photos = Bilder fra helgen
widgets-gallery-sample-notes = Notater fra i morges
# What a widget says while Nimbra is closed.
widgets-closed = Åpne Nimbra for å se e-posten din.
