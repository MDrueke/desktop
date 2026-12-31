# A row's right-click menu in the message list.

actions-menu-mark-read = Markeer als gelezen
actions-menu-mark-unread = Markeer als ongelezen
actions-menu-star = Markeer met ster
actions-menu-unstar = Verwijder ster
actions-menu-mark-done = Markeer als klaar
actions-menu-move-to-inbox = Verplaats naar inbox
actions-menu-move-to-trash = Verplaats naar prullenmand
actions-menu-delete-forever = Verwijder definitief
actions-menu-report-spam = Meld als spam
actions-menu-open-in-gmail = Open in Gmail
actions-menu-find-from = Mail van { $address }
actions-menu-find-with = Alle mail met { $address }
actions-menu-find-subject = Mail met dit onderwerp

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = { $service } wordt voor het eerst geladen…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Je e-mail wordt voor het eerst geladen…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } gesprek
       *[other] { $n } gesprekken
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Herstart
actions-menu-update = Werk bij
actions-menu-updating = Bijwerken naar Nimbra { $version }…
actions-menu-checking = Nimbra { $version } controleren…

# Notices and the Undo pill.
actions-menu-dismiss = Sluit
actions-notice-in-palette-a11y = { $action } staat ook in het opdrachtenpalet, { $key }.
actions-menu-undo = Herstel
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Verstuurd

# The composer's From menu.
actions-menu-edit-addresses = Wijzig adressen…

# The label picker.
actions-menu-search = Zoek
actions-menu-no-matches = Geen overeenkomsten
actions-menu-labels-need-account = Labels hebben een verbonden account nodig.
actions-menu-one-account = Kies gesprekken uit één account.
actions-menu-no-labels = Je hebt nog geen labels.
actions-menu-no-tags = Je hebt nog geen tags.
actions-menu-create-new = Maak nieuw…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Inbox
actions-menu-spam = Spam
actions-menu-nowhere = Nog nergens om dit naartoe te verplaatsen.

actions-menu-copy = Kopieer
actions-menu-open-link = Open link
actions-menu-copy-link = Kopieer link
actions-menu-save-image = Bewaar afbeelding als…
actions-menu-copy-image = Kopieer afbeelding
actions-menu-open-image = Open afbeelding
actions-menu-copy-nimbra-link = Kopieer Nimbra-link
actions-link-copied = Link gekopieerd
actions-address-copied = Adres gekopieerd

# The composer's signature menu.
actions-menu-no-signature = Geen handtekening
actions-menu-edit-signatures = Wijzig handtekeningen…
actions-menu-reset-signature = Opgeslagen handtekening herstellen
# A signature saved without a name.
actions-menu-untitled-signature = Naamloos

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Wijzig…
actions-menu-new-folder-inside = Nieuwe map hierin…
actions-menu-delete-folder = Verwijder map…
actions-menu-new-label-inside = Nieuw label hierin…
actions-menu-delete-label = Verwijder label…
actions-menu-delete-tag = Verwijder tag…
actions-menu-move-up = Omhoog
actions-menu-move-down = Omlaag
actions-menu-mute-notifications = Meldingen dempen
actions-menu-unmute-notifications = Meldingen niet meer dempen

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Toon in navigatiekolom
actions-menu-show-mailbox = { $name } tonen
actions-menu-show-all-hidden = Alles tonen
actions-menu-sidebar-settings = Instellingen navigatiekolom…
actions-menu-hide-from-sidebar = Verberg in navigatiekolom
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Herstel volgorde van inboxcategorieën
        [labels] Herstel volgorde van labels
        [folders] Herstel volgorde van mappen
       *[other] Herstel volgorde van postbussen
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Leeg spam…
       *[trash] Leeg prullenmand…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Lezerweergave
actions-menu-original = Originele weergave
actions-menu-forward-attachment = Stuur door als bijlage
actions-menu-print-conversation = Druk gesprek af
actions-menu-print = Druk af
actions-menu-save-all-attachments = Alle bijlagen bewaren
actions-menu-avatar-color = Avatarkleur
actions-menu-always-show-in = Altijd tonen in…
actions-menu-category-automatic = Automatisch
actions-menu-category-put = { $name } wordt altijd getoond in { $category }
actions-menu-category-put-automatic = { $name } wordt weer automatisch gesorteerd
actions-menu-filter-like-this = Berichten zoals dit filteren
actions-menu-block-name = Blokkeer { $name }
actions-menu-unblock-name = Deblokkeer { $name }
actions-menu-delete-message = Verwijder dit bericht
actions-menu-restore-message = Zet dit bericht terug
actions-menu-mark-unread-from-here = Markeer vanaf hier als ongelezen
actions-menu-translate = Vertaal
actions-menu-remind-if-no-reply = Herinner me als er geen antwoord komt

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = { $name } legen…
actions-empty-already = { $name } was al leeg.
actions-emptied =
    { $n ->
        [one] { $n } bericht definitief verwijderd uit { $name }.
       *[other] { $n } berichten definitief verwijderd uit { $name }.
    }
# Shown with the error that stopped it.
actions-empty-failed = { $name } is niet geleegd
# { $email } is another account's address.
actions-empty-other-account = Om { $name } in { $email } te legen, open je dat account en leeg je het daar één keer.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Spam
actions-bin-trash = Prullenmand

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] { $n } gesprek definitief verwijderd.
       *[other] { $n } gesprekken definitief verwijderd.
    }
# { $email } is another account's address.
actions-delete-other-account = Om definitief te verwijderen uit { $email }, open je dat account en verwijder je daar één keer.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = { $n } weggegooid
actions-removed-many-trash = { $n } naar prullenmand verplaatst
actions-removed-many-inbox = { $n } naar inbox verplaatst
actions-removed-many-spam = { $n } gemeld als spam
actions-removed-many-restored = { $n } teruggezet
actions-removed-many-done = { $n } gemarkeerd als klaar

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Concept weggegooid
actions-removed-trash = Naar prullenmand verplaatst
actions-removed-inbox = Naar inbox verplaatst
actions-removed-spam = Gemeld als spam
actions-removed-restored = Teruggezet
actions-removed-done = Gemarkeerd als klaar

# The times offered when snoozing.
actions-snooze-later-today = Later vandaag
actions-snooze-in-three-hours = Over drie uur
actions-snooze-tomorrow-morning = Morgenochtend
actions-snooze-this-weekend = Dit weekend
actions-snooze-next-week = Volgende week
actions-snooze-no-reply-three-days = Herinner me bij geen antwoord binnen 3 dagen
actions-snooze-no-reply-week = Herinner me bij geen antwoord binnen een week

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Ik breng het { $when } terug als niemand antwoordt
actions-snoozed-until = Uitgesteld tot { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] “{ $subject }” kon niet worden gewijzigd en staat weer in de lijst: { $error }
       *[no] “{ $subject }” kon niet worden gewijzigd: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Nog geen antwoord
actions-woke-back = Terug van uitstel
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Dit account is nu niet verbonden.
actions-not-in-mailbox = Dit gesprek staat niet meer in de geopende postbus.

# Marking done what may be done already.
actions-marked-done = Gemarkeerd als klaar.
actions-done-already =
    { $n ->
        [one] Dit gesprek is al klaar.
       *[other] Deze gesprekken zijn al klaar.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Geen
actions-swipe-done = Klaar
actions-swipe-snooze = Stel uit
actions-swipe-trash = Prullenmand
actions-swipe-read = Gelezen
actions-swipe-star = Ster

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Inbox
actions-swipe-button-inbox-tip = Verplaats naar inbox
actions-swipe-button-done = Klaar
actions-swipe-button-done-tip = Markeer als klaar
actions-swipe-button-snooze = Stel uit
actions-swipe-button-snooze-tip = Stel uit
actions-swipe-button-delete = Verwijder
actions-swipe-button-delete-tip = Verwijder definitief
actions-swipe-button-trash = Prullenmand
actions-swipe-button-trash-tip = Verplaats naar prullenmand
actions-swipe-button-read = Gelezen
actions-swipe-button-read-tip = Markeer als gelezen
actions-swipe-button-unread = Ongelezen
actions-swipe-button-unread-tip = Markeer als ongelezen
actions-swipe-button-star = Ster
actions-swipe-button-star-tip = Markeer met ster
actions-swipe-button-unstar = Geen ster
actions-swipe-button-unstar-tip = Verwijder ster
actions-message-deleted = Bericht verplaatst naar prullenmand
actions-menu-send-now = Nu verzenden

actions-menu-view-source = Bron weergeven
actions-menu-appearance = Uiterlijk

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Gespreksacties
actions-menu-mailbox-a11y = Postvakacties
actions-menu-account-a11y = Accountacties
actions-menu-label-a11y = Labelacties
actions-menu-image-a11y = Afbeeldingsacties
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Vorige maand
actions-snooze-next-month-a11y = Volgende maand
