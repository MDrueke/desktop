### The Mac's desktop widgets (macos/Widgets).

# Under the number of unread conversations.
widgets-unread = Olästa
# The widgets' headings.
widgets-accounts = Konton
widgets-inbox = Inkorg
# Beside the Inbox widget's heading. $count is at least 1.
widgets-unread-count =
    { $count ->
        [one] { $count } oläst
       *[other] { $count } olästa
    }

## The gallery where a widget is picked, and what a widget says while Nimbra is closed. Read
## by scripts/widget-strings.py, for macOS: plain text only, no variables or terms.

widgets-gallery-unread = Olästa
widgets-gallery-unread-about = Hur många olästa mejl du har, i alla konton.
widgets-gallery-accounts = Konton
widgets-gallery-accounts-about = De olästa mejlen i vart och ett av dina konton.
widgets-gallery-inbox = Inkorg
widgets-gallery-inbox-about = Dina senaste mejl, från alla konton.
# Subjects of made-up emails, shown in the gallery's pictures.
widgets-gallery-sample-lunch = Lunch på torsdag?
widgets-gallery-sample-photos = Bilder från helgen
widgets-gallery-sample-notes = Anteckningar från i morse
# What a widget says while Nimbra is closed.
widgets-closed = Öppna Nimbra för att se dina mejl.
