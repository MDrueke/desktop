# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Të { $n } të zgjedhura
# Some threads are picked; { $n } is how many.
list-selected = { $n } të zgjedhura
list-select-all = Zgjidhi të gjitha
list-clear-selection = Hiq përzgjedhjen
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] U zgjodh biseda e parë ({ $count }).
       *[other] U zgjodhën { $count } bisedat e para.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } bisedë, e zgjedhur
       *[other] { $n } biseda, të zgjedhura
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Shëno si të kryer
list-move-to-inbox = Zhvendos te kutia hyrëse
list-read-or-unread = E lexuar ose e palexuar
list-star = Yll
list-label = Etiketë
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Marrë më
list-move-to = Zhvendos te
list-snooze = Shtyj
list-spam = Spam
list-trash = Kosh
list-select = Zgjidh
list-deselect = Hiq zgjedhjen
list-saving-to-drafts = Po ruhet te Skicat
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = U ruajt lokalisht, pret sinkronizimin
list-scheduled-to-send = Planifikuar për dërgim
list-remind-if-no-reply = Më kujto nëse s’ka përgjigje brenda 3 ditëve

## Pull to refresh

list-pull-to-refresh = Tërhiqni për të rifreskuar
list-release-to-refresh = Lëshoni për të rifreskuar
list-checking-for-mail = Po kontrollohet posta…
# Shown when a refresh has finished.
list-pull-done = Gati

## The list's header

# Filter: every thread.
list-filter-all = Të gjitha
# Filter: unread threads only.
list-filter-unread = Të palexuara
list-filter-needs-reply = Pa përgjigje
list-compose = Shkruaj
list-new-message = Mesazh i ri

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Asgjë e palexuar te { $mailbox }
list-empty-unread-line = Ato që keni lexuar janë ende këtu.
list-empty-search-title = Asnjë rezultat
# { $query } is what was searched for.
list-empty-search-line = Asgjë nuk përputhet me “{ $query }”.
list-search-for = Rezultatet për “{ $query }”
list-create-filter = Krijo filtër
list-search-count =
    { $n ->
        [one] { $count } rezultat
       *[other] { $count } rezultate
    }
list-search-about =
    { $n ->
        [one] Rreth { $count } rezultat
       *[other] Rreth { $count } rezultate
    }
list-empty-unlisted-title = Jo gjithçka është këtu ende
list-empty-unlisted-line = Pjesa tjetër nuk u kontrollua dot. Ringarkoni për të provuar përsëri.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Asgjë te { $mailbox }
list-empty-snoozed-line = Shtypni H mbi një bisedë për ta lënë mënjanë deri më vonë.
new-senders-show-all = Shfaq të gjitha ({ $n })
list-empty-screener-title = Askush nuk po pret
list-empty-screener-line = Posta nga njerëz që nuk i njeh pret këtu përgjigjen tënde.
list-empty-scheduled-line = Mesazhet që i dërgoni më vonë presin këtu deri sa të nisen.
list-empty-reminders-line = Shtypni H dhe zgjidhni “Më kujto nëse s’ka përgjigje” që të njoftoheni kur nuk përgjigjet askush.
list-empty-line = Bisedat do të shfaqen këtu.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Asgjë e palexuar.
        [one] { $count } bisedë e palexuar.
       *[other] { $count } biseda të palexuara.
    }
list-idle-drafts-line = Mesazhet që keni nisur presin këtu deri sa t’i dërgoni.
# Beside the J and K keys: they move through the list.
list-idle-move = Lëviz
# Beside the Return key: it opens the conversation.
list-idle-open = Hap

## Inbox Zero

list-inbox-zero = Inbox Zero.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Shtypni
list-undo-after = për ta zhbërë
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Të planifikuara
list-mailbox-trash = Koshi
list-mailbox-spam = Spam
list-mailbox-inbox = Kutia hyrëse
list-mailbox-drafts = Skicat
list-mailbox-sent = Të dërguarat
list-mailbox-done = Kryer

## The list's sections

list-section-senders = DËRGUES TË RINJ
list-section-starred = TË PREFERUARAT
list-section-rest = GJITHÇKA TJETËR

## Dragging threads

list-drag-other-account = Ato biseda i përkasin një llogarie tjetër, dhe kjo nuk mund t’i pranojë.
list-drag-already-in-inbox = Është tashmë në kutinë hyrëse.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Unë

## Screen readers

list-filters-a11y = Filtër
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = E palexuar
list-row-starred-a11y = E preferuar
list-row-draft = Skicë
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } dhe { $n } tjetër
       *[other] { $sender } dhe { $n } të tjerë
    }
list-row-snoozed-a11y = E shtyrë deri { $when }
list-row-reminder-a11y = Kthehet { $when } nëse nuk përgjigjet askush
list-row-messages-a11y =
    { $n ->
        [one] { $n } mesazh
       *[other] { $n } mesazhe
    }
list-row-group-a11y = Grup
list-group-count-more-a11y = { $n } ose më shumë
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Kthehu te kutia hyrëse
list-group-done-title =
    { $n ->
        [one] Të shënohet { $n } bisedë si e kryer?
       *[other] Të shënohen { $n } biseda si të kryera?
    }
list-group-trash-title =
    { $n ->
        [one] Të zhvendoset { $n } bisedë në kosh?
       *[other] Të zhvendosen { $n } biseda në kosh?
    }
list-group-ask-starred = Me yll: { $n }.
list-group-ask-older = Bisedat më të vjetra me këtë dërgues mbeten.
list-row-invite-a11y = Ftesë
list-row-attachments-a11y = Bashkëngjitje
list-row-note-a11y = Shënim: { $note }
list-loading-a11y = Po ngarkohet posta
list-loading-more-a11y = Po ngarkohen më shumë biseda

list-duplicate-also-in = Edhe në { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Të gjithë skedarët
files-kind-image = Figura
files-kind-pdf = PDF
files-kind-document = Dokumente
files-kind-sheet = Fletëllogaritëse
files-kind-slides = Prezantime
files-kind-video = Video
files-kind-audio = Audio
files-kind-archive = Skedarë ZIP
files-kind-invite = Ftesa
files-kind-code = Kod
files-kind-other = Skedarë të tjerë
files-anyone = Kushdo
files-you = Unë
files-find = Gjej një skedar
files-kinds-a11y = Lloji i skedarit
files-senders-a11y = Dërguar nga
files-since = Skedarë që nga { $date }
files-everything = Të gjithë skedarët
files-kept = Skedarë nga posta e ruajtur e çdo llogarie
files-keep-more = Mbaj postën më të vjetër
files-downloading = Posta më e vjetër po shkarkohet ende.
files-empty = Ende pa skedarë
files-empty-line = Skedarët që keni dërguar dhe marrë.
files-empty-match = Asnjë skedar nuk përputhet
files-show-all = Shfaq të gjithë skedarët
files-save-all = Ruaji të gjithë
files-clear = Pastro
files-picked = { $n ->
    [one] 1 skedar i zgjedhur
   *[other] { $n } skedarë të zgjedhur
}
files-saved = { $n ->
    [one] U ruajt 1 skedar te { $folder }.
   *[other] U ruajtën { $n } skedarë te { $folder }.
}
