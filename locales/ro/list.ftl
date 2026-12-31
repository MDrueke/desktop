# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Toate selectate: { $n }
# Some threads are picked; { $n } is how many.
list-selected = Selectate: { $n }
list-select-all = Selectează tot
list-clear-selection = Golește selecția
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] A fost selectată prima conversație ({ $count }).
        [few] Au fost selectate primele { $count } conversații.
       *[other] Au fost selectate primele { $count } de conversații.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } conversație selectată
        [few] { $n } conversații selectate
       *[other] { $n } de conversații selectate
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Marchează ca finalizat
list-move-to-inbox = Mută în Inbox
list-read-or-unread = Citit sau necitit
list-star = Stea
list-label = Etichetă
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Primit
list-move-to = Mută în
list-snooze = Amână
list-spam = Spam
list-trash = Coș
list-select = Selectează
list-deselect = Deselectează
list-saving-to-drafts = Se salvează în Ciorne
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Salvat local, așteaptă sincronizarea
list-scheduled-to-send = Programat pentru trimitere
list-remind-if-no-reply = Amintește-mi dacă nu răspunde în 3 zile

## Pull to refresh

list-pull-to-refresh = Trageți pentru reîmprospătare
list-release-to-refresh = Eliberați pentru reîmprospătare
list-checking-for-mail = Se verifică mesajele noi…
# Shown when a refresh has finished.
list-pull-done = Gata

## The list's header

# Filter: every thread.
list-filter-all = Toate
# Filter: unread threads only.
list-filter-unread = Necitite
list-filter-needs-reply = Fără răspuns
list-compose = Compune
list-new-message = Mesaj nou

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Nimic necitit în { $mailbox }
list-empty-unread-line = Ce ați citit este tot aici.
list-empty-search-title = Niciun rezultat
# { $query } is what was searched for.
list-empty-search-line = Nimic nu se potrivește cu „{ $query }”.
list-search-for = Rezultate pentru „{ $query }”
list-create-filter = Creează filtru
list-search-count =
    { $n ->
        [one] { $count } rezultat
        [few] { $count } rezultate
       *[other] { $count } de rezultate
    }
list-search-about =
    { $n ->
        [one] Aproximativ { $count } rezultat
        [few] Aproximativ { $count } rezultate
       *[other] Aproximativ { $count } de rezultate
    }
list-empty-unlisted-title = Încă nu e totul aici
list-empty-unlisted-line = Restul nu a putut fi verificat. Reîncărcați pentru a încerca din nou.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Nimic în { $mailbox }
list-empty-snoozed-line = Apăsați H pe o conversație pentru a o lăsa deoparte până mai târziu.
new-senders-show-all = Afișează tot ({ $n })
list-empty-screener-title = Nu așteaptă nimeni
list-empty-screener-line = Mesajele de la persoane pe care nu le cunoașteți așteaptă aici răspunsul dvs.
list-empty-scheduled-line = Mesajele pe care le trimiteți mai târziu așteaptă aici până pleacă.
list-empty-reminders-line = Apăsați H și alegeți „Amintește-mi dacă nu răspunde” pentru a afla când nu răspunde nimeni.
list-empty-line = Conversațiile vor apărea aici.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Nimic necitit.
        [one] { $count } conversație necitită.
        [few] { $count } conversații necitite.
       *[other] { $count } de conversații necitite.
    }
list-idle-drafts-line = Mesajele începute așteaptă aici până le trimiteți.
# Beside the J and K keys: they move through the list.
list-idle-move = Navighează
# Beside the Return key: it opens the conversation.
list-idle-open = Deschide

## Inbox Zero

list-inbox-zero = Inbox zero.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Apăsați
list-undo-after = pentru a anula
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Programate
list-mailbox-trash = Coș de gunoi
list-mailbox-spam = Spam
list-mailbox-inbox = Inbox
list-mailbox-drafts = Ciorne
list-mailbox-sent = Trimise
list-mailbox-done = Finalizate

## The list's sections

list-section-senders = EXPEDITORI NOI
list-section-starred = CU STEA
list-section-rest = TOATE CELELALTE

## Dragging threads

list-drag-other-account = Acele conversații aparțin altui cont, iar acesta nu le poate primi.
list-drag-already-in-inbox = Deja în Inbox.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Eu

## Screen readers

list-filters-a11y = Filtru
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Necitit
list-row-starred-a11y = Cu stea
list-row-draft = Ciornă
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } și încă { $n }
        [few] { $sender } și încă { $n }
       *[other] { $sender } și încă { $n }
    }
list-row-snoozed-a11y = Amânată până la { $when }
list-row-reminder-a11y = Revine { $when } dacă nu răspunde nimeni
list-row-messages-a11y =
    { $n ->
        [one] { $n } mesaj
        [few] { $n } mesaje
       *[other] { $n } de mesaje
    }
list-row-group-a11y = Grup
list-group-count-more-a11y = { $n } sau mai multe
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Înapoi la Inbox
list-group-done-title =
    { $n ->
        [one] Marcați { $n } conversație ca finalizată?
        [few] Marcați { $n } conversații ca finalizate?
       *[other] Marcați { $n } de conversații ca finalizate?
    }
list-group-trash-title =
    { $n ->
        [one] Mutați { $n } conversație la coș?
        [few] Mutați { $n } conversații la coș?
       *[other] Mutați { $n } de conversații la coș?
    }
list-group-ask-starred = Cu stea: { $n }.
list-group-ask-older = Conversațiile mai vechi cu acest expeditor rămân.
list-row-invite-a11y = Invitație
list-row-attachments-a11y = Atașamente
list-row-note-a11y = Notă: { $note }
list-loading-a11y = Se încarcă mesajele
list-loading-more-a11y = Se încarcă mai multe conversații

list-duplicate-also-in = Și în { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Toate fișierele
files-kind-image = Imagini
files-kind-pdf = PDF-uri
files-kind-document = Documente
files-kind-sheet = Foi de calcul
files-kind-slides = Prezentări
files-kind-video = Videoclipuri
files-kind-audio = Audio
files-kind-archive = Fișiere ZIP
files-kind-invite = Invitații
files-kind-code = Cod
files-kind-other = Alte fișiere
files-anyone = Oricine
files-you = Eu
files-find = Găsește un fișier
files-kinds-a11y = Tip de fișier
files-senders-a11y = Trimis de
files-since = Fișiere din { $date }
files-everything = Toate fișierele
files-kept = Fișiere din e-mailurile păstrate ale fiecărui cont
files-keep-more = Păstrează e-mailurile mai vechi
files-downloading = Mesajele mai vechi încă se descarcă.
files-empty = Încă nu sunt fișiere
files-empty-line = Fișierele pe care le-ați trimis și primit.
files-empty-match = Niciun fișier potrivit
files-show-all = Arată toate fișierele
files-save-all = Salvează tot
files-clear = Golește
files-picked = { $n ->
    [one] 1 fișier ales
    [few] { $n } fișiere alese
   *[other] { $n } de fișiere alese
}
files-saved = { $n ->
    [one] 1 fișier salvat în { $folder }.
    [few] { $n } fișiere salvate în { $folder }.
   *[other] { $n } de fișiere salvate în { $folder }.
}
