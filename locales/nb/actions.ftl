# A row's right-click menu in the message list.

actions-menu-mark-read = Marker som lest
actions-menu-mark-unread = Marker som ulest
actions-menu-star = Stjernemerk
actions-menu-unstar = Fjern stjerne
actions-menu-mark-done = Marker som ferdig
actions-menu-move-to-inbox = Flytt til innboksen
actions-menu-move-to-trash = Flytt til papirkurven
actions-menu-delete-forever = Slett permanent
actions-menu-report-spam = Rapporter som søppelpost
actions-menu-open-in-gmail = Åpne i Gmail
actions-menu-find-from = E-post fra { $address }
actions-menu-find-with = All e-post med { $address }
actions-menu-find-subject = E-post med dette emnet

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Laster inn { $service } for første gang…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Laster inn e-posten din for første gang…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } samtale
       *[other] { $n } samtaler
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Start på nytt
actions-menu-update = Oppdater
actions-menu-updating = Oppdaterer til Nimbra { $version }…
actions-menu-checking = Sjekker Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Lukk
actions-notice-in-palette-a11y = { $action } finnes også i kommandopaletten, { $key }.
actions-menu-undo = Angre
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Sendt

# The composer's From menu.
actions-menu-edit-addresses = Rediger adresser…

# The label picker.
actions-menu-search = Søk
actions-menu-no-matches = Ingen treff
actions-menu-labels-need-account = Etiketter krever en tilkoblet konto.
actions-menu-one-account = Velg samtaler fra én konto.
actions-menu-no-labels = Du har ingen etiketter ennå.
actions-menu-no-tags = Du har ingen stikkord ennå.
actions-menu-create-new = Opprett ny…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Innboks
actions-menu-spam = Søppelpost
actions-menu-nowhere = Ingen steder å flytte dette til ennå.

actions-menu-copy = Kopier
actions-menu-open-link = Åpne lenke
actions-menu-copy-link = Kopier lenke
actions-menu-save-image = Lagre bilde som…
actions-menu-copy-image = Kopier bilde
actions-menu-open-image = Åpne bilde
actions-menu-copy-nimbra-link = Kopier Nimbra-lenke
actions-link-copied = Lenken er kopiert
actions-address-copied = Adressen er kopiert

# The composer's signature menu.
actions-menu-no-signature = Ingen signatur
actions-menu-edit-signatures = Rediger signaturer…
actions-menu-reset-signature = Tilbakestill til lagret signatur
# A signature saved without a name.
actions-menu-untitled-signature = Uten navn

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Rediger…
actions-menu-new-folder-inside = Ny mappe inni…
actions-menu-delete-folder = Slett mappe…
actions-menu-new-label-inside = Ny etikett inni…
actions-menu-delete-label = Slett etikett…
actions-menu-delete-tag = Slett stikkord…
actions-menu-move-up = Flytt opp
actions-menu-move-down = Flytt ned
actions-menu-mute-notifications = Slå av varsler
actions-menu-unmute-notifications = Slå på varsler

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Vis i sidepanelet
actions-menu-show-mailbox = Vis { $name }
actions-menu-show-all-hidden = Vis alle
actions-menu-sidebar-settings = Innstillinger for sidepanelet …
actions-menu-hide-from-sidebar = Skjul fra sidepanelet
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Tilbakestill rekkefølgen på innbokskategorier
        [labels] Tilbakestill rekkefølgen på etiketter
        [folders] Tilbakestill rekkefølgen på mapper
       *[other] Tilbakestill rekkefølgen på postbokser
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Tøm søppelpost…
       *[trash] Tøm papirkurven…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Lesevisning
actions-menu-original = Originalvisning
actions-menu-forward-attachment = Videresend som vedlegg
actions-menu-print-conversation = Skriv ut samtalen
actions-menu-print = Skriv ut
actions-menu-save-all-attachments = Lagre alle vedlegg
actions-menu-avatar-color = Avatarfarge
actions-menu-always-show-in = Vis alltid i…
actions-menu-category-automatic = Automatisk
actions-menu-category-put = { $name } vises alltid i { $category }
actions-menu-category-put-automatic = { $name } sorteres automatisk igjen
actions-menu-filter-like-this = Filtrer meldinger som denne
actions-menu-block-name = Blokker { $name }
actions-menu-unblock-name = Opphev blokkering av { $name }
actions-menu-delete-message = Slett denne meldingen
actions-menu-restore-message = Gjenopprett denne meldingen
actions-menu-mark-unread-from-here = Marker som ulest herfra
actions-menu-translate = Oversett
actions-menu-remind-if-no-reply = Påminn meg hvis det ikke kommer svar

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Tømmer { $name }…
actions-empty-already = { $name } var allerede tom.
actions-emptied =
    { $n ->
        [one] Slettet { $n } melding fra { $name } permanent.
       *[other] Slettet { $n } meldinger fra { $name } permanent.
    }
# Shown with the error that stopped it.
actions-empty-failed = { $name } ble ikke tømt
# { $email } is another account's address.
actions-empty-other-account = For å tømme { $name } i { $email } åpner du den kontoen og tømmer den der én gang.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Søppelpost
actions-bin-trash = Papirkurv

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] Slettet { $n } samtale permanent.
       *[other] Slettet { $n } samtaler permanent.
    }
# { $email } is another account's address.
actions-delete-other-account = For å slette permanent fra { $email } åpner du den kontoen og sletter der én gang.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = { $n } forkastet
actions-removed-many-trash = { $n } flyttet til papirkurven
actions-removed-many-inbox = { $n } flyttet til innboksen
actions-removed-many-spam = { $n } rapportert som søppelpost
actions-removed-many-restored = { $n } gjenopprettet
actions-removed-many-done = { $n } markert som ferdig

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Utkastet er forkastet
actions-removed-trash = Flyttet til papirkurven
actions-removed-inbox = Flyttet til innboksen
actions-removed-spam = Rapportert som søppelpost
actions-removed-restored = Gjenopprettet
actions-removed-done = Markert som ferdig

# The times offered when snoozing.
actions-snooze-later-today = Senere i dag
actions-snooze-in-three-hours = Om tre timer
actions-snooze-tomorrow-morning = I morgen tidlig
actions-snooze-this-weekend = Denne helgen
actions-snooze-next-week = Neste uke
actions-snooze-no-reply-three-days = Påminn meg hvis ingen svar på 3 dager
actions-snooze-no-reply-week = Påminn meg hvis ingen svar på en uke

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Jeg henter den frem { $when } hvis ingen svarer
actions-snoozed-until = Slumrer til { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] «{ $subject }» kunne ikke endres og er tilbake i listen: { $error }
       *[no] «{ $subject }» kunne ikke endres: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Ingen svar ennå
actions-woke-back = Tilbake fra slumring
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Denne kontoen er ikke tilkoblet akkurat nå.
actions-not-in-mailbox = Denne samtalen er ikke lenger i den åpne postboksen.

# Marking done what may be done already.
actions-marked-done = Markert som ferdig.
actions-done-already =
    { $n ->
        [one] Denne samtalen er allerede ferdig.
       *[other] Disse samtalene er allerede ferdige.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Ingen
actions-swipe-done = Ferdig
actions-swipe-snooze = Slumre
actions-swipe-trash = Papirkurv
actions-swipe-read = Lest
actions-swipe-star = Stjerne

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Innboks
actions-swipe-button-inbox-tip = Flytt til innboksen
actions-swipe-button-done = Ferdig
actions-swipe-button-done-tip = Marker som ferdig
actions-swipe-button-snooze = Slumre
actions-swipe-button-snooze-tip = Slumre
actions-swipe-button-delete = Slett
actions-swipe-button-delete-tip = Slett permanent
actions-swipe-button-trash = Papirkurv
actions-swipe-button-trash-tip = Flytt til papirkurven
actions-swipe-button-read = Lest
actions-swipe-button-read-tip = Marker som lest
actions-swipe-button-unread = Ulest
actions-swipe-button-unread-tip = Marker som ulest
actions-swipe-button-star = Stjerne
actions-swipe-button-star-tip = Stjernemerk
actions-swipe-button-unstar = Fjern
actions-swipe-button-unstar-tip = Fjern stjerne
actions-message-deleted = Meldingen er flyttet til papirkurven
actions-menu-send-now = Send nå

actions-menu-view-source = Vis kildekode
actions-menu-appearance = Utseende

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Handlinger for samtale
actions-menu-mailbox-a11y = Handlinger for postkasse
actions-menu-account-a11y = Handlinger for konto
actions-menu-label-a11y = Handlinger for etikett
actions-menu-image-a11y = Handlinger for bilde
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Forrige måned
actions-snooze-next-month-a11y = Neste måned
