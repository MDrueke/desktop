# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Alle { $n } ausgewählt
# Some threads are picked; { $n } is how many.
list-selected = { $n } ausgewählt
list-select-all = Alle auswählen
list-clear-selection = Auswahl aufheben
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Die erste { $count } Konversation wurde ausgewählt.
       *[other] Die ersten { $count } Konversationen wurden ausgewählt.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } Konversation ausgewählt
       *[other] { $n } Konversationen ausgewählt
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Als erledigt markieren
list-move-to-inbox = In den Posteingang
list-read-or-unread = Gelesen oder ungelesen
list-star = Mit Stern markieren
list-label = Label
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Empfangen
list-move-to = Verschieben nach
list-snooze = Zurückstellen
list-spam = Spam
list-trash = Papierkorb
list-select = Auswählen
list-deselect = Abwählen
list-saving-to-drafts = Wird in Entwürfen gespeichert
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Lokal gespeichert, wartet auf Synchronisierung
list-scheduled-to-send = Zum Senden geplant
list-remind-if-no-reply = Erinnern, wenn nach 3 Tagen keine Antwort kam

## Pull to refresh

list-pull-to-refresh = Zum Aktualisieren ziehen
list-release-to-refresh = Zum Aktualisieren loslassen
list-checking-for-mail = Suche nach E-Mails …
# Shown when a refresh has finished.
list-pull-done = Fertig

## The list's header

# Filter: every thread.
list-filter-all = Alle
# Filter: unread threads only.
list-filter-unread = Ungelesen
list-filter-needs-reply = Antwort offen
list-compose = Verfassen
list-new-message = Neue E-Mail

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Nichts Ungelesenes in { $mailbox }
list-empty-unread-line = Was du gelesen hast, ist noch da.
list-empty-search-title = Keine Ergebnisse
# { $query } is what was searched for.
list-empty-search-line = Nichts passt zu „{ $query }“.
list-search-for = Ergebnisse für „{ $query }“
list-create-filter = Filter erstellen
list-search-count =
    { $n ->
        [one] { $count } Ergebnis
       *[other] { $count } Ergebnisse
    }
list-search-about =
    { $n ->
        [one] Etwa { $count } Ergebnis
       *[other] Etwa { $count } Ergebnisse
    }
list-empty-unlisted-title = Noch nicht alles da
list-empty-unlisted-line = Der Rest konnte nicht abgerufen werden. Neu laden, um es erneut zu versuchen.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Nichts in { $mailbox }
list-empty-snoozed-line = Drück H in einer Konversation, um sie für später zurückzustellen.
new-senders-show-all = Alle anzeigen ({ $n })
list-empty-screener-title = Niemand wartet
list-empty-screener-line = E-Mails von Personen, die du nicht kennst, warten hier auf deine Antwort.
list-empty-scheduled-line = Nachrichten, die du später sendest, warten hier, bis sie rausgehen.
list-empty-reminders-line = Drück H und wähle „Nur ohne Antwort“, um erinnert zu werden, wenn niemand antwortet.
list-empty-line = Konversationen erscheinen hier.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Nichts ungelesen.
        [one] { $count } ungelesene Konversation.
       *[other] { $count } ungelesene Konversationen.
    }
list-idle-drafts-line = Nachrichten, die du angefangen hast, warten hier, bis du sie sendest.
# Beside the J and K keys: they move through the list.
list-idle-move = Navigieren
# Beside the Return key: it opens the conversation.
list-idle-open = Öffnen

## Inbox Zero

list-inbox-zero = Inbox Zero.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Drück
list-undo-after = zum Widerrufen
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Geplant
list-mailbox-trash = Papierkorb
list-mailbox-spam = Spam
list-mailbox-inbox = Posteingang
list-mailbox-drafts = Entwürfe
list-mailbox-sent = Gesendet
list-mailbox-done = Erledigt

## The list's sections

list-section-senders = NEUE ABSENDER
list-section-starred = MARKIERT
list-section-rest = ALLES ANDERE

## Dragging threads

list-drag-other-account = Diese Konversationen gehören zu einem anderen Konto, und dieses kann sie nicht aufnehmen.
list-drag-already-in-inbox = Bereits im Posteingang.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Ich

## Screen readers

list-filters-a11y = Filter
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Ungelesen
list-row-starred-a11y = Markiert
list-row-draft = Entwurf
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } und { $n } weitere
       *[other] { $sender } und { $n } weitere
    }
list-row-snoozed-a11y = Zurückgestellt bis { $when }
list-row-reminder-a11y = Kommt { $when } zurück, wenn niemand antwortet
list-row-messages-a11y =
    { $n ->
        [one] { $n } Nachricht
       *[other] { $n } Nachrichten
    }
list-row-group-a11y = Gruppe
list-group-count-more-a11y = { $n } oder mehr
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Zurück zum Posteingang
list-group-done-title =
    { $n ->
        [one] { $n } Konversation als erledigt markieren?
       *[other] { $n } Konversationen als erledigt markieren?
    }
list-group-trash-title =
    { $n ->
        [one] { $n } Konversation in den Papierkorb legen?
       *[other] { $n } Konversationen in den Papierkorb legen?
    }
list-group-ask-starred =
    { $n ->
        [one] { $n } davon ist mit Stern markiert.
       *[other] { $n } davon sind mit Stern markiert.
    }
list-group-ask-older = Ältere Konversationen mit diesem Absender bleiben.
list-row-invite-a11y = Einladung
list-row-attachments-a11y = Anhänge
list-row-note-a11y = Notiz: { $note }
list-loading-a11y = E-Mails werden geladen
list-loading-more-a11y = Weitere Konversationen werden geladen

list-duplicate-also-in = Auch in { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Alle Dateien
files-kind-image = Bilder
files-kind-pdf = PDFs
files-kind-document = Dokumente
files-kind-sheet = Tabellen
files-kind-slides = Präsentationen
files-kind-video = Videos
files-kind-audio = Audio
files-kind-archive = ZIP-Dateien
files-kind-invite = Kalendereinladungen
files-kind-code = Code
files-kind-other = Andere Dateien
files-anyone = Alle
files-you = Ich
files-find = Datei suchen
files-kinds-a11y = Dateityp
files-senders-a11y = Gesendet von
files-since = Dateien seit { $date }
files-everything = Alle Dateien
files-kept = Dateien aus der behaltenen E-Mail jedes Kontos
files-keep-more = Ältere E-Mails behalten
files-downloading = Ältere E-Mails werden noch geladen.
files-empty = Noch keine Dateien
files-empty-line = Dateien, die du gesendet und empfangen hast.
files-empty-match = Keine passenden Dateien
files-show-all = Alle Dateien zeigen
files-save-all = Alle sichern
files-clear = Aufheben
files-picked = { $n ->
    [one] 1 Datei ausgewählt
   *[other] { $n } Dateien ausgewählt
}
files-saved = { $n ->
    [one] 1 Datei in { $folder } gesichert.
   *[other] { $n } Dateien in { $folder } gesichert.
}
