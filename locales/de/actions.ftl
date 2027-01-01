# A row's right-click menu in the message list.

actions-menu-mark-read = Als gelesen markieren
actions-menu-mark-unread = Als ungelesen markieren
actions-menu-star = Mit Stern markieren
actions-menu-unstar = Stern entfernen
actions-menu-mark-done = Als erledigt markieren
actions-menu-move-to-inbox = In den Posteingang
actions-menu-move-to-trash = In den Papierkorb
actions-menu-delete-forever = Endgültig löschen
actions-menu-report-spam = Als Spam melden
actions-menu-open-in-gmail = In Gmail öffnen
actions-menu-find-from = E-Mails von { $address }
actions-menu-find-with = Alle E-Mails mit { $address }
actions-menu-find-subject = E-Mails mit diesem Betreff

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = { $service } wird zum ersten Mal geladen …
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Deine E-Mails werden zum ersten Mal geladen …
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } Konversation
       *[other] { $n } Konversationen
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Neu starten
actions-menu-update = Aktualisieren
actions-menu-updating = Aktualisierung auf Nimbra { $version } …
actions-menu-checking = Nimbra { $version } wird geprüft …

# Notices and the Undo pill.
actions-menu-dismiss = Schließen
actions-notice-in-palette-a11y = { $action } gibt es auch in der Befehlspalette, { $key }.
actions-menu-undo = Rückgängig
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Gesendet

# The composer's From menu.
actions-menu-edit-addresses = Adressen bearbeiten …

# The label picker.
actions-menu-search = Suchen
actions-menu-no-matches = Keine Treffer
actions-menu-labels-need-account = Labels brauchen ein verbundenes Konto.
actions-menu-one-account = Wähle Konversationen aus einem Konto.
actions-menu-no-labels = Du hast noch keine Labels.
actions-menu-no-tags = Du hast noch keine Schlagwörter.
actions-menu-create-new = Neu erstellen …

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Posteingang
actions-menu-spam = Spam
actions-menu-nowhere = Noch kein Ziel zum Verschieben.

actions-menu-copy = Kopieren
actions-menu-open-link = Link öffnen
actions-menu-copy-link = Link kopieren
actions-menu-save-image = Bild speichern unter…
actions-menu-copy-image = Bild kopieren
actions-menu-open-image = Bild öffnen
actions-menu-copy-nimbra-link = Nimbra-Link kopieren
actions-link-copied = Link kopiert
actions-address-copied = Adresse kopiert

# The composer's signature menu.
actions-menu-no-signature = Keine Signatur
actions-menu-edit-signatures = Signaturen bearbeiten …
actions-menu-reset-signature = Gespeicherte Signatur wiederherstellen
# A signature saved without a name.
actions-menu-untitled-signature = Ohne Titel

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Bearbeiten …
actions-menu-new-folder-inside = Neuer Ordner darin …
actions-menu-delete-folder = Ordner löschen …
actions-menu-new-label-inside = Neues Label darin …
actions-menu-delete-label = Label löschen …
actions-menu-delete-tag = Schlagwort löschen …
actions-menu-move-up = Nach oben
actions-menu-move-down = Nach unten
actions-menu-mute-notifications = Benachrichtigungen stummschalten
actions-menu-unmute-notifications = Benachrichtigungen einschalten

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = In der Seitenleiste zeigen
actions-menu-show-mailbox = { $name } zeigen
actions-menu-show-all-hidden = Alle zeigen
actions-menu-sidebar-settings = Einstellungen der Seitenleiste …
actions-menu-hide-from-sidebar = In der Seitenleiste ausblenden
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Reihenfolge der Posteingangskategorien zurücksetzen
        [labels] Reihenfolge der Labels zurücksetzen
        [folders] Reihenfolge der Ordner zurücksetzen
       *[other] Reihenfolge der Postfächer zurücksetzen
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Spam leeren …
       *[trash] Papierkorb leeren …
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Leseansicht
actions-menu-original = Originalansicht
actions-menu-forward-attachment = Als Anhang weiterleiten
actions-menu-print-conversation = Konversation drucken
actions-menu-print = Drucken
actions-menu-save-all-attachments = Alle Anhänge speichern
actions-menu-avatar-color = Avatarfarbe
actions-menu-always-show-in = Immer anzeigen in…
actions-menu-category-automatic = Automatisch
actions-menu-category-put = { $name } wird immer in { $category } angezeigt
actions-menu-category-put-automatic = { $name } wird wieder automatisch sortiert
actions-menu-filter-like-this = Ähnliche Nachrichten filtern
actions-menu-block-name = { $name } blockieren
actions-menu-unblock-name = { $name } nicht mehr blockieren
actions-menu-delete-message = Diese Nachricht löschen
actions-menu-restore-message = Diese Nachricht wiederherstellen
actions-menu-mark-unread-from-here = Ab hier als ungelesen markieren
actions-menu-translate = Übersetzen
actions-menu-remind-if-no-reply = Erinnern, wenn keine Antwort kommt

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = { $name } wird geleert …
actions-empty-already = { $name } war bereits leer.
actions-emptied =
    { $n ->
        [one] { $n } Nachricht in { $name } endgültig gelöscht.
       *[other] { $n } Nachrichten in { $name } endgültig gelöscht.
    }
# Shown with the error that stopped it.
actions-empty-failed = { $name } wurde nicht geleert
# { $email } is another account's address.
actions-empty-other-account = Um { $name } in { $email } zu leeren, öffne dieses Konto und leere es dort einmal.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Spam
actions-bin-trash = Papierkorb

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] { $n } Konversation endgültig gelöscht.
       *[other] { $n } Konversationen endgültig gelöscht.
    }
# { $email } is another account's address.
actions-delete-other-account = Um in { $email } endgültig zu löschen, öffne dieses Konto und lösche dort einmal.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = { $n } verworfen
actions-removed-many-trash = { $n } in den Papierkorb gelegt
actions-removed-many-inbox = { $n } in den Posteingang verschoben
actions-removed-many-spam = { $n } als Spam gemeldet
actions-removed-many-restored = { $n } wiederhergestellt
actions-removed-many-done = { $n } als erledigt markiert

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Entwurf verworfen
actions-removed-trash = In den Papierkorb gelegt
actions-removed-inbox = In den Posteingang verschoben
actions-removed-spam = Als Spam gemeldet
actions-removed-restored = Wiederhergestellt
actions-removed-done = Als erledigt markiert

# The times offered when snoozing.
actions-snooze-later-today = Später heute
actions-snooze-in-three-hours = In drei Stunden
actions-snooze-tomorrow-morning = Morgen früh
actions-snooze-this-weekend = Dieses Wochenende
actions-snooze-next-week = Nächste Woche
actions-snooze-no-reply-three-days = Erinnern, wenn in 3 Tagen keine Antwort kam
actions-snooze-no-reply-week = Erinnern, wenn in einer Woche keine Antwort kam

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Ich hole sie { $when } zurück, falls niemand antwortet
actions-snoozed-until = Zurückgestellt bis { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] „{ $subject }“ konnte nicht geändert werden und ist wieder in der Liste: { $error }
       *[no] „{ $subject }“ konnte nicht geändert werden: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Noch keine Antwort
actions-woke-back = Wieder da
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Dieses Konto ist gerade nicht verbunden.
actions-not-in-mailbox = Diese Konversation ist nicht mehr im geöffneten Postfach.

# Marking done what may be done already.
actions-marked-done = Als erledigt markiert.
actions-done-already =
    { $n ->
        [one] Diese Konversation ist bereits erledigt.
       *[other] Diese Konversationen sind bereits erledigt.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Keine
actions-swipe-done = Erledigt
actions-swipe-snooze = Zurückstellen
actions-swipe-trash = Papierkorb
actions-swipe-read = Gelesen
actions-swipe-star = Stern

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Eingang
actions-swipe-button-inbox-tip = In den Posteingang
actions-swipe-button-done = Erledigt
actions-swipe-button-done-tip = Als erledigt markieren
actions-swipe-button-snooze = Später
actions-swipe-button-snooze-tip = Zurückstellen
actions-swipe-button-delete = Löschen
actions-swipe-button-delete-tip = Endgültig löschen
actions-swipe-button-trash = Papierkorb
actions-swipe-button-trash-tip = In den Papierkorb
actions-swipe-button-read = Gelesen
actions-swipe-button-read-tip = Als gelesen markieren
actions-swipe-button-unread = Ungelesen
actions-swipe-button-unread-tip = Als ungelesen markieren
actions-swipe-button-star = Stern
actions-swipe-button-star-tip = Mit Stern markieren
actions-swipe-button-unstar = Kein Stern
actions-swipe-button-unstar-tip = Stern entfernen
actions-message-deleted = Nachricht in den Papierkorb verschoben
actions-menu-send-now = Jetzt senden

actions-menu-view-source = Quelltext anzeigen
actions-menu-appearance = Darstellung

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Aktionen für die Konversation
actions-menu-mailbox-a11y = Aktionen für Postfach
actions-menu-account-a11y = Aktionen für Konto
actions-menu-label-a11y = Aktionen für Label
actions-menu-image-a11y = Aktionen für das Bild
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Vorheriger Monat
actions-snooze-next-month-a11y = Nächster Monat
