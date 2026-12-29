# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Această versiune nu se actualizează singură.
system-update-not-here-notice = Această versiune nu se actualizează singură. Descărcați Nimbra de pe nimbra.me pentru actualizări.
system-update-checking = Se caută actualizări…
# Linux: while the system installs the newer version.
system-update-installing = Se actualizează…
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version } este gata.
system-update-available = Nimbra { $version } este disponibilă.
system-update-current = Nimbra este la zi.
system-update-check-failed = Nu s-au putut căuta actualizări.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Nu s-au putut căuta actualizări: { $error }.
system-update-install-failed = Actualizarea nu a reușit.
system-update-install-failed-notice = Nimbra nu a putut fi actualizată: { $error }.
# The update's card.
system-update-card-checking = Se caută actualizări…
system-update-card-current = Deja la zi
system-update-card-ready = Nimbra { $version } este gata. Reporniți pentru actualizare.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = versiunea actualizării nu este o versiune validă
system-update-error-not-ours = actualizarea nu provine din lansările Nimbra
system-update-error-no-checksum = actualizarea nu are o sumă de control validă
system-update-error-not-here = această versiune nu se actualizează singură
system-update-error-not-bundle = aplicația nu rulează din Nimbra.app
system-update-error-asking = la cererea celei mai noi versiuni
system-update-error-reading = la citirea celei mai noi versiuni
system-update-error-no-folder = niciun dosar
system-update-error-folder = Nimbra nu se poate actualiza singură în { $folder }
system-update-error-no-home = niciun dosar de pornire
system-update-error-making-folder = la crearea dosarului de actualizare
system-update-error-too-large = actualizarea este prea mare
system-update-error-damaged = actualizarea este deteriorată (suma de control nu corespunde)
system-update-error-not-signed = actualizarea nu este semnată de Nimbra
system-update-error-not-notarized = actualizarea nu este notarizată
system-update-error-wrong-version = actualizarea nu este versiunea { $version }
system-update-error-quarantine = la eliminarea carantinei actualizării
system-update-error-system-installs = acest sistem instalează singur actualizările
system-update-error-downloading = la descărcarea actualizării
system-update-error-saving = la salvarea actualizării
system-update-error-not-deb = doar Nimbra instalată din .deb poate instala actualizări
system-update-error-reaching-system = la contactarea sistemului
system-update-error-not-in-source = Nimbra { $version } nu este încă în sursa de pachete. Încercați din nou peste câteva minute
system-update-error-not-installed = sistemul nu a instalat Nimbra { $version }
system-update-error-no-packagekit = PackageKit nu este disponibil ({ $error }). Actualizați Nimbra din Software Updater
system-update-error-asking-packagekit = la interogarea PackageKit
system-update-error-listening-packagekit = la ascultarea PackageKit
system-update-error-asking-packagekit-to = la cererea către PackageKit: { $method }
system-update-error-reading-packagekit = la citirea PackageKit
system-update-error-unfinished = sistemul nu a terminat actualizarea
system-update-error-packagekit-stopped = PackageKit s-a oprit înainte de terminarea actualizării
system-update-error-reaching-packagekit = la contactarea PackageKit

# A mailto: link opened from another app.
system-mailto-invalid = Acest link de e-mail nu este valid.
system-mailto-busy = Terminați sau închideți mesajul pe care îl scrieți, apoi deschideți din nou linkul.
system-link-not-found = Nimbra nu a găsit acest e-mail în conturile dvs.
system-link-not-understood = Nimbra nu poate deschide acest link.
system-eml-unreadable = Nimbra nu poate deschide { $name }: nu este un e-mail pe care Nimbra îl poate citi.
system-eml-too-big = { $name } este prea mare pentru a fi deschis ca e-mail.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Deschide
system-notification-archive = Arhivează
system-notification-mark-read = Marchează ca citit
system-notification-trash = Șterge
system-notification-mark-read-failed = Mesajul nu a putut fi marcat ca citit.
system-notification-archive-failed = Mesajul nu a putut fi arhivat.
system-notification-trash-failed = Mesajul nu a putut fi șters.
system-notification-code-copied = Codul de verificare a fost copiat
system-notification-code-failed = Codul nu a putut fi copiat.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Nimbra nu poate păstra mesajele netrimise: nu poate citi cheia din portchei. Ieșiți din nou pentru a închide și a le pierde.
        [windows] Nimbra nu poate păstra mesajele netrimise: nu poate citi cheia din Managerul de acreditări. Ieșiți din nou pentru a închide și a le pierde.
       *[linux] Nimbra nu poate păstra mesajele netrimise: nu poate citi cheia din inelul de chei. Ieșiți din nou pentru a închide și a le pierde.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Deschiderea la autentificare funcționează din Nimbra.app.
system-login-item-needs-macos-13 = Deschiderea la autentificare necesită macOS 13 sau o versiune ulterioară.
system-login-item-unavailable = Deschiderea la autentificare nu este disponibilă.
system-login-item-refused-macos = macOS nu a permis deschiderea Nimbra la autentificare. Verificați Configurări sistem › General › Articole de autentificare.
system-login-item-off-failed = Deschiderea la autentificare nu a putut fi dezactivată.
system-login-item-macos-only = Deschiderea la autentificare este disponibilă deocamdată doar pe macOS.
# Linux.
system-login-item-no-settings-folder = Dosarul de setări nu a fost găsit.
system-login-item-no-program = Fișierul programului Nimbra nu a fost găsit.
system-login-item-save-failed = Elementul de pornire nu a putut fi salvat.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Nimbra nu este instalată pentru acest desktop.
system-mail-app-failed = Nimbra nu a putut fi setată ca aplicație de e-mail implicită.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = Necitite: { $n }

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Nimbra este software liber sub licența GNU General Public License v3.0 sau ulterioară, FĂRĂ NICIO GARANȚIE. Codul sursă se află la linkul de mai jos. Este construită pe GPUI și alte biblioteci open-source, fiecare sub propria licență.
system-about-source-code = Cod sursă
system-about-license = Licență
system-about-changelog = Noutăți

# A mailbox that took more than a minute to load.
system-checking-too-slow = Serverul de e-mail a răspuns prea greu. Reîncărcați pentru a încerca din nou.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Deschide Nimbra
tray-check = Verifică mesajele noi
tray-quit = Ieși din Nimbra
tray-still-running = Nimbra este încă pornită
tray-still-running-detail = Verifică mesajele noi și vă anunță. Deschideți din nou Nimbra pentru a readuce fereastra sau apăsați { -mod }Q în ea pentru a ieși.
