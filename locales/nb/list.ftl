# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Alle { $n } er valgt
# Some threads are picked; { $n } is how many.
list-selected = { $n } valgt
list-select-all = Marker alle
list-clear-selection = Fjern markering
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Markerte den første { $count } samtalen.
       *[other] Markerte de første { $count } samtalene.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } samtale valgt
       *[other] { $n } samtaler valgt
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Marker som ferdig
list-move-to-inbox = Flytt til innboksen
list-read-or-unread = Lest eller ulest
list-star = Stjernemerk
list-label = Etikett
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Mottatt
list-move-to = Flytt til
list-snooze = Slumre
list-spam = Søppelpost
list-trash = Papirkurv
list-select = Velg
list-deselect = Fjern valg
list-saving-to-drafts = Lagrer i Utkast
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Lagret lokalt, venter på synkronisering
list-scheduled-to-send = Planlagt sending
list-remind-if-no-reply = Påminn meg hvis ingen svar på 3 dager

## Pull to refresh

list-pull-to-refresh = Dra for å oppdatere
list-release-to-refresh = Slipp for å oppdatere
list-checking-for-mail = Ser etter e-post…
# Shown when a refresh has finished.
list-pull-done = Ferdig

## The list's header

# Filter: every thread.
list-filter-all = Alle
# Filter: unread threads only.
list-filter-unread = Uleste
list-filter-needs-reply = Trenger svar
list-compose = Skriv
list-new-message = Ny melding

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Ingenting ulest i { $mailbox }
list-empty-unread-line = Det du har lest, er fortsatt her.
list-empty-search-title = Ingen resultater
# { $query } is what was searched for.
list-empty-search-line = Ingenting samsvarer med «{ $query }».
list-search-for = Resultater for «{ $query }»
list-create-filter = Opprett filter
list-search-count =
    { $n ->
        [one] { $count } resultat
       *[other] { $count } resultater
    }
list-search-about =
    { $n ->
        [one] Omtrent { $count } resultat
       *[other] Omtrent { $count } resultater
    }
list-empty-unlisted-title = Ikke alt er her ennå
list-empty-unlisted-line = Resten kunne ikke sjekkes. Last inn på nytt for å prøve igjen.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Ingenting i { $mailbox }
list-empty-snoozed-line = Trykk H på en samtale for å legge den bort til senere.
new-senders-show-all = Vis alle ({ $n })
list-empty-screener-title = Ingen venter
list-empty-screener-line = E-post fra folk du ikke kjenner, venter her på svaret ditt.
list-empty-scheduled-line = Meldinger du sender senere, venter her til de går.
list-empty-reminders-line = Trykk H og velg «Påminn meg hvis ingen svar» for å få beskjed når ingen svarer.
list-empty-line = Samtaler vises her.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Ingenting ulest.
        [one] { $count } ulest samtale.
       *[other] { $count } uleste samtaler.
    }
list-idle-drafts-line = Meldinger du har begynt på, venter her til du sender dem.
# Beside the J and K keys: they move through the list.
list-idle-move = Naviger
# Beside the Return key: it opens the conversation.
list-idle-open = Åpne

## Inbox Zero

list-inbox-zero = Tom innboks.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Trykk
list-undo-after = for å angre
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Planlagt
list-mailbox-trash = Papirkurv
list-mailbox-spam = Søppelpost
list-mailbox-inbox = Innboks
list-mailbox-drafts = Utkast
list-mailbox-sent = Sendt
list-mailbox-done = Ferdig

## The list's sections

list-section-senders = NYE AVSENDERE
list-section-starred = STJERNEMERKET
list-section-rest = ALT ANNET

## Dragging threads

list-drag-other-account = De samtalene hører til en annen konto, og denne kan ikke ta imot dem.
list-drag-already-in-inbox = Allerede i innboksen.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Meg

## Screen readers

list-filters-a11y = Filter
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Ulest
list-row-starred-a11y = Stjernemerket
list-row-draft = Utkast
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } og { $n } til
       *[other] { $sender } og { $n } til
    }
list-row-snoozed-a11y = Slumret til { $when }
list-row-reminder-a11y = Kommer tilbake { $when } hvis ingen svarer
list-row-messages-a11y =
    { $n ->
        [one] { $n } melding
       *[other] { $n } meldinger
    }
list-row-group-a11y = Gruppe
list-group-count-more-a11y = { $n } eller flere
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Tilbake til Innboks
list-group-done-title =
    { $n ->
        [one] Vil du markere { $n } samtale som ferdig?
       *[other] Vil du markere { $n } samtaler som ferdige?
    }
list-group-trash-title =
    { $n ->
        [one] Vil du flytte { $n } samtale til papirkurven?
       *[other] Vil du flytte { $n } samtaler til papirkurven?
    }
list-group-ask-starred = { $n } av dem har stjerne.
list-group-ask-older = Eldre samtaler med denne avsenderen blir værende.
list-row-invite-a11y = Invitasjon
list-row-attachments-a11y = Vedlegg
list-row-note-a11y = Notat: { $note }
list-loading-a11y = Laster inn e-post
list-loading-more-a11y = Laster inn flere samtaler

list-duplicate-also-in = Også i { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Alle filer
files-kind-image = Bilder
files-kind-pdf = PDF-er
files-kind-document = Dokumenter
files-kind-sheet = Regneark
files-kind-slides = Presentasjoner
files-kind-video = Videoer
files-kind-audio = Lyd
files-kind-archive = ZIP-filer
files-kind-invite = Invitasjoner
files-kind-code = Kode
files-kind-other = Andre filer
files-anyone = Alle
files-you = Meg
files-find = Finn en fil
files-kinds-a11y = Filtype
files-senders-a11y = Sendt av
files-since = Filer siden { $date }
files-everything = Alle filer
files-kept = Filer fra hver kontos lagrede e-post
files-keep-more = Behold eldre e-post
files-downloading = Eldre e-post lastes fortsatt ned.
files-empty = Ingen filer ennå
files-empty-line = Filer du har sendt og mottatt.
files-empty-match = Ingen filer passer
files-show-all = Vis alle filer
files-save-all = Lagre alle
files-clear = Fjern
files-picked = { $n ->
    [one] 1 fil valgt
   *[other] { $n } filer valgt
}
files-saved = { $n ->
    [one] Lagret 1 fil i { $folder }.
   *[other] Lagret { $n } filer i { $folder }.
}
