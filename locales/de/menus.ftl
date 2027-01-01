# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Über Nimbra
menu-app-check-for-updates = Nach Updates suchen …
menu-app-settings = Einstellungen …
menu-app-hide-nimbra = Nimbra ausblenden
menu-app-hide-others = Andere ausblenden
menu-app-show-all = Alle einblenden
menu-app-quit-nimbra = Nimbra beenden

menu-file = Ablage
menu-file-new-message = Neue E-Mail
menu-file-check-for-mail = Nach neuen E-Mails sehen
menu-file-print-conversation = Konversation drucken …
menu-file-print-this-message = Diese Nachricht drucken …
menu-file-close-window = Fenster schließen

menu-edit = Bearbeiten
menu-edit-cut = Ausschneiden
menu-edit-copy = Kopieren
menu-edit-paste = Einsetzen
menu-edit-select-all = Alles auswählen
menu-edit-find-mail = E-Mails suchen
menu-edit-command-palette = Befehlspalette …

menu-view = Darstellung
menu-view-show-or-hide-sidebar = Seitenleiste ein- oder ausblenden
menu-view-show-or-hide-list = Liste ein- oder ausblenden
menu-view-original-formatting-or-reader = Originalformat oder Leseansicht
menu-view-default-text-size = Standardschriftgröße
menu-view-bigger-text = Größere Schrift
menu-view-smaller-text = Kleinere Schrift
menu-view-actual-size = Originalgröße
menu-view-zoom-in = Vergrößern
menu-view-zoom-out = Verkleinern

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Erscheinungsbild
menu-appearance-system = System
menu-appearance-light = Hell
menu-appearance-dark = Dunkel
menu-appearance-switch-light-and-dark = Hell und Dunkel wechseln

menu-message = E-Mail
menu-message-reply = Antworten
menu-message-reply-all = Allen antworten
menu-message-forward = Weiterleiten
menu-message-forward-as-attachment = Als Anhang weiterleiten
menu-message-mark-done = Als erledigt markieren
menu-message-mark-read-or-unread = Als gelesen oder ungelesen markieren
menu-message-star = Mit Stern markieren
menu-message-snooze = Zurückstellen …
menu-message-move-to = Verschieben nach …
menu-message-move-to-trash = In den Papierkorb
menu-message-report-spam = Als Spam melden
menu-message-undo = Rückgängig

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Fenster
menu-window-minimize = Minimieren
menu-window-close-window = Fenster schließen

menu-window-button-minimize = Minimieren
menu-window-button-maximize = Maximieren
menu-window-button-restore = Wiederherstellen

menu-help = Hilfe
menu-help-report-a-problem = Problem melden …
menu-help-keyboard-shortcuts = Tastaturkurzbefehle
menu-help-release-notes = Versionshinweise
menu-help-diagnostics = Diagnose …

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Neue E-Mail
menu-dock-inbox = Posteingang
menu-dock-starred = Markiert
menu-dock-snoozed = Zurückgestellt
menu-dock-drafts = Entwürfe
menu-dock-sent = Gesendet

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Befehl, Postfach oder Suchbegriffe eingeben
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Ordner oder Label
        [one] Ordner oder Label
       *[other] Ordner oder Label für { $n } Konversationen
    }
palette-move-to = Verschieben nach …
palette-hide-images = Bilder in der Leseansicht ausblenden
palette-show-images = Bilder in der Leseansicht zeigen
palette-snooze = Zurückstellen …
palette-all-inboxes = Alle Posteingänge
# Beside an account's row, dimmed.
palette-account = Konto
# The last row while typing; $words is what was typed.
palette-search-mail = E-Mails nach „{ $words }“ durchsuchen
palette-inbox = Posteingang
palette-spam = Spam
palette-new-folder = Neuer Ordner …
palette-new-label = Neues Label …
# Group headings, shown in capitals.
palette-head-conversation = Diese Konversation
palette-head-commands = Befehle
palette-head-go-to = Gehe zu
palette-head-mail = E-Mails
palette-head-recent = Zuletzt
palette-head-move-to = Verschieben nach
palette-head-everywhere = Überall
# The badge before the field in Move to.
palette-move-to-badge = Verschieben nach
palette-nowhere = Noch kein Ziel zum Verschieben.
palette-no-matches = Keine Treffer
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Verschieben
palette-enter-open = Öffnen
palette-enter-search = Suchen
palette-enter-run = Ausführen
palette-hint-navigate = Navigieren
palette-hint-commands = Befehle
palette-hint-close = Schließen
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = Kurzbefehl ändern
palette-hint-remove = Kurzbefehl entfernen

menu-message-view-source = Quelltext anzeigen
palette-view-source = Quelltext anzeigen
palette-copy-source = Quelltext kopieren

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = Befehlspalette
palette-results-a11y = Ergebnisse
palette-count-a11y =
    { $n ->
        [one] { $n } Treffer
       *[other] { $n } Treffer
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = Wird nach { $folder } in { $account } verschoben…
palette-across-moved = Nach { $folder } in { $account } verschoben. „Rückgängig“ holt nur das Original zurück.
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
        [one] Nach { $folder } in { $account } kopiert. Inzwischen hat sich etwas geändert, deshalb wurde das Original nicht verschoben.
       *[other] Nach { $folder } in { $account } kopiert. { $n } davon haben sich inzwischen geändert, deshalb wurden ihre Originale nicht verschoben.
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = Nach { $folder } in { $account } verschoben. Das Original liegt im Papierkorb.
palette-across-failed = Nicht nach { $account } verschoben, das Original ist unverändert: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = Einige der Nachrichten sind bereits in { $account }.
palette-across-not-connected = { $account } ist nicht verbunden.
palette-across-copy-badge = Kopieren nach
palette-across-copy-placeholder =
    { $n ->
        [0] Ordner in einem anderen Konto für eine Kopie
        [one] Ordner in einem anderen Konto für eine Kopie
       *[other] Ordner in einem anderen Konto für Kopien von { $n } Konversationen
    }
palette-across-enter-copy = Kopieren
palette-across-copying = Wird nach { $folder } in { $account } kopiert…
palette-across-copy-done = Nach { $folder } in { $account } kopiert. Das Original bleibt, wo es ist.
palette-across-copy-failed = Nicht nach { $account } kopiert: { $why }
palette-across-into-placeholder = Ordner in { $account }
palette-across-menu-account = Nach { $account }…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = Diese Konversation hat einen Entwurf, der nicht gesendet wurde. Sende oder verwirf ihn zuerst, oder kopiere die Konversation.
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = Diese Konversation hat keine Nachricht zum Verschieben oder Kopieren.
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
        [one] Eine ist in { $account }, die übrigen bleiben, wie sie waren: { $why }
       *[other] { $n } sind in { $account }, die übrigen bleiben, wie sie waren: { $why }
    }
