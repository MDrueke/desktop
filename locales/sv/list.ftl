# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Alla { $n } markerade
# Some threads are picked; { $n } is how many.
list-selected = { $n } markerade
list-select-all = Markera alla
list-clear-selection = Avmarkera
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Markerade den första { $count } konversationen.
       *[other] Markerade de första { $count } konversationerna.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } konversation markerad
       *[other] { $n } konversationer markerade
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Markera som klar
list-move-to-inbox = Flytta till inkorgen
list-read-or-unread = Läst eller oläst
list-star = Stjärnmärk
list-label = Etikett
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Mottaget
list-move-to = Flytta till
list-snooze = Snooza
list-spam = Skräppost
list-trash = Papperskorg
list-select = Markera
list-deselect = Avmarkera
list-saving-to-drafts = Sparar i Utkast
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Sparat lokalt, väntar på synkronisering
list-scheduled-to-send = Schemalagt att skickas
list-remind-if-no-reply = Påminn mig om inget svar inom 3 dagar

## Pull to refresh

list-pull-to-refresh = Dra för att uppdatera
list-release-to-refresh = Släpp för att uppdatera
list-checking-for-mail = Hämtar ny post…
# Shown when a refresh has finished.
list-pull-done = Klart

## The list's header

# Filter: every thread.
list-filter-all = Alla
# Filter: unread threads only.
list-filter-unread = Olästa
list-filter-needs-reply = Behöver svar
list-compose = Skriv
list-new-message = Nytt meddelande

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Inget oläst i { $mailbox }
list-empty-unread-line = Det du har läst finns kvar här.
list-empty-search-title = Inga resultat
# { $query } is what was searched for.
list-empty-search-line = Inget matchar ”{ $query }”.
list-search-for = Resultat för “{ $query }”
list-create-filter = Skapa filter
list-search-count =
    { $n ->
        [one] { $count } resultat
       *[other] { $count } resultat
    }
list-search-about =
    { $n ->
        [one] Cirka { $count } resultat
       *[other] Cirka { $count } resultat
    }
list-empty-unlisted-title = Allt är inte här än
list-empty-unlisted-line = Resten kunde inte kontrolleras. Läs in igen för att försöka på nytt.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Inget i { $mailbox }
list-empty-snoozed-line = Tryck på H på en konversation för att lägga undan den till senare.
new-senders-show-all = Visa alla ({ $n })
list-empty-screener-title = Ingen väntar
list-empty-screener-line = E-post från personer du inte känner väntar här på ditt svar.
list-empty-scheduled-line = Meddelanden du skickar senare väntar här tills de går iväg.
list-empty-reminders-line = Tryck på H och välj ”Påminn mig om inget svar” för att få veta när ingen svarar.
list-empty-line = Konversationer visas här.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Inget oläst.
        [one] { $count } oläst konversation.
       *[other] { $count } olästa konversationer.
    }
list-idle-drafts-line = Meddelanden du har påbörjat väntar här tills du skickar dem.
# Beside the J and K keys: they move through the list.
list-idle-move = Navigera
# Beside the Return key: it opens the conversation.
list-idle-open = Öppna

## Inbox Zero

list-inbox-zero = Inbox zero.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Tryck på
list-undo-after = för att ångra
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Schemalagt
list-mailbox-trash = Papperskorg
list-mailbox-spam = Skräppost
list-mailbox-inbox = Inkorg
list-mailbox-drafts = Utkast
list-mailbox-sent = Skickat
list-mailbox-done = Klart

## The list's sections

list-section-senders = NYA AVSÄNDARE
list-section-starred = STJÄRNMÄRKT
list-section-rest = ALLT ANNAT

## Dragging threads

list-drag-other-account = De konversationerna hör till ett annat konto, och det här kan inte ta emot dem.
list-drag-already-in-inbox = Redan i inkorgen.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Jag

## Screen readers

list-filters-a11y = Filter
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Oläst
list-row-starred-a11y = Stjärnmärkt
list-row-draft = Utkast
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } och { $n } till
       *[other] { $sender } och { $n } till
    }
list-row-snoozed-a11y = Snoozad till { $when }
list-row-reminder-a11y = Kommer tillbaka { $when } om ingen svarar
list-row-messages-a11y =
    { $n ->
        [one] { $n } meddelande
       *[other] { $n } meddelanden
    }
list-row-group-a11y = Grupp
list-group-count-more-a11y = { $n } eller fler
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Tillbaka till Inkorg
list-group-done-title =
    { $n ->
        [one] Markera { $n } konversation som klar?
       *[other] Markera { $n } konversationer som klara?
    }
list-group-trash-title =
    { $n ->
        [one] Flytta { $n } konversation till papperskorgen?
       *[other] Flytta { $n } konversationer till papperskorgen?
    }
list-group-ask-starred =
    { $n ->
        [one] { $n } av dem är stjärnmärkt.
       *[other] { $n } av dem är stjärnmärkta.
    }
list-group-ask-older = Äldre konversationer med den här avsändaren blir kvar.
list-row-invite-a11y = Inbjudan
list-row-attachments-a11y = Bilagor
list-row-note-a11y = Anteckning: { $note }
list-loading-a11y = Läser in e-post
list-loading-more-a11y = Läser in fler konversationer

list-duplicate-also-in = Även i { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Alla filer
files-kind-image = Bilder
files-kind-pdf = PDF:er
files-kind-document = Dokument
files-kind-sheet = Kalkylark
files-kind-slides = Presentationer
files-kind-video = Videor
files-kind-audio = Ljud
files-kind-archive = ZIP-filer
files-kind-invite = Inbjudningar
files-kind-code = Kod
files-kind-other = Andra filer
files-anyone = Alla
files-you = Jag
files-find = Hitta en fil
files-kinds-a11y = Filtyp
files-senders-a11y = Skickat av
files-since = Filer sedan { $date }
files-everything = Alla filer
files-kept = Filer från varje kontos sparade e-post
files-keep-more = Spara äldre e-post
files-downloading = Äldre e-post hämtas fortfarande.
files-empty = Inga filer än
files-empty-line = Filer du har skickat och tagit emot.
files-empty-match = Inga filer matchar
files-show-all = Visa alla filer
files-save-all = Spara alla
files-clear = Rensa
files-picked = { $n ->
    [one] 1 fil vald
   *[other] { $n } filer valda
}
files-saved = { $n ->
    [one] Sparade 1 fil i { $folder }.
   *[other] Sparade { $n } filer i { $folder }.
}
