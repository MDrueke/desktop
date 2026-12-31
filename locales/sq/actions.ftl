# A row's right-click menu in the message list.

actions-menu-mark-read = Shëno si të lexuar
actions-menu-mark-unread = Shëno si të palexuar
actions-menu-star = Vendos yll
actions-menu-unstar = Hiq yllin
actions-menu-mark-done = Shëno si të kryer
actions-menu-move-to-inbox = Zhvendos te kutia hyrëse
actions-menu-move-to-trash = Zhvendos në kosh
actions-menu-delete-forever = Fshi përgjithmonë
actions-menu-report-spam = Raporto si spam
actions-menu-open-in-gmail = Hap në Gmail
actions-menu-find-from = Posta nga { $address }
actions-menu-find-with = Gjithë posta me { $address }
actions-menu-find-subject = Posta me këtë subjekt

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Po ngarkohet { $service } për herë të parë…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Po ngarkohet posta për herë të parë…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } bisedë
       *[other] { $n } biseda
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Rinis
actions-menu-update = Përditëso
actions-menu-updating = Po përditësohet në Nimbra { $version }…
actions-menu-checking = Po kontrollohet Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Hiq
actions-notice-in-palette-a11y = { $action } gjendet edhe te paleta e komandave, { $key }.
actions-menu-undo = Zhbëj
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = U dërgua

# The composer's From menu.
actions-menu-edit-addresses = Redakto adresat…

# The label picker.
actions-menu-search = Kërko
actions-menu-no-matches = Asnjë përputhje
actions-menu-labels-need-account = Etiketat kërkojnë një llogari të lidhur.
actions-menu-one-account = Zgjidhni biseda nga një llogari.
actions-menu-no-labels = Nuk keni ende etiketa.
actions-menu-no-tags = Nuk keni ende shenja.
actions-menu-create-new = Krijo të re…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Kutia hyrëse
actions-menu-spam = Spam
actions-menu-nowhere = Ende s’ka ku të zhvendoset.

actions-menu-copy = Kopjo
actions-menu-open-link = Hap lidhjen
actions-menu-copy-link = Kopjo lidhjen
actions-menu-save-image = Ruaj imazhin si…
actions-menu-copy-image = Kopjo imazhin
actions-menu-open-image = Hap imazhin
actions-menu-copy-nimbra-link = Kopjo lidhjen e Nimbra
actions-link-copied = Lidhja u kopjua
actions-address-copied = Adresa u kopjua

# The composer's signature menu.
actions-menu-no-signature = Pa nënshkrim
actions-menu-edit-signatures = Redakto nënshkrimet…
actions-menu-reset-signature = Rikthe nënshkrimin e ruajtur
# A signature saved without a name.
actions-menu-untitled-signature = Pa titull

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Redakto…
actions-menu-new-folder-inside = Dosje e re brenda…
actions-menu-delete-folder = Fshi dosjen…
actions-menu-new-label-inside = Etiketë e re brenda…
actions-menu-delete-label = Fshi etiketën…
actions-menu-delete-tag = Fshi shenjën…
actions-menu-move-up = Ngrije lart
actions-menu-move-down = Ule poshtë
actions-menu-mute-notifications = Hesht njoftimet
actions-menu-unmute-notifications = Aktivizo njoftimet

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Shfaq në shiritin anësor
actions-menu-show-mailbox = Shfaq { $name }
actions-menu-show-all-hidden = Shfaqi të gjitha
actions-menu-sidebar-settings = Preferencat e shiritit anësor…
actions-menu-hide-from-sidebar = Fshih nga shiriti anësor
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Rivendos renditjen e kategorive të kutisë hyrëse
        [labels] Rivendos renditjen e etiketave
        [folders] Rivendos renditjen e dosjeve
       *[other] Rivendos renditjen e kutive
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Zbraz Spam…
       *[trash] Zbraz Koshin…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Pamja e leximit
actions-menu-original = Pamja origjinale
actions-menu-forward-attachment = Përcill si bashkëngjitje
actions-menu-print-conversation = Printo bisedën
actions-menu-print = Printo
actions-menu-save-all-attachments = Ruaji të gjitha bashkëngjitjet
actions-menu-avatar-color = Ngjyra e avatarit
actions-menu-always-show-in = Shfaq gjithmonë te…
actions-menu-category-automatic = Automatike
actions-menu-category-put = { $name } do të shfaqet gjithmonë te { $category }
actions-menu-category-put-automatic = { $name } renditet sërish automatikisht
actions-menu-filter-like-this = Filtro mesazhe si ky
actions-menu-block-name = Blloko { $name }
actions-menu-unblock-name = Zhblloko { $name }
actions-menu-delete-message = Fshi këtë mesazh
actions-menu-restore-message = Rikthe këtë mesazh
actions-menu-mark-unread-from-here = Shëno si të palexuar që këtu
actions-menu-translate = Përkthe
actions-menu-remind-if-no-reply = Më kujto nëse nuk ka përgjigje

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Po zbrazet { $name }…
actions-empty-already = { $name } ishte tashmë bosh.
actions-emptied =
    { $n ->
        [one] U fshi përgjithmonë { $n } mesazh nga { $name }.
       *[other] U fshinë përgjithmonë { $n } mesazhe nga { $name }.
    }
# Shown with the error that stopped it.
actions-empty-failed = { $name } nuk u zbraz
# { $email } is another account's address.
actions-empty-other-account = Për të zbrazur dosjen { $name } te { $email }, hapni atë llogari dhe zbrazeni atje një herë.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Spam
actions-bin-trash = Koshi

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] U fshi përgjithmonë { $n } bisedë.
       *[other] U fshinë përgjithmonë { $n } biseda.
    }
# { $email } is another account's address.
actions-delete-other-account = Për të fshirë përgjithmonë nga { $email }, hapni atë llogari dhe fshini atje një herë.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = { $n } u hodhën poshtë
actions-removed-many-trash = { $n } u zhvendosën në kosh
actions-removed-many-inbox = { $n } u zhvendosën te kutia hyrëse
actions-removed-many-spam = { $n } u raportuan si spam
actions-removed-many-restored = { $n } u rikthyen
actions-removed-many-done = { $n } u shënuan si të kryera

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Skica u hodh poshtë
actions-removed-trash = U zhvendos në kosh
actions-removed-inbox = U zhvendos te kutia hyrëse
actions-removed-spam = U raportua si spam
actions-removed-restored = U rikthye
actions-removed-done = U shënua si e kryer

# The times offered when snoozing.
actions-snooze-later-today = Më vonë sot
actions-snooze-in-three-hours = Pas tri orësh
actions-snooze-tomorrow-morning = Nesër në mëngjes
actions-snooze-this-weekend = Këtë fundjavë
actions-snooze-next-week = Javën e ardhshme
actions-snooze-no-reply-three-days = Më kujto nëse s’ka përgjigje për 3 ditë
actions-snooze-no-reply-week = Më kujto nëse s’ka përgjigje për një javë

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Do të kthehet { $when } nëse askush nuk përgjigjet
actions-snoozed-until = E shtyrë deri { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] “{ $subject }” nuk u ndryshua dot dhe u kthye në listë: { $error }
       *[no] “{ $subject }” nuk u ndryshua dot: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Ende pa përgjigje
actions-woke-back = U kthye nga shtyrja
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Kjo llogari nuk është e lidhur tani.
actions-not-in-mailbox = Kjo bisedë nuk është më në kutinë e hapur.

# Marking done what may be done already.
actions-marked-done = U shënua si e kryer.
actions-done-already =
    { $n ->
        [one] Kjo bisedë është tashmë e kryer.
       *[other] Këto biseda janë tashmë të kryera.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Asnjë
actions-swipe-done = Kryer
actions-swipe-snooze = Shtyj
actions-swipe-trash = Kosh
actions-swipe-read = Lexuar
actions-swipe-star = Yll

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Hyrëse
actions-swipe-button-inbox-tip = Zhvendos te kutia hyrëse
actions-swipe-button-done = Kryer
actions-swipe-button-done-tip = Shëno si të kryer
actions-swipe-button-snooze = Shtyj
actions-swipe-button-snooze-tip = Shtyj
actions-swipe-button-delete = Fshi
actions-swipe-button-delete-tip = Fshi përgjithmonë
actions-swipe-button-trash = Kosh
actions-swipe-button-trash-tip = Zhvendos në kosh
actions-swipe-button-read = Lexuar
actions-swipe-button-read-tip = Shëno si të lexuar
actions-swipe-button-unread = Palexuar
actions-swipe-button-unread-tip = Shëno si të palexuar
actions-swipe-button-star = Yll
actions-swipe-button-star-tip = Vendos yll
actions-swipe-button-unstar = Pa yll
actions-swipe-button-unstar-tip = Hiq yllin
actions-message-deleted = Mesazhi u zhvendos në kosh
actions-menu-send-now = Dërgo tani

actions-menu-view-source = Shfaq burimin
actions-menu-appearance = Pamja

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Veprimet e bisedës
actions-menu-mailbox-a11y = Veprime për kutinë
actions-menu-account-a11y = Veprime për llogarinë
actions-menu-label-a11y = Veprime për etiketën
actions-menu-image-a11y = Veprime për imazhin
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Muaji i mëparshëm
actions-snooze-next-month-a11y = Muaji tjetër
