# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Diese Version aktualisiert sich nicht selbst.
system-update-not-here-notice = Diese Version aktualisiert sich nicht selbst. Lade Nimbra für Updates von nimbra.me.
system-update-checking = Suche nach Updates …
# Linux: while the system installs the newer version.
system-update-installing = Wird aktualisiert …
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version } ist bereit.
system-update-available = Nimbra { $version } ist verfügbar.
system-update-current = Nimbra ist auf dem neuesten Stand.
system-update-check-failed = Suche nach Updates fehlgeschlagen.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Suche nach Updates fehlgeschlagen: { $error }.
system-update-install-failed = Aktualisierung fehlgeschlagen.
system-update-install-failed-notice = Nimbra konnte nicht aktualisiert werden: { $error }.
# The update's card.
system-update-card-checking = Suche nach Updates …
system-update-card-current = Bereits auf dem neuesten Stand
system-update-card-ready = Nimbra { $version } ist bereit. Zum Aktualisieren neu starten.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = Die Version des Updates ist ungültig
system-update-error-not-ours = Das Update stammt nicht aus Nimbras Releases
system-update-error-no-checksum = Das Update hat keine gültige Prüfsumme
system-update-error-not-here = Diese Version aktualisiert sich nicht selbst
system-update-error-not-bundle = Nimbra läuft nicht aus Nimbra.app
system-update-error-asking = Beim Abfragen der neuesten Version
system-update-error-reading = Beim Lesen der neuesten Version
system-update-error-no-folder = Kein Ordner
system-update-error-folder = Nimbra kann sich in { $folder } nicht selbst aktualisieren
system-update-error-no-home = Kein Benutzerordner
system-update-error-making-folder = Beim Anlegen des Update-Ordners
system-update-error-too-large = Das Update ist zu groß
system-update-error-damaged = Das Update ist beschädigt (Prüfsumme stimmt nicht)
system-update-error-not-signed = Das Update ist nicht von Nimbra signiert
system-update-error-not-notarized = Das Update ist nicht notarisiert
system-update-error-wrong-version = Das Update ist nicht Version { $version }
system-update-error-quarantine = Beim Aufheben der Quarantäne des Updates
system-update-error-system-installs = Dieses System installiert Updates selbst
system-update-error-downloading = Beim Laden des Updates
system-update-error-saving = Beim Speichern des Updates
system-update-error-not-deb = Nur das Nimbra aus dem .deb-Paket kann Updates installieren
system-update-error-reaching-system = Das System ist nicht erreichbar
system-update-error-not-in-source = Nimbra { $version } ist noch nicht in der Paketquelle. Versuch es in ein paar Minuten erneut
system-update-error-not-installed = Das System hat Nimbra { $version } nicht installiert
system-update-error-no-packagekit = PackageKit ist nicht verfügbar ({ $error }). Aktualisiere Nimbra über die Softwareaktualisierung
system-update-error-asking-packagekit = Beim Abfragen von PackageKit
system-update-error-listening-packagekit = Beim Warten auf PackageKit
system-update-error-asking-packagekit-to = Beim Auftrag an PackageKit ({ $method })
system-update-error-reading-packagekit = Beim Lesen von PackageKit
system-update-error-unfinished = Das System hat das Update nicht abgeschlossen
system-update-error-packagekit-stopped = PackageKit wurde vor Ende des Updates beendet
system-update-error-reaching-packagekit = PackageKit ist nicht erreichbar

# A mailto: link opened from another app.
system-mailto-invalid = Dieser E-Mail-Link ist ungültig.
system-mailto-busy = Schließ zuerst die Nachricht ab, die du gerade schreibst, und öffne den Link dann erneut.
system-link-not-found = Nimbra hat diese E-Mail in deinen Konten nicht gefunden.
system-link-not-understood = Nimbra kann diesen Link nicht öffnen.
system-eml-unreadable = Nimbra kann { $name } nicht öffnen: Es ist keine E-Mail, die Nimbra lesen kann.
system-eml-too-big = { $name } ist zu groß, um als E-Mail geöffnet zu werden.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Öffnen
system-notification-archive = Archivieren
system-notification-mark-read = Als gelesen markieren
system-notification-trash = Löschen
system-notification-mark-read-failed = Die Nachricht konnte nicht als gelesen markiert werden.
system-notification-archive-failed = Die Nachricht konnte nicht archiviert werden.
system-notification-trash-failed = Die Nachricht konnte nicht gelöscht werden.
system-notification-code-copied = Bestätigungscode kopiert
system-notification-code-failed = Der Code konnte nicht kopiert werden.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Nimbra kann deine ungesendeten E-Mails nicht behalten: Der Schlüssel im Schlüsselbund ist nicht lesbar. Beende erneut, um sie zu verwerfen.
        [windows] Nimbra kann deine ungesendeten E-Mails nicht behalten: Der Schlüssel in der Anmeldeinformationsverwaltung ist nicht lesbar. Beende erneut, um sie zu verwerfen.
       *[linux] Nimbra kann deine ungesendeten E-Mails nicht behalten: Der Schlüssel im Schlüsselbund ist nicht lesbar. Beende erneut, um sie zu verwerfen.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = „Bei Anmeldung öffnen“ funktioniert nur mit Nimbra.app.
system-login-item-needs-macos-13 = „Bei Anmeldung öffnen“ erfordert macOS 13 oder neuer.
system-login-item-unavailable = „Bei Anmeldung öffnen“ ist nicht verfügbar.
system-login-item-refused-macos = macOS hat Nimbra das Öffnen bei der Anmeldung nicht erlaubt. Sieh in Systemeinstellungen › Allgemein › Anmeldeobjekte nach.
system-login-item-off-failed = Öffnen bei der Anmeldung konnte nicht ausgeschaltet werden.
system-login-item-macos-only = „Bei Anmeldung öffnen“ gibt es vorerst nur auf macOS.
# Linux.
system-login-item-no-settings-folder = Dein Einstellungsordner wurde nicht gefunden.
system-login-item-no-program = Nimbras Programmdatei wurde nicht gefunden.
system-login-item-save-failed = Das Anmeldeobjekt konnte nicht gespeichert werden.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Nimbra ist für diesen Desktop nicht installiert.
system-mail-app-failed = Nimbra konnte nicht als Standard-E-Mail-App festgelegt werden.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = { $n } ungelesen

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Nimbra ist freie Software unter der GNU General Public License v3.0 oder neuer, OHNE JEGLICHE GEWÄHRLEISTUNG. Der Quellcode ist unter dem Link unten zu finden. Nimbra basiert auf GPUI und anderen Open-Source-Bibliotheken, jede unter ihrer eigenen Lizenz.
system-about-source-code = Quellcode
system-about-license = Lizenz
system-about-changelog = Änderungsprotokoll

# A mailbox that took more than a minute to load.
system-checking-too-slow = Der Mailserver hat zu lange nicht geantwortet. Neu laden, um es erneut zu versuchen.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Nimbra öffnen
tray-check = Nach neuen E-Mails sehen
tray-quit = Nimbra beenden
tray-still-running = Nimbra läuft weiter
tray-still-running-detail = Nimbra sieht nach neuen E-Mails und benachrichtigt dich. Öffne Nimbra erneut, um das Fenster zurückzuholen, oder drücke darin { -mod }Q, um Nimbra zu beenden.
