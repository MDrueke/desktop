# A row's right-click menu in the message list.

actions-menu-mark-read = Marker som læst
actions-menu-mark-unread = Marker som ulæst
actions-menu-star = Stjernemarker
actions-menu-unstar = Fjern stjerne
actions-menu-mark-done = Marker som færdig
actions-menu-move-to-inbox = Flyt til indbakke
actions-menu-move-to-trash = Flyt til papirkurv
actions-menu-delete-forever = Slet permanent
actions-menu-report-spam = Rapportér spam
actions-menu-open-in-gmail = Åbn i Gmail
actions-menu-find-from = Mail fra { $address }
actions-menu-find-with = Al mail med { $address }
actions-menu-find-subject = Mail med dette emne

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Indlæser { $service } for første gang…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Indlæser din mail for første gang…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } samtale
       *[other] { $n } samtaler
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Genstart
actions-menu-update = Opdater
actions-menu-updating = Opdaterer til Nimbra { $version }…
actions-menu-checking = Tjekker Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Luk
actions-notice-in-palette-a11y = { $action } findes også i kommandopaletten, { $key }.
actions-menu-undo = Fortryd
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Sendt

# The composer's From menu.
actions-menu-edit-addresses = Rediger adresser…

# The label picker.
actions-menu-search = Søg
actions-menu-no-matches = Ingen resultater
actions-menu-labels-need-account = Etiketter kræver en forbundet konto.
actions-menu-one-account = Vælg samtaler fra én konto.
actions-menu-no-labels = Du har ingen etiketter endnu.
actions-menu-no-tags = Du har ingen tags endnu.
actions-menu-create-new = Opret ny…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Indbakke
actions-menu-spam = Spam
actions-menu-nowhere = Der er ikke noget sted at flytte dette til endnu.

actions-menu-copy = Kopiér
actions-menu-open-link = Åbn link
actions-menu-copy-link = Kopiér link
actions-menu-save-image = Gem billede som…
actions-menu-copy-image = Kopiér billede
actions-menu-open-image = Åbn billede
actions-menu-copy-nimbra-link = Kopiér Nimbra-link
actions-link-copied = Link kopieret
actions-address-copied = Adresse kopieret

# The composer's signature menu.
actions-menu-no-signature = Ingen signatur
actions-menu-edit-signatures = Rediger signaturer…
actions-menu-reset-signature = Gendan den gemte signatur
# A signature saved without a name.
actions-menu-untitled-signature = Uden navn

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Rediger…
actions-menu-new-folder-inside = Ny mappe heri…
actions-menu-delete-folder = Slet mappe…
actions-menu-new-label-inside = Ny etiket heri…
actions-menu-delete-label = Slet etiket…
actions-menu-delete-tag = Slet tag…
actions-menu-move-up = Flyt op
actions-menu-move-down = Flyt ned
actions-menu-mute-notifications = Slå notifikationer fra
actions-menu-unmute-notifications = Slå notifikationer til

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Vis i indholdsoversigt
actions-menu-show-mailbox = Vis { $name }
actions-menu-show-all-hidden = Vis alle
actions-menu-sidebar-settings = Indstillinger for indholdsoversigt…
actions-menu-hide-from-sidebar = Skjul fra indholdsoversigt
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Nulstil rækkefølgen af indbakkekategorier
        [labels] Nulstil rækkefølgen af etiketter
        [folders] Nulstil rækkefølgen af mapper
       *[other] Nulstil rækkefølgen af postkasser
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Tøm spam…
       *[trash] Tøm papirkurv…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Læsevisning
actions-menu-original = Original visning
actions-menu-forward-attachment = Videresend som bilag
actions-menu-print-conversation = Udskriv samtale
actions-menu-print = Udskriv
actions-menu-save-all-attachments = Gem alle vedhæftede filer
actions-menu-avatar-color = Avatarfarve
actions-menu-always-show-in = Vis altid i…
actions-menu-category-automatic = Automatisk
actions-menu-category-put = { $name } vises altid i { $category }
actions-menu-category-put-automatic = { $name } sorteres automatisk igen
actions-menu-filter-like-this = Filtrer beskeder som denne
actions-menu-block-name = Bloker { $name }
actions-menu-unblock-name = Fjern blokering af { $name }
actions-menu-delete-message = Slet denne besked
actions-menu-restore-message = Gendan denne besked
actions-menu-mark-unread-from-here = Marker som ulæst herfra
actions-menu-translate = Oversæt
actions-menu-remind-if-no-reply = Påmind mig, hvis der ikke kommer svar

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Tømmer { $name }…
actions-empty-already = { $name } var allerede tom.
actions-emptied =
    { $n ->
        [one] { $n } besked blev slettet permanent fra { $name }.
       *[other] { $n } beskeder blev slettet permanent fra { $name }.
    }
# Shown with the error that stopped it.
actions-empty-failed = { $name } blev ikke tømt
# { $email } is another account's address.
actions-empty-other-account = Hvis du vil tømme { $name } i { $email }, skal du åbne den konto og tømme den der én gang.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Spam
actions-bin-trash = Papirkurv

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] { $n } samtale blev slettet permanent.
       *[other] { $n } samtaler blev slettet permanent.
    }
# { $email } is another account's address.
actions-delete-other-account = Hvis du vil slette permanent fra { $email }, skal du åbne den konto og slette der én gang.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = { $n } kasseret
actions-removed-many-trash = { $n } flyttet til papirkurv
actions-removed-many-inbox = { $n } flyttet til indbakke
actions-removed-many-spam = { $n } rapporteret som spam
actions-removed-many-restored = { $n } gendannet
actions-removed-many-done = { $n } markeret som færdige

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Kladde kasseret
actions-removed-trash = Flyttet til papirkurv
actions-removed-inbox = Flyttet til indbakke
actions-removed-spam = Rapporteret som spam
actions-removed-restored = Gendannet
actions-removed-done = Markeret som færdig

# The times offered when snoozing.
actions-snooze-later-today = Senere i dag
actions-snooze-in-three-hours = Om tre timer
actions-snooze-tomorrow-morning = I morgen tidlig
actions-snooze-this-weekend = Denne weekend
actions-snooze-next-week = Næste uge
actions-snooze-no-reply-three-days = Påmind mig, hvis intet svar om 3 dage
actions-snooze-no-reply-week = Påmind mig, hvis intet svar om en uge

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Jeg henter den tilbage { $when }, hvis ingen svarer
actions-snoozed-until = Udsat til { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] “{ $subject }” kunne ikke ændres og er tilbage på listen: { $error }
       *[no] “{ $subject }” kunne ikke ændres: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Intet svar endnu
actions-woke-back = Tilbage fra udsættelse
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Denne konto er ikke forbundet lige nu.
actions-not-in-mailbox = Denne samtale er ikke længere i den åbne postkasse.

# Marking done what may be done already.
actions-marked-done = Markeret som færdig.
actions-done-already =
    { $n ->
        [one] Denne samtale er allerede færdig.
       *[other] Disse samtaler er allerede færdige.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Ingen
actions-swipe-done = Færdig
actions-swipe-snooze = Udsæt
actions-swipe-trash = Papirkurv
actions-swipe-read = Læst
actions-swipe-star = Stjerne

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Indbakke
actions-swipe-button-inbox-tip = Flyt til indbakke
actions-swipe-button-done = Færdig
actions-swipe-button-done-tip = Marker som færdig
actions-swipe-button-snooze = Udsæt
actions-swipe-button-snooze-tip = Udsæt
actions-swipe-button-delete = Slet
actions-swipe-button-delete-tip = Slet permanent
actions-swipe-button-trash = Papirkurv
actions-swipe-button-trash-tip = Flyt til papirkurv
actions-swipe-button-read = Læst
actions-swipe-button-read-tip = Marker som læst
actions-swipe-button-unread = Ulæst
actions-swipe-button-unread-tip = Marker som ulæst
actions-swipe-button-star = Stjerne
actions-swipe-button-star-tip = Stjernemarker
actions-swipe-button-unstar = Fjern
actions-swipe-button-unstar-tip = Fjern stjerne
actions-message-deleted = Besked flyttet til papirkurven
actions-menu-send-now = Send nu

actions-menu-view-source = Vis kildekode
actions-menu-appearance = Udseende

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Handlinger for samtale
actions-menu-mailbox-a11y = Handlinger for postkasse
actions-menu-account-a11y = Handlinger for konto
actions-menu-label-a11y = Handlinger for etiket
actions-menu-image-a11y = Handlinger for billede
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Forrige måned
actions-snooze-next-month-a11y = Næste måned
