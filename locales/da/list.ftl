# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Alle { $n } valgt
# Some threads are picked; { $n } is how many.
list-selected = { $n } valgt
list-select-all = Vælg alle
list-clear-selection = Ryd valg
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Den første { $count } samtale er valgt.
       *[other] De første { $count } samtaler er valgt.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } samtale valgt
       *[other] { $n } samtaler valgt
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Marker som færdig
list-move-to-inbox = Flyt til indbakke
list-read-or-unread = Læst eller ulæst
list-star = Stjernemarker
list-label = Etiket
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Modtaget
list-move-to = Flyt til
list-snooze = Udsæt
list-spam = Spam
list-trash = Papirkurv
list-select = Vælg
list-deselect = Fravælg
list-saving-to-drafts = Gemmer i Kladder
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Gemt lokalt, venter på synkronisering
list-scheduled-to-send = Planlagt til afsendelse
list-remind-if-no-reply = Påmind mig, hvis intet svar om 3 dage

## Pull to refresh

list-pull-to-refresh = Træk for at opdatere
list-release-to-refresh = Slip for at opdatere
list-checking-for-mail = Tjekker for ny mail…
# Shown when a refresh has finished.
list-pull-done = Færdig

## The list's header

# Filter: every thread.
list-filter-all = Alle
# Filter: unread threads only.
list-filter-unread = Ulæste
list-filter-needs-reply = Mangler svar
list-compose = Skriv
list-new-message = Ny besked

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Intet ulæst i { $mailbox }
list-empty-unread-line = Det, du har læst, er her stadig.
list-empty-search-title = Ingen resultater
# { $query } is what was searched for.
list-empty-search-line = Intet matcher “{ $query }”.
list-search-for = Resultater for “{ $query }”
list-create-filter = Opret filter
list-search-count =
    { $n ->
        [one] { $count } resultat
       *[other] { $count } resultater
    }
list-search-about =
    { $n ->
        [one] Ca. { $count } resultat
       *[other] Ca. { $count } resultater
    }
list-empty-unlisted-title = Ikke alt er her endnu
list-empty-unlisted-line = Resten kunne ikke tjekkes. Genindlæs for at prøve igen.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Intet i { $mailbox }
list-empty-snoozed-line = Tryk på H på en samtale for at lægge den væk til senere.
new-senders-show-all = Vis alle ({ $n })
list-empty-screener-title = Ingen venter
list-empty-screener-line = Mail fra folk, du ikke kender, venter her på dit svar.
list-empty-scheduled-line = Beskeder, du sender senere, venter her, indtil de sendes.
list-empty-reminders-line = Tryk på H, og vælg “Påmind mig, hvis intet svar” for at få besked, når ingen svarer.
list-empty-line = Samtaler vises her.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Intet ulæst.
        [one] { $count } ulæst samtale.
       *[other] { $count } ulæste samtaler.
    }
list-idle-drafts-line = Beskeder, du er begyndt på, venter her, indtil du sender dem.
# Beside the J and K keys: they move through the list.
list-idle-move = Naviger
# Beside the Return key: it opens the conversation.
list-idle-open = Åbn

## Inbox Zero

list-inbox-zero = Tom indbakke.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Tryk på
list-undo-after = for at fortryde
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Planlagt
list-mailbox-trash = Papirkurv
list-mailbox-spam = Spam
list-mailbox-inbox = Indbakke
list-mailbox-drafts = Kladder
list-mailbox-sent = Sendt
list-mailbox-done = Færdig

## The list's sections

list-section-senders = NYE AFSENDERE
list-section-starred = STJERNEMARKERET
list-section-rest = ALT ANDET

## Dragging threads

list-drag-other-account = De samtaler hører til en anden konto, og denne kan ikke tage imod dem.
list-drag-already-in-inbox = Allerede i indbakken.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Mig

## Screen readers

list-filters-a11y = Filter
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Ulæst
list-row-starred-a11y = Stjernemarkeret
list-row-draft = Kladde
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } og { $n } mere
       *[other] { $sender } og { $n } flere
    }
list-row-snoozed-a11y = Udsat til { $when }
list-row-reminder-a11y = Kommer tilbage { $when }, hvis ingen svarer
list-row-messages-a11y =
    { $n ->
        [one] { $n } besked
       *[other] { $n } beskeder
    }
list-row-group-a11y = Gruppe
list-group-count-more-a11y = { $n } eller flere
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Tilbage til Indbakke
list-group-done-title =
    { $n ->
        [one] Markér { $n } samtale som færdig?
       *[other] Markér { $n } samtaler som færdige?
    }
list-group-trash-title =
    { $n ->
        [one] Flyt { $n } samtale til papirkurven?
       *[other] Flyt { $n } samtaler til papirkurven?
    }
list-group-ask-starred =
    { $n ->
        [one] { $n } af dem er stjernemarkeret.
       *[other] { $n } af dem er stjernemarkerede.
    }
list-group-ask-older = Ældre samtaler med denne afsender bliver.
list-row-invite-a11y = Invitation
list-row-attachments-a11y = Vedhæftede filer
list-row-note-a11y = Note: { $note }
list-loading-a11y = Indlæser mail
list-loading-more-a11y = Indlæser flere samtaler

list-duplicate-also-in = Også i { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Alle filer
files-kind-image = Billeder
files-kind-pdf = PDF’er
files-kind-document = Dokumenter
files-kind-sheet = Regneark
files-kind-slides = Præsentationer
files-kind-video = Videoer
files-kind-audio = Lyd
files-kind-archive = ZIP-filer
files-kind-invite = Invitationer
files-kind-code = Kode
files-kind-other = Andre filer
files-anyone = Alle
files-you = Mig
files-find = Find en fil
files-kinds-a11y = Filtype
files-senders-a11y = Sendt af
files-since = Filer siden { $date }
files-everything = Alle filer
files-kept = Filer fra hver kontos gemte mail
files-keep-more = Behold ældre mail
files-downloading = Ældre mail hentes stadig.
files-empty = Ingen filer endnu
files-empty-line = Filer, du har sendt og modtaget.
files-empty-match = Ingen filer passer
files-show-all = Vis alle filer
files-save-all = Gem alle
files-clear = Ryd
files-picked = { $n ->
    [one] 1 fil valgt
   *[other] { $n } filer valgt
}
files-saved = { $n ->
    [one] Gemte 1 fil i { $folder }.
   *[other] Gemte { $n } filer i { $folder }.
}
