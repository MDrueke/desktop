# A row's right-click menu in the message list.

actions-menu-mark-read = Marchează ca citit
actions-menu-mark-unread = Marchează ca necitit
actions-menu-star = Adaugă stea
actions-menu-unstar = Elimină steaua
actions-menu-mark-done = Marchează ca finalizat
actions-menu-move-to-inbox = Mută în Inbox
actions-menu-move-to-trash = Mută la coș
actions-menu-delete-forever = Șterge definitiv
actions-menu-report-spam = Raportează ca spam
actions-menu-open-in-gmail = Deschide în Gmail
actions-menu-find-from = E-mailuri de la { $address }
actions-menu-find-with = Toate e-mailurile cu { $address }
actions-menu-find-subject = E-mailuri cu acest subiect

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Se încarcă { $service } pentru prima dată…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Se încarcă e-mailurile pentru prima dată…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } conversație
        [few] { $n } conversații
       *[other] { $n } de conversații
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Repornește
actions-menu-update = Actualizează
actions-menu-updating = Se actualizează la Nimbra { $version }…
actions-menu-checking = Se verifică Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Închide
actions-notice-in-palette-a11y = { $action } se află și în paleta de comenzi, { $key }.
actions-menu-undo = Anulează
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Trimis

# The composer's From menu.
actions-menu-edit-addresses = Editează adresele…

# The label picker.
actions-menu-search = Caută
actions-menu-no-matches = Niciun rezultat
actions-menu-labels-need-account = Etichetele necesită un cont conectat.
actions-menu-one-account = Alegeți conversații dintr-un singur cont.
actions-menu-no-labels = Nu aveți încă etichete.
actions-menu-no-tags = Nu aveți încă marcaje.
actions-menu-create-new = Creează…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Inbox
actions-menu-spam = Spam
actions-menu-nowhere = Încă nu există unde să mutați asta.

actions-menu-copy = Copiază
actions-menu-open-link = Deschide linkul
actions-menu-copy-link = Copiază linkul
actions-menu-save-image = Salvează imaginea ca…
actions-menu-copy-image = Copiază imaginea
actions-menu-open-image = Deschide imaginea
actions-menu-copy-nimbra-link = Copiază linkul Nimbra
actions-link-copied = Link copiat
actions-address-copied = Adresă copiată

# The composer's signature menu.
actions-menu-no-signature = Fără semnătură
actions-menu-edit-signatures = Editează semnăturile…
actions-menu-reset-signature = Revino la semnătura salvată
# A signature saved without a name.
actions-menu-untitled-signature = Fără titlu

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Editează…
actions-menu-new-folder-inside = Dosar nou în interior…
actions-menu-delete-folder = Șterge dosarul…
actions-menu-new-label-inside = Etichetă nouă în interior…
actions-menu-delete-label = Șterge eticheta…
actions-menu-delete-tag = Șterge marcajul…
actions-menu-move-up = Mută în sus
actions-menu-move-down = Mută în jos
actions-menu-mute-notifications = Dezactivează notificările
actions-menu-unmute-notifications = Activează notificările

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Afișează în bara laterală
actions-menu-show-mailbox = Afișează { $name }
actions-menu-show-all-hidden = Afișează tot
actions-menu-sidebar-settings = Setări pentru bara laterală…
actions-menu-hide-from-sidebar = Ascunde din bara laterală
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Resetează ordinea categoriilor căsuței de intrare
        [labels] Resetează ordinea etichetelor
        [folders] Resetează ordinea dosarelor
       *[other] Resetează ordinea căsuțelor
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Golește Spam…
       *[trash] Golește coșul de gunoi…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Vizualizare cititor
actions-menu-original = Vizualizare originală
actions-menu-forward-attachment = Redirecționează ca atașament
actions-menu-print-conversation = Tipărește conversația
actions-menu-print = Tipărește
actions-menu-save-all-attachments = Salvează toate atașamentele
actions-menu-avatar-color = Culoarea avatarului
actions-menu-always-show-in = Afișează mereu în…
actions-menu-category-automatic = Automat
actions-menu-category-put = { $name } va apărea mereu în { $category }
actions-menu-category-put-automatic = { $name } este sortat din nou automat
actions-menu-filter-like-this = Filtrează mesaje similare
actions-menu-block-name = Blochează { $name }
actions-menu-unblock-name = Deblochează { $name }
actions-menu-delete-message = Șterge acest mesaj
actions-menu-restore-message = Restaurează acest mesaj
actions-menu-mark-unread-from-here = Marchează ca necitit de aici
actions-menu-translate = Tradu
actions-menu-remind-if-no-reply = Amintește-mi dacă nu primesc răspuns

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Se golește { $name }…
actions-empty-already = { $name } era deja gol.
actions-emptied =
    { $n ->
        [one] { $n } mesaj șters definitiv din { $name }.
        [few] { $n } mesaje șterse definitiv din { $name }.
       *[other] { $n } de mesaje șterse definitiv din { $name }.
    }
# Shown with the error that stopped it.
actions-empty-failed = { $name } nu a fost golit
# { $email } is another account's address.
actions-empty-other-account = Pentru a goli { $name } în { $email }, deschideți acel cont și goliți-l acolo o dată.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Spam
actions-bin-trash = Coș de gunoi

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] { $n } conversație ștearsă definitiv.
        [few] { $n } conversații șterse definitiv.
       *[other] { $n } de conversații șterse definitiv.
    }
# { $email } is another account's address.
actions-delete-other-account = Pentru a șterge definitiv din { $email }, deschideți acel cont și ștergeți acolo o dată.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = Ciorne eliminate: { $n }
actions-removed-many-trash = Mutate la coș: { $n }
actions-removed-many-inbox = Mutate în Inbox: { $n }
actions-removed-many-spam = Raportate ca spam: { $n }
actions-removed-many-restored = Restaurate: { $n }
actions-removed-many-done = Marcate ca finalizate: { $n }

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Ciornă eliminată
actions-removed-trash = Mutată la coș
actions-removed-inbox = Mutată în Inbox
actions-removed-spam = Raportată ca spam
actions-removed-restored = Restaurată
actions-removed-done = Marcată ca finalizată

# The times offered when snoozing.
actions-snooze-later-today = Mai târziu azi
actions-snooze-in-three-hours = Peste trei ore
actions-snooze-tomorrow-morning = Mâine dimineață
actions-snooze-this-weekend = Weekendul acesta
actions-snooze-next-week = Săptămâna viitoare
actions-snooze-no-reply-three-days = Amintește-mi dacă nu răspunde în 3 zile
actions-snooze-no-reply-week = Amintește-mi dacă nu răspunde într-o săptămână

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = O aduc înapoi { $when } dacă nu răspunde nimeni
actions-snoozed-until = Amânată până { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] „{ $subject }” nu a putut fi modificat și este din nou în listă: { $error }
       *[no] „{ $subject }” nu a putut fi modificat: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Încă niciun răspuns
actions-woke-back = Revenită după amânare
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Acest cont nu este conectat acum.
actions-not-in-mailbox = Conversația nu mai este în căsuța deschisă.

# Marking done what may be done already.
actions-marked-done = Marcată ca finalizată.
actions-done-already =
    { $n ->
        [one] Conversația este deja finalizată.
        [few] Conversațiile sunt deja finalizate.
       *[other] Conversațiile sunt deja finalizate.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Niciuna
actions-swipe-done = Finalizat
actions-swipe-snooze = Amână
actions-swipe-trash = Coș
actions-swipe-read = Citit
actions-swipe-star = Stea

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Inbox
actions-swipe-button-inbox-tip = Mută în Inbox
actions-swipe-button-done = Finalizat
actions-swipe-button-done-tip = Marchează ca finalizat
actions-swipe-button-snooze = Amână
actions-swipe-button-snooze-tip = Amână
actions-swipe-button-delete = Șterge
actions-swipe-button-delete-tip = Șterge definitiv
actions-swipe-button-trash = Coș
actions-swipe-button-trash-tip = Mută la coș
actions-swipe-button-read = Citit
actions-swipe-button-read-tip = Marchează ca citit
actions-swipe-button-unread = Necitit
actions-swipe-button-unread-tip = Marchează ca necitit
actions-swipe-button-star = Stea
actions-swipe-button-star-tip = Adaugă stea
actions-swipe-button-unstar = Fără stea
actions-swipe-button-unstar-tip = Elimină steaua
actions-message-deleted = Mesaj mutat la coș
actions-menu-send-now = Trimite acum

actions-menu-view-source = Vezi sursa
actions-menu-appearance = Aspect

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Acțiuni pentru conversație
actions-menu-mailbox-a11y = Acțiuni pentru căsuță
actions-menu-account-a11y = Acțiuni pentru cont
actions-menu-label-a11y = Acțiuni pentru etichetă
actions-menu-image-a11y = Acțiuni pentru imagine
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Luna anterioară
actions-snooze-next-month-a11y = Luna următoare
