# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Deze versie werkt zichzelf niet bij.
system-update-not-here-notice = Deze versie werkt zichzelf niet bij. Download Nimbra van nimbra.me voor updates.
system-update-checking = Zoeken naar updates…
# Linux: while the system installs the newer version.
system-update-installing = Bijwerken…
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version } staat klaar.
system-update-available = Nimbra { $version } is beschikbaar.
system-update-current = Nimbra is bijgewerkt.
system-update-check-failed = Kan niet zoeken naar updates.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Kan niet zoeken naar updates: { $error }.
system-update-install-failed = Kan niet bijwerken.
system-update-install-failed-notice = Kan Nimbra niet bijwerken: { $error }.
# The update's card.
system-update-card-checking = Zoeken naar updates…
system-update-card-current = Al bijgewerkt
system-update-card-ready = Nimbra { $version } staat klaar. Herstart om bij te werken.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = de versie van de update is geen geldige versie
system-update-error-not-ours = de update komt niet uit de releases van Nimbra
system-update-error-no-checksum = de update heeft geen geldige controlesom
system-update-error-not-here = deze versie werkt zichzelf niet bij
system-update-error-not-bundle = niet gestart vanuit Nimbra.app
system-update-error-asking = bij het opvragen van de nieuwste versie
system-update-error-reading = bij het lezen van de nieuwste versie
system-update-error-no-folder = geen map
system-update-error-folder = Nimbra kan zichzelf niet bijwerken in { $folder }
system-update-error-no-home = geen thuismap
system-update-error-making-folder = bij het aanmaken van de updatemap
system-update-error-too-large = de update is te groot
system-update-error-damaged = de update is beschadigd (controlesom klopt niet)
system-update-error-not-signed = de update is niet door Nimbra ondertekend
system-update-error-not-notarized = de update is niet notarieel bekrachtigd
system-update-error-wrong-version = de update is niet versie { $version }
system-update-error-quarantine = bij het opheffen van de quarantaine van de update
system-update-error-system-installs = dit systeem installeert updates zelf
system-update-error-downloading = bij het downloaden van de update
system-update-error-saving = bij het bewaren van de update
system-update-error-not-deb = alleen de Nimbra uit het .deb-pakket kan updates installeren
system-update-error-reaching-system = bij het bereiken van het systeem
system-update-error-not-in-source = Nimbra { $version } staat nog niet in de pakketbron. Probeer het over een paar minuten opnieuw
system-update-error-not-installed = het systeem heeft Nimbra { $version } niet geïnstalleerd
system-update-error-no-packagekit = PackageKit is niet beschikbaar ({ $error }). Werk Nimbra bij via Software-updater
system-update-error-asking-packagekit = bij het aanroepen van PackageKit
system-update-error-listening-packagekit = bij het luisteren naar PackageKit
system-update-error-asking-packagekit-to = bij het vragen aan PackageKit om { $method }
system-update-error-reading-packagekit = bij het lezen van PackageKit
system-update-error-unfinished = het systeem heeft de update niet afgerond
system-update-error-packagekit-stopped = PackageKit stopte voordat de update klaar was
system-update-error-reaching-packagekit = bij het bereiken van PackageKit

# A mailto: link opened from another app.
system-mailto-invalid = Deze e-maillink is niet geldig.
system-mailto-busy = Maak het bericht dat je schrijft af of sluit het, en open de link dan opnieuw.
system-link-not-found = Nimbra kon die e-mail niet vinden in je accounts.
system-link-not-understood = Nimbra kan die link niet openen.
system-eml-unreadable = Nimbra kan { $name } niet openen: het is geen e-mail die Nimbra kan lezen.
system-eml-too-big = { $name } is te groot om als e-mail te openen.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Open
system-notification-archive = Archiveer
system-notification-mark-read = Markeer als gelezen
system-notification-trash = Verwijder
system-notification-mark-read-failed = Kan het bericht niet als gelezen markeren.
system-notification-archive-failed = Kan het bericht niet archiveren.
system-notification-trash-failed = Kan het bericht niet verwijderen.
system-notification-code-copied = Verificatiecode gekopieerd
system-notification-code-failed = Kan de code niet kopiëren.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Nimbra kan je onverstuurde e-mail niet bewaren: de sleutel in de sleutelhanger is niet leesbaar. Stop nogmaals om te stoppen en de e-mail kwijt te raken.
        [windows] Nimbra kan je onverstuurde e-mail niet bewaren: de sleutel in Referentiebeheer is niet leesbaar. Stop nogmaals om te stoppen en de e-mail kwijt te raken.
       *[linux] Nimbra kan je onverstuurde e-mail niet bewaren: de sleutel in de sleutelbos is niet leesbaar. Stop nogmaals om te stoppen en de e-mail kwijt te raken.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Openen bij inloggen werkt vanuit Nimbra.app.
system-login-item-needs-macos-13 = Openen bij inloggen vereist macOS 13 of nieuwer.
system-login-item-unavailable = Openen bij inloggen is niet beschikbaar.
system-login-item-refused-macos = macOS stond niet toe dat Nimbra opent bij inloggen. Kijk in Systeeminstellingen › Algemeen › Inlogonderdelen.
system-login-item-off-failed = Kan openen bij inloggen niet uitschakelen.
system-login-item-macos-only = Openen bij inloggen is voorlopig alleen beschikbaar op macOS.
# Linux.
system-login-item-no-settings-folder = Kan je instellingenmap niet vinden.
system-login-item-no-program = Kan het programmabestand van Nimbra niet vinden.
system-login-item-save-failed = Kan het inlogonderdeel niet bewaren.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Nimbra is niet geïnstalleerd voor dit bureaublad.
system-mail-app-failed = Kan Nimbra niet de standaard-mailapp maken.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = { $n } ongelezen

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Nimbra is vrije software onder de GNU General Public License v3.0 of later, ZONDER ENIGE GARANTIE. De broncode staat via de link hieronder. Nimbra is gebouwd op GPUI en andere opensourcebibliotheken, elk onder een eigen licentie.
system-about-source-code = Broncode
system-about-license = Licentie
system-about-changelog = Wijzigingen

# A mailbox that took more than a minute to load.
system-checking-too-slow = De mailserver deed er te lang over om te antwoorden. Laad opnieuw om het nog eens te proberen.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Open Nimbra
tray-check = Haal e-mail op
tray-quit = Stop Nimbra
tray-still-running = Nimbra is nog actief
tray-still-running-detail = Nimbra haalt e-mail op en stuurt je meldingen. Open Nimbra opnieuw om het venster terug te halen, of druk daarin op { -mod }Q om te stoppen.
