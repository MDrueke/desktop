# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Erledigt
reading-delete = Löschen
reading-mark-done = Als erledigt markieren
reading-snooze = Zurückstellen
reading-star = Mit Stern markieren
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = Gelesen
reading-word-unread = Ungelesen
reading-word-move = Verschieben
reading-remove-star = Stern entfernen
reading-labels = Labels
reading-tags = Schlagwörter
reading-move-to = Verschieben nach
reading-move-to-trash = In den Papierkorb
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Entwurf verwerfen
reading-more-actions = Weitere Aktionen
reading-back-to-list = Zurück zur Liste
reading-toggle-list = Nachrichtenliste ein- oder ausblenden
reading-edit-draft = Entwurf bearbeiten
reading-edit-draft-tip = Diesen Entwurf im Editor öffnen
reading-previous-thread = Vorherige Konversation
reading-next-thread = Nächste Konversation

# The bar that finds words in the open conversation.
reading-find-placeholder = In dieser Konversation suchen
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } von { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } von { $total }+
reading-find-none = Keine Treffer
reading-find-previous = Vorheriger Treffer
reading-find-next = Nächster Treffer
reading-find-close = Schließen
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = Treffer in eingeklapptem Text zeigen

## A message's header

reading-reply-to-message = Auf diese Nachricht antworten
reading-reply-all-to-message = Allen auf diese Nachricht antworten
reading-forward-message = Diese Nachricht weiterleiten
reading-text-size = Textgröße
reading-message-actions = Weitere Aktionen für diese Nachricht
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Bis { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = an { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = an { $first }, { $second } und { $n } weitere
reading-to-you = an dich
reading-to-undisclosed = an nicht genannte Empfänger
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = mich
# The sender, when it is one of the user's own addresses without a name.
reading-me = Ich

## The details card under a message's header

reading-field-from = Von
reading-field-to = An
reading-field-cc = Kopie
reading-field-reply-to = Antwort an
reading-field-date = Datum
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Von: { $value }
reading-copied-to = An: { $value }
reading-copied-cc = Kopie: { $value }
reading-copied-reply-to = Antwort an: { $value }
reading-copied-date = Datum: { $value }
# A pill beside the user's own address.
reading-you = Du
reading-copied = Kopiert
reading-copy-all = Alles kopieren
reading-copy-address = Adresse kopieren
reading-copy-date = Datum kopieren
reading-code = Bestätigungscode
reading-copy-code = Code kopieren

## Attachments

reading-quick-look = Übersicht
reading-show-in-folder = Im Ordner zeigen
reading-add-to-calendar = Zum Kalender hinzufügen
reading-event-all-day = Ganztägig
reading-event-range = { $start } – { $end }
reading-event-cancelled = Abgesagt
reading-event-join = Beitreten
reading-event-copy-phone = Nummer kopieren
reading-saved = Gespeichert
reading-save-ask = Speichern …
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = In „{ $folder }“ gespeichert
reading-save-to = In „{ $folder }“ speichern
reading-save-all = Alle speichern
reading-save-picked = { $n } speichern
reading-files-dragged = { $n ->
    [one] 1 Datei
   *[other] { $n } Dateien
}
reading-save-all-to = Alle in „{ $folder }“ speichern
reading-drag-not-ready = { $name } wird noch geladen. Zieh die Datei gleich noch einmal heraus.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = DATEI
reading-attachments-need-account = Anhänge brauchen ein verbundenes Konto.
reading-preview-failed = Vorschau der Datei nicht möglich: { $error }
reading-save-failed = Anhang konnte nicht gespeichert werden: { $error }
reading-ask-save-failed = Speicherort konnte nicht abgefragt werden: { $error }
reading-download-failed = Anhang konnte nicht geladen werden: { $error }
reading-image-failed = Bild konnte nicht geladen werden: { $error }
reading-open-not-what-it-says = Dieser Anhang ist nicht das, was sein Name sagt, und wurde deshalb nicht geöffnet.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = „{ $folder }“ gibt es nicht, daher wurde er in „Downloads“ gespeichert.

## The thread

reading-remove-label = Label entfernen
reading-remove-tag = Schlagwort entfernen
reading-in-trash-own-server = Im Papierkorb. Dein Mailserver löscht es eventuell nach einiger Zeit.
reading-in-trash-gmail = Im Papierkorb. Gmail löscht es nach 30 Tagen endgültig.
reading-restore = Wiederherstellen
reading-in-spam = Diese Nachricht ist in Spam. Sei vorsichtig mit ihren Links und Anhängen.
reading-not-spam = Kein Spam
reading-unsubscribe = Abbestellen
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Öffnet { $host } in deinem Browser zum Abbestellen
reading-unsubscribe-opens-page = Öffnet die Seite der Liste in deinem Browser zum Abbestellen
reading-unsubscribe-prepares = Bereitet eine Abmelde-E-Mail vor, die du senden kannst
reading-unsubscribe-invalid = Die Abmeldeadresse dieser Liste ist ungültig.
reading-unsubscribe-busy = Beende oder schließe, was du gerade schreibst, und klicke dann erneut auf „Abbestellen“.
reading-unsubscribe-asks = Bittet { $host }, dich abzumelden, ohne die Seite zu öffnen
reading-unsubscribed = Abbestellt
reading-unsubscribe-sent = { $host } wurde gebeten, dich abzumelden.
reading-unsubscribe-refused = { $host } hat die Anfrage nicht angenommen. Klicke erneut auf „Abbestellen“, um die Seite zu öffnen.
reading-expand-all = Alle aufklappen
reading-collapse-all = Alle zuklappen
# The button on a reply's quoted history.
reading-quoted-show = Gekürzten Inhalt zeigen
reading-quoted-hide = Erweiterten Inhalt ausblenden
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } Nachricht nicht im Papierkorb
       *[other] { $n } Nachrichten nicht im Papierkorb
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } Nachricht nicht in Spam
       *[other] { $n } Nachrichten nicht in Spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } gelöschte Nachricht
       *[other] { $n } gelöschte Nachrichten
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } Nachricht in Spam
       *[other] { $n } Nachrichten in Spam
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } Nachricht im Papierkorb oder in Spam
       *[other] { $n } Nachrichten im Papierkorb oder in Spam
    }
reading-aside-show = Zeigen
reading-message-deleted = Gelöscht
reading-message-in-spam = Im Spam
reading-message-draft = Entwurf
reading-aside-hide = Ausblenden
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } ausgeblendete Nachricht
       *[other] { $n } ausgeblendete Nachrichten
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = von { $names }
reading-senders-two = { $a } und { $b }
reading-senders-three = { $a }, { $b } und { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } und { $n } weitere Person
       *[other] { $a }, { $b } und { $n } weitere
    }

## A message's body

reading-long-message = Diese Nachricht ist lang, daher wird der Rest nicht angezeigt.
reading-show-whole-message = Ganze Nachricht zeigen
reading-images-hidden = Externe Bilder sind ausgeblendet, um deine Privatsphäre zu schützen.
reading-load-images = Bilder laden
reading-images-off = Bilder sind in der Leseansicht ausgeblendet.
reading-show-images = Bilder zeigen
reading-images-shown = Bilder sind in der Leseansicht eingeblendet.
reading-hide-images = Bilder ausblenden
reading-images-always-from = Immer von { $sender }
reading-images-unverified = Nimbra konnte diesen Absender nicht bestätigen.
reading-images-failed = Diese E-Mail hat die Prüfung ihres Absenders nicht bestanden, daher werden ihre Bilder nicht automatisch geladen.
# An image that is not shown, with its description.
reading-image-alt = Bild: { $alt }
reading-no-content = Kein Inhalt
reading-load-failed = Diese Nachricht konnte nicht geladen werden.
reading-message-gone = Diese Nachricht ist nicht mehr auf dem Server.
reading-show-failed = Diese Nachricht konnte nicht angezeigt werden.
reading-try-again = Erneut versuchen
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Kurzfassung
reading-brief-from =
    { $n ->
        [one] aus { $n } Nachricht
       *[other] aus { $n } Nachrichten
    }

## Notices

reading-no-html = Diese Nachricht hat keine HTML-Version zum Anzeigen.
reading-original-unavailable = Die Originalansicht ist auf diesem System nicht verfügbar.
reading-still-loading = Die Nachricht wird noch geladen. Versuche es gleich noch einmal.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Aus Nimbra gedruckt am { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Konversation · { $n } Nachricht
       *[other] Konversation · { $n } Nachrichten
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Nachricht { $place } von { $n }
reading-print-message = Nachricht
reading-print-no-subject = (kein Betreff)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = an { $names }
reading-print-cc = Kopie an { $names }
reading-print-opened-pdf = Dieser Desktop hat keinen Druckdialog, darum wurde ein PDF geöffnet. Drucke es von dort.
reading-print-failed = Die Seiten konnten nicht zum Drucken vorbereitet werden. Versuche es gleich noch einmal.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Diese Nachricht ist zu groß, um sie hier anzuzeigen.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Signiert
reading-smime-signed-encrypted = Signiert und verschlüsselt
reading-smime-unverified = Signatur nicht verifiziert
reading-smime-mismatch = Unterzeichner passt nicht
reading-smime-invalid = Signatur ungültig
reading-smime-encrypted = Verschlüsselt
reading-smime-locked = Nicht entschlüsselbar
reading-smime-trusted-detail = Die Signatur ist gültig und ihr Zertifikat vertrauenswürdig. Die Nachricht wurde seit dem Signieren nicht verändert.
reading-smime-unverified-detail = Die Signatur ist gültig, aber ihr Zertifikat stammt von einer Stelle, der dieser { -device } nicht vertraut.
reading-smime-mismatch-detail = Die Signatur ist gültig, aber ihr Zertifikat gilt für eine andere Adresse als die des Absenders.
reading-smime-invalid-detail = Die Nachricht wurde nach dem Signieren verändert, oder die Signatur ist beschädigt.
reading-smime-encrypted-detail = Diese Nachricht wurde für dich verschlüsselt und auf diesem { -device } entschlüsselt.
reading-smime-locked-detail = Diese Nachricht ist für ein Zertifikat verschlüsselt, das nicht auf diesem { -device } ist. Importiere es in den Einstellungen, um sie zu lesen.
reading-openpgp-unverified = Signiert, Schlüssel nicht verifiziert
reading-openpgp-trusted-detail = Die Signatur ist gültig und du hast diesen OpenPGP-Schlüssel verifiziert. Die Nachricht wurde seit dem Signieren nicht verändert.
reading-openpgp-unverified-detail = Die Signatur ist gültig. Um sicherzugehen, dass der Schlüssel dem Absender gehört, vergleiche den Fingerabdruck mit ihm und markiere den Schlüssel dann in den Einstellungen als verifiziert.
reading-openpgp-mismatch-detail = Die Signatur ist gültig, aber ihr OpenPGP-Schlüssel gilt für eine andere Adresse als die des Absenders.
reading-openpgp-locked-detail = Diese Nachricht ist mit OpenPGP verschlüsselt. Füge deinen OpenPGP-Schlüssel in den Einstellungen hinzu, um sie zu lesen.
reading-openpgp-changed = Der OpenPGP-Schlüssel für { $address } hat sich geändert. Bevor du ihm vertraust, kläre mit der Person, ob der neue Fingerabdruck wirklich ihrer ist.
reading-openpgp-changed-before = Vorher: { $fingerprint }
reading-openpgp-changed-now = Jetzt: { $fingerprint }
reading-openpgp-attached-key = An diese Nachricht ist ein OpenPGP-Schlüssel angehängt. Füge ihn hinzu, um seinem Besitzer verschlüsselt zu schreiben.
reading-openpgp-add-key = Schlüssel hinzufügen
reading-openpgp-key-added = Der OpenPGP-Schlüssel für { $address } wurde hinzugefügt.
reading-openpgp-key-not-added = Dieser Schlüssel konnte nicht hinzugefügt werden.

reading-view-eml = Quelltext anzeigen
reading-source-title = Quelltext der Nachricht
reading-source-tab-full = Ganze Nachricht
reading-source-tab-headers = Header
reading-source-copy-eml = Quelltext kopieren
reading-source-copy-headers = Header kopieren
reading-source-save-eml = Quelltext speichern
reading-source-loading = Quelltext wird geladen…
reading-source-unavailable = Der Quelltext ist für diese Nachricht nicht verfügbar.
reading-source-failed = Quelltext konnte nicht geladen werden: { $error }
reading-source-truncated = Es werden die ersten 256 KB angezeigt, damit die Ansicht flüssig bleibt. Nutze Quelltext kopieren oder Quelltext speichern für die ganze Nachricht.
reading-source-too-large = Diese Nachricht ist größer als 10 MB und wurde nicht in die Zwischenablage kopiert. Nutze stattdessen Quelltext speichern.
reading-source-copied = Quelltext kopiert
reading-source-saved = { $name } gespeichert
notes-add = Notiz hinzufügen
notes-edit = Notiz bearbeiten
notes-placeholder = Schreib dir eine Notiz …
notes-save = Notiz speichern
notes-delete = Notiz löschen
notes-deleted = Notiz gelöscht


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = Später antworten
reply-later-remove = Aus „Später antworten“ entfernen
reply-later-added = { $n ->
    [one] Zu „Später antworten“ hinzugefügt
   *[other] { $n } zu „Später antworten“ hinzugefügt
}
reply-later-removed = { $n ->
    [one] Aus „Später antworten“ entfernt
   *[other] { $n } aus „Später antworten“ entfernt
}
# Over the pile's list.
reply-later-count = { $n ->
    [one] 1 zu beantworten
   *[other] { $n } zu beantworten
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = Der Reihe nach antworten
reply-later-skip = Überspringen
reply-later-stop = Beenden
reply-later-all-answered = Alle beantwortet
reply-later-empty-title = Nichts zu beantworten
reply-later-empty-line = Konversationen, die du in „Später antworten“ ablegst, warten hier.

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = Nachricht von { $sender }, { $when }
reading-message-draft-a11y = Entwurf von { $sender }, { $when }
reading-attachments-a11y = Anhänge
reading-more-files = +{ $n } weitere
reading-more-files-a11y =
    { $n ->
        [one] { $n } weiteren Anhang zeigen
       *[other] { $n } weitere Anhänge zeigen
    }
reading-labels-a11y = Labels

reading-also-in = Auch in { $accounts }

screener-ask = { $name } schreibt dir zum ersten Mal. E-Mails annehmen?
screener-yes = Annehmen
screener-no = Blockieren
screener-yes-tip = Annehmen: E-Mails landen ab jetzt in deinem Posteingang
screener-no-tip = Blockieren: E-Mails landen ab jetzt in „Blockiert“
screener-let-in = { $name } kann dir jetzt schreiben
screener-offline = Du bist offline. Zum Blockieren brauchst du eine Verbindung.
screener-not-saved = Diese Einstellung konnte nicht geändert werden.
scam-careful = Sei vorsichtig mit dieser E-Mail.
scam-title = Diese Nachricht könnte Betrug sein
scam-title-company = Diese Nachricht ist vielleicht nicht von { $company }
scam-look-alike = Die Nachricht kam von { $domain }. Das sieht aus wie { $like }, ist aber eine andere Website.
scam-name-in-domain = Die Nachricht kam von { $domain }. Das enthält den Namen von { $like }, ist aber eine andere Website.
scam-other-ending = Die Nachricht kam von { $domain }, nicht von { $like }.
scam-claims-company = Als Absendername steht „{ $name }“, aber die Nachricht kam von { $domain }.
scam-personal-mailbox = Als Absendername steht „{ $name }“, aber die Nachricht kam von einem privaten Postfach, { $address }.
scam-unreadable-sender = Als Absendername steht „{ $name }“, aber die Adresse ist nicht lesbar.
scam-hosted-page = Ein Link führt zu { $opens }, einem Dienst, bei dem jeder eine Seite anlegen kann.
scam-link-mismatch = Ein Link zeigt { $shown }, öffnet aber { $opens }.
scam-link-look-alike = Ein Link zeigt { $shown }, öffnet aber { $opens }, das nur wie dieselbe Website aussieht.
scam-opens-look-alike = Ein Link öffnet { $opens }, das wie { $like } aussehen soll.
scam-number-link = Ein Link öffnet eine reine Zahlenadresse, { $opens }.
scam-known-name = { $name } schreibt sonst von { $usual }, nicht von { $address }.
scam-failed-checks = Die Nachricht gibt an, von { $domain } zu sein, hat aber die Prüfungen nicht bestanden, die das belegen würden.
scam-address-in-name = Der Absendername zeigt eine fremde E-Mail-Adresse: { $name }.
scam-risky-file = Die Datei { $name } könnte deinem Computer schaden.
scam-replies-elsewhere = Antworten gehen an eine andere Adresse, { $address }.
scam-first-from-domain = Von { $domain } bekommst du sonst keine E-Mails.
scam-nameless = Die Nachricht kam von { $domain }, aber ihre Links führen zu { $opens }, und der Text erwähnt keins von beiden.
scam-hidden-text = Die Nachricht versteckt viel Text, ein Trick, um Spamfilter zu umgehen.
scam-impossible-address = Die Absenderadresse { $address } kann nicht echt sein.
scam-odd-letters = In „{ $text }“ sind unsichtbare oder täuschend ähnliche Buchstaben versteckt.
scam-your-name = Der Absendername zeigt { $name }, also deinen, aber die Nachricht kam von woanders.
scam-mailbox-notice = In der Nachricht geht es um dein Postfach, aber nichts zeigt, dass dein E-Mail-Anbieter sie gesendet hat.
scam-greets-by-address = Du wirst mit deiner E-Mail-Adresse angesprochen, nicht mit deinem Namen.
scam-only-picture = Die Nachricht ist nur ein Bild, und nichts belegt, wer sie gesendet hat.
scam-to-spam = In den Spam verschieben
scam-trust = Absender vertrauen
scam-link-title = Dieser Link führt woandershin
scam-link-detail = Im Text steht { $shown }, der Link öffnet aber { $opens }.
scam-link-stay = Nicht öffnen
scam-link-open = Trotzdem öffnen

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = Verlauf mit { $name }
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = Alle zeigen
reading-person-none = Keine weiteren Konversationen
reading-person-about = Über den Absender
reading-person-count =
    { $n ->
        [one] { $n } weitere Konversation
       *[other] { $n } weitere Konversationen
    }
reading-person-count-over = Mehr als { $n } weitere Konversationen
reading-person-show-in = Immer anzeigen in
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }: { $text }
