# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Alle { $n } geselecteerd
# Some threads are picked; { $n } is how many.
list-selected = { $n } geselecteerd
list-select-all = Selecteer alles
list-clear-selection = Wis selectie
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Het eerste { $count } gesprek geselecteerd.
       *[other] De eerste { $count } gesprekken geselecteerd.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } gesprek geselecteerd
       *[other] { $n } gesprekken geselecteerd
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Markeer als klaar
list-move-to-inbox = Verplaats naar inbox
list-read-or-unread = Gelezen of ongelezen
list-star = Ster
list-label = Label
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Ontvangen
list-move-to = Verplaats naar
list-snooze = Stel uit
list-spam = Spam
list-trash = Prullenmand
list-select = Selecteer
list-deselect = Deselecteer
list-saving-to-drafts = Bewaren in Concepten
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Lokaal bewaard, wacht op synchronisatie
list-scheduled-to-send = Gepland om te versturen
list-remind-if-no-reply = Herinner me bij geen antwoord binnen 3 dagen

## Pull to refresh

list-pull-to-refresh = Trek om te vernieuwen
list-release-to-refresh = Laat los om te vernieuwen
list-checking-for-mail = E-mail ophalen…
# Shown when a refresh has finished.
list-pull-done = Klaar

## The list's header

# Filter: every thread.
list-filter-all = Alles
# Filter: unread threads only.
list-filter-unread = Ongelezen
list-filter-needs-reply = Wacht op antwoord
list-compose = Opstellen
list-new-message = Nieuw bericht

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Niets ongelezen in { $mailbox }
list-empty-unread-line = Wat je gelezen hebt, staat er nog.
list-empty-search-title = Geen resultaten
# { $query } is what was searched for.
list-empty-search-line = Niets komt overeen met “{ $query }”.
list-search-for = Resultaten voor “{ $query }”
list-create-filter = Filter maken
list-search-count =
    { $n ->
        [one] { $count } resultaat
       *[other] { $count } resultaten
    }
list-search-about =
    { $n ->
        [one] Ongeveer { $count } resultaat
       *[other] Ongeveer { $count } resultaten
    }
list-empty-unlisted-title = Nog niet alles is er
list-empty-unlisted-line = De rest kon niet worden gecontroleerd. Laad opnieuw om het nog eens te proberen.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Niets in { $mailbox }
list-empty-snoozed-line = Druk op H bij een gesprek om het tot later weg te leggen.
new-senders-show-all = Alles tonen ({ $n })
list-empty-screener-title = Er wacht niemand
list-empty-screener-line = E-mail van mensen die je niet kent wacht hier op je antwoord.
list-empty-scheduled-line = Berichten die je later verstuurt, wachten hier tot ze weg zijn.
list-empty-reminders-line = Druk op H en kies “Herinner me bij geen antwoord” om te horen wanneer niemand antwoordt.
list-empty-line = Gesprekken verschijnen hier.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Niets ongelezen.
        [one] { $count } ongelezen gesprek.
       *[other] { $count } ongelezen gesprekken.
    }
list-idle-drafts-line = Berichten waaraan je begonnen bent, wachten hier tot je ze verstuurt.
# Beside the J and K keys: they move through the list.
list-idle-move = Navigeren
# Beside the Return key: it opens the conversation.
list-idle-open = Openen

## Inbox Zero

list-inbox-zero = Inbox zero.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Druk op
list-undo-after = om te herstellen
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Gepland
list-mailbox-trash = Prullenmand
list-mailbox-spam = Spam
list-mailbox-inbox = Inbox
list-mailbox-drafts = Concepten
list-mailbox-sent = Verstuurd
list-mailbox-done = Klaar

## The list's sections

list-section-senders = NIEUWE AFZENDERS
list-section-starred = MET STER
list-section-rest = AL HET ANDERE

## Dragging threads

list-drag-other-account = Die gesprekken horen bij een ander account, en dit account kan ze niet opnemen.
list-drag-already-in-inbox = Staat al in de inbox.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Ik

## Screen readers

list-filters-a11y = Filter
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Ongelezen
list-row-starred-a11y = Met ster
list-row-draft = Concept
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } en { $n } ander
       *[other] { $sender } en { $n } anderen
    }
list-row-snoozed-a11y = Uitgesteld tot { $when }
list-row-reminder-a11y = Komt { $when } terug als niemand antwoordt
list-row-messages-a11y =
    { $n ->
        [one] { $n } bericht
       *[other] { $n } berichten
    }
list-row-group-a11y = Groep
list-group-count-more-a11y = { $n } of meer
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Terug naar Inbox
list-group-done-title =
    { $n ->
        [one] { $n } gesprek als klaar markeren?
       *[other] { $n } gesprekken als klaar markeren?
    }
list-group-trash-title =
    { $n ->
        [one] { $n } gesprek naar de prullenmand verplaatsen?
       *[other] { $n } gesprekken naar de prullenmand verplaatsen?
    }
list-group-ask-starred =
    { $n ->
        [one] { $n } daarvan heeft een ster.
       *[other] { $n } daarvan hebben een ster.
    }
list-group-ask-older = Oudere gesprekken met deze afzender blijven staan.
list-row-invite-a11y = Uitnodiging
list-row-attachments-a11y = Bijlagen
list-row-note-a11y = Notitie: { $note }
list-loading-a11y = E-mail laden
list-loading-more-a11y = Meer gesprekken laden

list-duplicate-also-in = Ook in { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Alle bestanden
files-kind-image = Afbeeldingen
files-kind-pdf = Pdf’s
files-kind-document = Documenten
files-kind-sheet = Spreadsheets
files-kind-slides = Presentaties
files-kind-video = Video’s
files-kind-audio = Audio
files-kind-archive = Zipbestanden
files-kind-invite = Uitnodigingen
files-kind-code = Code
files-kind-other = Andere bestanden
files-anyone = Iedereen
files-you = Ik
files-find = Zoek een bestand
files-kinds-a11y = Bestandstype
files-senders-a11y = Gestuurd door
files-since = Bestanden sinds { $date }
files-everything = Alle bestanden
files-kept = Bestanden uit de bewaarde e-mail van elk account
files-keep-more = Oudere e-mail bewaren
files-downloading = Oudere e-mail wordt nog gedownload.
files-empty = Nog geen bestanden
files-empty-line = Bestanden die je hebt verstuurd en ontvangen.
files-empty-match = Geen bestanden gevonden
files-show-all = Alle bestanden tonen
files-save-all = Alles bewaren
files-clear = Wissen
files-picked = { $n ->
    [one] 1 bestand gekozen
   *[other] { $n } bestanden gekozen
}
files-saved = { $n ->
    [one] 1 bestand bewaard in { $folder }.
   *[other] { $n } bestanden bewaard in { $folder }.
}
