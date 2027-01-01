## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } Konversation
       *[other] { $n } Konversationen
    }
quick-nothing = { $name }: nichts zu ändern.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } blieb unverändert: { $why }.
       *[other] { $n } blieben unverändert: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
        [one] { $accounts } hat keinen Ordner „{ $folder }“
       *[other] { $accounts } haben keinen Ordner „{ $folder }“
    }
quick-no-tag =
    { $count ->
        [one] { $accounts } hat kein Label „{ $tag }“
       *[other] { $accounts } haben kein Label „{ $tag }“
    }
quick-not-connected =
    { $count ->
        [one] { $accounts } ist nicht verbunden
       *[other] { $accounts } sind nicht verbunden
    }
quick-not-listed =
    { $count ->
        [one] die Ordner von { $accounts } sind noch nicht bekannt, öffne das Konto einmal
       *[other] die Ordner von { $accounts } sind noch nicht bekannt, öffne jedes Konto einmal
    }
quick-put-away = in Entwürfe, Spam oder Papierkorb
quick-no-reminders = die E-Mails auf diesem { -device } lassen sich nicht öffnen, nichts würde sie zurückbringen
quick-two = { $one } und { $two }
quick-more = { $one }, { $two } und { $n } weitere

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Neu
quick-edit = Bearbeiten
quick-delete = Löschen
quick-delete-question = „{ $name }“ löschen?
quick-title-new = Neue Schnellaktion
quick-title-edit = Schnellaktion bearbeiten
quick-name = Name
quick-name-placeholder = Newsletter
quick-key = Taste
quick-key-detail = Wirkt auf die offene oder die ausgewählten Konversationen.
quick-key-clear = Taste entfernen
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } nutzt jetzt { $names }. Beim Speichern wird die Taste übernommen.
quick-steps = Schritte
quick-step-read = Gelesen oder ungelesen
quick-step-star = Stern
quick-step-add-tags = Labels hinzufügen
quick-step-remove-tags = Labels entfernen
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Erinnern
quick-no-reminder = Keine Erinnerung
quick-remind-detail = Die Konversation verlässt den Posteingang und kommt dann zurück.
quick-sum-snooze = Zurückstellen: { $when }
quick-step-then = Danach
quick-as-is = Unverändert
quick-mark-read = Als gelesen markieren
quick-mark-unread = Als ungelesen markieren
quick-star-on = Stern setzen
quick-star-off = Stern entfernen
quick-choose-tag = Label wählen…
quick-no-tags = Noch keine Labels
quick-all-tags = Keine weiteren Labels
quick-tag-off = „{ $tag }“ aus der Liste nehmen
quick-then-stay = Liegen lassen
quick-then-archive = Archivieren
quick-then-move = Verschieben
quick-folder = Ordner
quick-folder-detail = Wird im Konto jeder Konversation nach dem Namen gesucht.
quick-choose-folder = Ordner wählen…
quick-missing = In keinem Konto vorhanden: { $names }
quick-save = Speichern
quick-needs = Es braucht einen Namen und mindestens einen Schritt.
quick-sum-add = { $tags } hinzufügen
quick-sum-remove = { $tags } entfernen
quick-sum-move = Nach { $folder } verschieben
quick-sheet-more = Mehr in Einstellungen › Kurzbefehle
quick-menu-edit = Schnellaktionen bearbeiten …

quick-step-copy = Zusätzlich kopieren nach
quick-copy-detail = Eine zweite Kopie, egal wohin die Konversation selbst geht.
quick-no-copy = Keine Kopie
quick-sum-copy = Nach { $folder } kopieren
quick-one-folder = bei { $accounts } kann eine E-Mail nur in einem Ordner liegen, eine Kopie würde sie verschieben
quick-step-save = Anhänge speichern in
quick-save-detail = Zuallererst; beim Rückgängigmachen bleiben die Dateien dort.
quick-save-off = Nicht speichern
quick-save-gone = Auf diesem Computer derzeit nicht vorhanden: { $folder }
quick-sum-save = Anhänge in { $folder } speichern
quick-saving = { $name }: Anhänge werden gespeichert …
quick-saved = In { $folder } gespeicherte Dateien: { $n }. Rückgängig lässt sie dort.
quick-saved-before = Die Anhänge sind bereits in { $folder }.
quick-no-files = Keine Anhänge zu speichern.
quick-saved-only = Die Liste hat sich inzwischen geändert, daher wurden die anderen Schritte nicht ausgeführt.
quick-no-save-folder = der Ordner „{ $folder }“ ist nicht erreichbar
quick-not-saved = „{ $file }“ konnte nicht gespeichert werden ({ $error })
quick-not-read = die Anhänge konnten nicht gelesen werden ({ $error })
quick-locked = verschlüsselt und hier nicht zu öffnen
