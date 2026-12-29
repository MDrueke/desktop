# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Denne udgave opdaterer ikke sig selv.
system-update-not-here-notice = Denne udgave opdaterer ikke sig selv. Hent Nimbra fra nimbra.me for at få opdateringer.
system-update-checking = Søger efter opdateringer…
# Linux: while the system installs the newer version.
system-update-installing = Opdaterer…
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version } er klar.
system-update-available = Nimbra { $version } er tilgængelig.
system-update-current = Nimbra er opdateret.
system-update-check-failed = Kunne ikke søge efter opdateringer.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Kunne ikke søge efter opdateringer: { $error }.
system-update-install-failed = Kunne ikke opdatere.
system-update-install-failed-notice = Kunne ikke opdatere Nimbra: { $error }.
# The update's card.
system-update-card-checking = Søger efter opdateringer…
system-update-card-current = Allerede opdateret
system-update-card-ready = Nimbra { $version } er klar. Genstart for at opdatere.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = opdateringens version er ikke en version
system-update-error-not-ours = opdateringen kommer ikke fra Nimbras udgivelser
system-update-error-no-checksum = opdateringen har ingen gyldig kontrolsum
system-update-error-not-here = denne udgave opdaterer ikke sig selv
system-update-error-not-bundle = kører ikke fra Nimbra.app
system-update-error-asking = ved forespørgsel om den nyeste version
system-update-error-reading = ved læsning af den nyeste version
system-update-error-no-folder = ingen mappe
system-update-error-folder = Nimbra kan ikke opdatere sig selv i { $folder }
system-update-error-no-home = ingen hjemmemappe
system-update-error-making-folder = ved oprettelse af opdateringsmappen
system-update-error-too-large = opdateringen er for stor
system-update-error-damaged = opdateringen er beskadiget (kontrolsummen passer ikke)
system-update-error-not-signed = opdateringen er ikke signeret af Nimbra
system-update-error-not-notarized = opdateringen er ikke notariseret
system-update-error-wrong-version = opdateringen er ikke version { $version }
system-update-error-quarantine = ved fjernelse af opdateringens karantæne
system-update-error-system-installs = dette system installerer selv opdateringer
system-update-error-downloading = ved hentning af opdateringen
system-update-error-saving = ved lagring af opdateringen
system-update-error-not-deb = kun Nimbra fra .deb-pakken kan installere opdateringer
system-update-error-reaching-system = ved kontakt til systemet
system-update-error-not-in-source = Nimbra { $version } er ikke i pakkekilden endnu. Prøv igen om nogle minutter
system-update-error-not-installed = systemet installerede ikke Nimbra { $version }
system-update-error-no-packagekit = PackageKit er ikke tilgængelig ({ $error }). Opdater Nimbra fra Softwareopdatering
system-update-error-asking-packagekit = ved forespørgsel til PackageKit
system-update-error-listening-packagekit = ved lytning til PackageKit
system-update-error-asking-packagekit-to = ved anmodning til PackageKit om { $method }
system-update-error-reading-packagekit = ved læsning fra PackageKit
system-update-error-unfinished = systemet gjorde ikke opdateringen færdig
system-update-error-packagekit-stopped = PackageKit stoppede, før opdateringen var færdig
system-update-error-reaching-packagekit = ved kontakt til PackageKit

# A mailto: link opened from another app.
system-mailto-invalid = Dette e-maillink er ikke gyldigt.
system-mailto-busy = Gør den besked, du skriver, færdig, eller luk den, og åbn så linket igen.
system-link-not-found = Nimbra kunne ikke finde den e-mail i dine konti.
system-link-not-understood = Nimbra kan ikke åbne det link.
system-eml-unreadable = Nimbra kan ikke åbne { $name }: det er ikke en e-mail, Nimbra kan læse.
system-eml-too-big = { $name } er for stor til at blive åbnet som en e-mail.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Åbn
system-notification-archive = Arkiver
system-notification-mark-read = Marker som læst
system-notification-trash = Slet
system-notification-mark-read-failed = Kunne ikke markere beskeden som læst.
system-notification-archive-failed = Kunne ikke arkivere beskeden.
system-notification-trash-failed = Kunne ikke slette beskeden.
system-notification-code-copied = Bekræftelseskoden er kopieret
system-notification-code-failed = Kunne ikke kopiere koden.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Nimbra kan ikke gemme din usendte mail: den kan ikke læse sin nøgle i nøgleringen. Afslut igen for at afslutte og miste den.
        [windows] Nimbra kan ikke gemme din usendte mail: den kan ikke læse sin nøgle i Legitimationsstyring. Afslut igen for at afslutte og miste den.
       *[linux] Nimbra kan ikke gemme din usendte mail: den kan ikke læse sin nøgle i nøgleringen. Afslut igen for at afslutte og miste den.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Åbn ved login virker fra Nimbra.app.
system-login-item-needs-macos-13 = Åbn ved login kræver macOS 13 eller nyere.
system-login-item-unavailable = Åbn ved login er ikke tilgængelig.
system-login-item-refused-macos = macOS tillod ikke Nimbra at åbne ved login. Tjek Systemindstillinger › Generelt › Login-emner.
system-login-item-off-failed = Kunne ikke slå åbning ved login fra.
system-login-item-macos-only = Åbn ved login findes indtil videre kun på macOS.
# Linux.
system-login-item-no-settings-folder = Kunne ikke finde din indstillingsmappe.
system-login-item-no-program = Kunne ikke finde Nimbras programfil.
system-login-item-save-failed = Kunne ikke gemme login-emnet.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Nimbra er ikke installeret til dette skrivebord.
system-mail-app-failed = Kunne ikke gøre Nimbra til standardmailprogram.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = { $n } ulæste

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Nimbra er fri software under GNU General Public License v3.0 eller nyere, UDEN NOGEN FORM FOR GARANTI. Kildekoden findes via linket nedenfor. Den er bygget på GPUI og andre open source-biblioteker, hver under sin egen licens.
system-about-source-code = Kildekode
system-about-license = Licens
system-about-changelog = Ændringslog

# A mailbox that took more than a minute to load.
system-checking-too-slow = Mailserveren var for længe om at svare. Genindlæs for at prøve igen.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Åbn Nimbra
tray-check = Tjek for ny mail
tray-quit = Slut Nimbra
tray-still-running = Nimbra kører stadig
tray-still-running-detail = Nimbra tjekker for ny mail og giver dig besked. Åbn Nimbra igen for at få vinduet tilbage, eller tryk på { -mod }Q i det for at slutte.
