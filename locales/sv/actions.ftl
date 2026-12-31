# A row's right-click menu in the message list.

actions-menu-mark-read = Markera som läst
actions-menu-mark-unread = Markera som oläst
actions-menu-star = Stjärnmärk
actions-menu-unstar = Ta bort stjärna
actions-menu-mark-done = Markera som klar
actions-menu-move-to-inbox = Flytta till inkorgen
actions-menu-move-to-trash = Flytta till papperskorgen
actions-menu-delete-forever = Radera permanent
actions-menu-report-spam = Rapportera som skräppost
actions-menu-open-in-gmail = Öppna i Gmail
actions-menu-find-from = Mejl från { $address }
actions-menu-find-with = All mejl med { $address }
actions-menu-find-subject = Mejl med det här ämnet

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Läser in { $service } för första gången…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Läser in din e-post för första gången…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } konversation
       *[other] { $n } konversationer
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Starta om
actions-menu-update = Uppdatera
actions-menu-updating = Uppdaterar till Nimbra { $version }…
actions-menu-checking = Kontrollerar Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Stäng
actions-notice-in-palette-a11y = { $action } finns också i kommandopaletten, { $key }.
actions-menu-undo = Ångra
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Skickat

# The composer's From menu.
actions-menu-edit-addresses = Redigera adresser…

# The label picker.
actions-menu-search = Sök
actions-menu-no-matches = Inga träffar
actions-menu-labels-need-account = Etiketter kräver ett anslutet konto.
actions-menu-one-account = Välj konversationer från ett konto.
actions-menu-no-labels = Du har inga etiketter än.
actions-menu-no-tags = Du har inga taggar än.
actions-menu-create-new = Skapa ny…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Inkorg
actions-menu-spam = Skräppost
actions-menu-nowhere = Det finns ingenstans att flytta det här än.

actions-menu-copy = Kopiera
actions-menu-open-link = Öppna länk
actions-menu-copy-link = Kopiera länk
actions-menu-save-image = Spara bild som…
actions-menu-copy-image = Kopiera bild
actions-menu-open-image = Öppna bild
actions-menu-copy-nimbra-link = Kopiera Nimbra-länk
actions-link-copied = Länken har kopierats
actions-address-copied = Adressen har kopierats

# The composer's signature menu.
actions-menu-no-signature = Ingen signatur
actions-menu-edit-signatures = Redigera signaturer…
actions-menu-reset-signature = Återställ den sparade signaturen
# A signature saved without a name.
actions-menu-untitled-signature = Namnlös

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Redigera…
actions-menu-new-folder-inside = Ny mapp i den…
actions-menu-delete-folder = Radera mapp…
actions-menu-new-label-inside = Ny etikett i den…
actions-menu-delete-label = Radera etikett…
actions-menu-delete-tag = Radera tagg…
actions-menu-move-up = Flytta upp
actions-menu-move-down = Flytta ned
actions-menu-mute-notifications = Stäng av notiser
actions-menu-unmute-notifications = Slå på notiser

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Visa i sidofältet
actions-menu-show-mailbox = Visa { $name }
actions-menu-show-all-hidden = Visa alla
actions-menu-sidebar-settings = Inställningar för sidofältet …
actions-menu-hide-from-sidebar = Göm i sidofältet
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Återställ ordningen för inkorgskategorier
        [labels] Återställ ordningen för etiketter
        [folders] Återställ ordningen för mappar
       *[other] Återställ ordningen för brevlådor
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Töm skräpposten…
       *[trash] Töm papperskorgen…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Läsläge
actions-menu-original = Originalvy
actions-menu-forward-attachment = Vidarebefordra som bilaga
actions-menu-print-conversation = Skriv ut konversationen
actions-menu-print = Skriv ut
actions-menu-save-all-attachments = Spara alla bilagor
actions-menu-avatar-color = Avatarfärg
actions-menu-always-show-in = Visa alltid i…
actions-menu-category-automatic = Automatiskt
actions-menu-category-put = { $name } visas alltid i { $category }
actions-menu-category-put-automatic = { $name } sorteras automatiskt igen
actions-menu-filter-like-this = Filtrera meddelanden som detta
actions-menu-block-name = Blockera { $name }
actions-menu-unblock-name = Avblockera { $name }
actions-menu-delete-message = Radera det här meddelandet
actions-menu-restore-message = Återställ det här meddelandet
actions-menu-mark-unread-from-here = Markera som oläst härifrån
actions-menu-translate = Översätt
actions-menu-remind-if-no-reply = Påminn mig om inget svar kommer

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Tömmer { $name }…
actions-empty-already = { $name } var redan tom.
actions-emptied =
    { $n ->
        [one] Raderade { $n } meddelande från { $name } permanent.
       *[other] Raderade { $n } meddelanden från { $name } permanent.
    }
# Shown with the error that stopped it.
actions-empty-failed = { $name } tömdes inte
# { $email } is another account's address.
actions-empty-other-account = För att tömma { $name } i { $email }, öppna det kontot och töm den där en gång.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Skräppost
actions-bin-trash = Papperskorg

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] Raderade { $n } konversation permanent.
       *[other] Raderade { $n } konversationer permanent.
    }
# { $email } is another account's address.
actions-delete-other-account = För att radera permanent från { $email }, öppna det kontot och radera där en gång.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = { $n } slängda
actions-removed-many-trash = { $n } flyttade till papperskorgen
actions-removed-many-inbox = { $n } flyttade till inkorgen
actions-removed-many-spam = { $n } rapporterade som skräppost
actions-removed-many-restored = { $n } återställda
actions-removed-many-done = { $n } markerade som klara

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Utkastet har slängts
actions-removed-trash = Flyttad till papperskorgen
actions-removed-inbox = Flyttad till inkorgen
actions-removed-spam = Rapporterad som skräppost
actions-removed-restored = Återställd
actions-removed-done = Markerad som klar

# The times offered when snoozing.
actions-snooze-later-today = Senare i dag
actions-snooze-in-three-hours = Om tre timmar
actions-snooze-tomorrow-morning = I morgon bitti
actions-snooze-this-weekend = I helgen
actions-snooze-next-week = Nästa vecka
actions-snooze-no-reply-three-days = Påminn mig om inget svar inom 3 dagar
actions-snooze-no-reply-week = Påminn mig om inget svar inom en vecka

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Jag tar tillbaka den { $when } om ingen svarar
actions-snoozed-until = Snoozad till { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] ”{ $subject }” kunde inte ändras och är tillbaka i listan: { $error }
       *[no] ”{ $subject }” kunde inte ändras: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Inget svar än
actions-woke-back = Tillbaka från snooze
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Kontot är inte anslutet just nu.
actions-not-in-mailbox = Konversationen finns inte längre i den öppna brevlådan.

# Marking done what may be done already.
actions-marked-done = Markerad som klar.
actions-done-already =
    { $n ->
        [one] Konversationen är redan klar.
       *[other] Konversationerna är redan klara.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Ingen
actions-swipe-done = Klar
actions-swipe-snooze = Snooza
actions-swipe-trash = Papperskorg
actions-swipe-read = Läst
actions-swipe-star = Stjärna

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Inkorg
actions-swipe-button-inbox-tip = Flytta till inkorgen
actions-swipe-button-done = Klar
actions-swipe-button-done-tip = Markera som klar
actions-swipe-button-snooze = Snooza
actions-swipe-button-snooze-tip = Snooza
actions-swipe-button-delete = Radera
actions-swipe-button-delete-tip = Radera för alltid
actions-swipe-button-trash = Släng
actions-swipe-button-trash-tip = Flytta till papperskorgen
actions-swipe-button-read = Läst
actions-swipe-button-read-tip = Markera som läst
actions-swipe-button-unread = Oläst
actions-swipe-button-unread-tip = Markera som oläst
actions-swipe-button-star = Stjärna
actions-swipe-button-star-tip = Stjärnmärk
actions-swipe-button-unstar = Ingen stjärna
actions-swipe-button-unstar-tip = Ta bort stjärna
actions-message-deleted = Meddelandet flyttades till papperskorgen
actions-menu-send-now = Skicka nu

actions-menu-view-source = Visa källkod
actions-menu-appearance = Utseende

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Åtgärder för konversation
actions-menu-mailbox-a11y = Åtgärder för brevlåda
actions-menu-account-a11y = Åtgärder för konto
actions-menu-label-a11y = Åtgärder för etikett
actions-menu-image-a11y = Åtgärder för bild
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Föregående månad
actions-snooze-next-month-a11y = Nästa månad
