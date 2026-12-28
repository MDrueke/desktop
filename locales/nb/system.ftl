# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Denne versjonen oppdaterer seg ikke selv.
system-update-not-here-notice = Denne versjonen oppdaterer seg ikke selv. Last ned Nimbra fra nimbra.me for å få oppdateringer.
system-update-checking = Ser etter oppdateringer…
# Linux: while the system installs the newer version.
system-update-installing = Oppdaterer…
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version } er klar.
system-update-available = Nimbra { $version } er tilgjengelig.
system-update-current = Nimbra er oppdatert.
system-update-check-failed = Kunne ikke se etter oppdateringer.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Kunne ikke se etter oppdateringer: { $error }.
system-update-install-failed = Kunne ikke oppdatere.
system-update-install-failed-notice = Kunne ikke oppdatere Nimbra: { $error }.
# The update's card.
system-update-card-checking = Ser etter oppdateringer…
system-update-card-current = Allerede oppdatert
system-update-card-ready = Nimbra { $version } er klar. Start på nytt for å oppdatere.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = versjonen til oppdateringen er ikke en gyldig versjon
system-update-error-not-ours = oppdateringen er ikke fra Nimbras utgivelser
system-update-error-no-checksum = oppdateringen har ingen gyldig kontrollsum
system-update-error-not-here = denne versjonen oppdaterer seg ikke selv
system-update-error-not-bundle = kjører ikke fra Nimbra.app
system-update-error-asking = ved forespørsel om nyeste versjon
system-update-error-reading = ved lesing av nyeste versjon
system-update-error-no-folder = ingen mappe
system-update-error-folder = Nimbra kan ikke oppdatere seg selv i { $folder }
system-update-error-no-home = ingen hjemmemappe
system-update-error-making-folder = ved oppretting av oppdateringsmappen
system-update-error-too-large = oppdateringen er for stor
system-update-error-damaged = oppdateringen er skadet (kontrollsummen stemmer ikke)
system-update-error-not-signed = oppdateringen er ikke signert av Nimbra
system-update-error-not-notarized = oppdateringen er ikke notarisert
system-update-error-wrong-version = oppdateringen er ikke versjon { $version }
system-update-error-quarantine = ved fjerning av karantene for oppdateringen
system-update-error-system-installs = dette systemet installerer oppdateringer selv
system-update-error-downloading = ved nedlasting av oppdateringen
system-update-error-saving = ved lagring av oppdateringen
system-update-error-not-deb = bare Nimbra fra .deb-pakken kan installere oppdateringer
system-update-error-reaching-system = ved kontakt med systemet
system-update-error-not-in-source = Nimbra { $version } er ikke i pakkekilden ennå. Prøv igjen om noen minutter
system-update-error-not-installed = systemet installerte ikke Nimbra { $version }
system-update-error-no-packagekit = PackageKit er ikke tilgjengelig ({ $error }). Oppdater Nimbra fra Programvareoppdatering
system-update-error-asking-packagekit = ved forespørsel til PackageKit
system-update-error-listening-packagekit = ved lytting til PackageKit
system-update-error-asking-packagekit-to = ved forespørsel til PackageKit om { $method }
system-update-error-reading-packagekit = ved lesing fra PackageKit
system-update-error-unfinished = systemet fullførte ikke oppdateringen
system-update-error-packagekit-stopped = PackageKit stoppet før oppdateringen var ferdig
system-update-error-reaching-packagekit = ved kontakt med PackageKit

# A mailto: link opened from another app.
system-mailto-invalid = Denne e-postlenken er ikke gyldig.
system-mailto-busy = Fullfør eller lukk meldingen du skriver, og åpne så lenken igjen.
system-link-not-found = Nimbra fant ikke den e-posten i kontoene dine.
system-link-not-understood = Nimbra kan ikke åpne den lenken.
system-eml-unreadable = Nimbra kan ikke åpne { $name }: det er ikke en e-post Nimbra kan lese.
system-eml-too-big = { $name } er for stor til å åpnes som en e-post.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Åpne
system-notification-archive = Arkiver
system-notification-mark-read = Marker som lest
system-notification-trash = Slett
system-notification-mark-read-failed = Kunne ikke markere meldingen som lest.
system-notification-archive-failed = Kunne ikke arkivere meldingen.
system-notification-trash-failed = Kunne ikke slette meldingen.
system-notification-code-copied = Bekreftelseskoden er kopiert
system-notification-code-failed = Kunne ikke kopiere koden.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Nimbra kan ikke beholde den usendte e-posten din: den kan ikke lese nøkkelen sin i nøkkelringen. Avslutt igjen for å avslutte og miste den.
        [windows] Nimbra kan ikke beholde den usendte e-posten din: den kan ikke lese nøkkelen sin i Legitimasjonsbehandling. Avslutt igjen for å avslutte og miste den.
       *[linux] Nimbra kan ikke beholde den usendte e-posten din: den kan ikke lese nøkkelen sin i nøkkelringen. Avslutt igjen for å avslutte og miste den.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Åpne ved pålogging fungerer fra Nimbra.app.
system-login-item-needs-macos-13 = Åpne ved pålogging krever macOS 13 eller nyere.
system-login-item-unavailable = Åpne ved pålogging er ikke tilgjengelig.
system-login-item-refused-macos = macOS lot ikke Nimbra åpnes ved pålogging. Sjekk Systeminnstillinger › Generelt › Påloggingsobjekter.
system-login-item-off-failed = Kunne ikke slå av åpning ved pålogging.
system-login-item-macos-only = Åpne ved pålogging er foreløpig bare tilgjengelig på macOS.
# Linux.
system-login-item-no-settings-folder = Fant ikke innstillingsmappen din.
system-login-item-no-program = Fant ikke programfilen til Nimbra.
system-login-item-save-failed = Kunne ikke lagre påloggingsobjektet.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Nimbra er ikke installert for dette skrivebordet.
system-mail-app-failed = Kunne ikke gjøre Nimbra til standard e-postprogram.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = { $n } uleste

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Nimbra er fri programvare under GNU General Public License v3.0 eller nyere, UTEN NOEN SOM HELST GARANTI. Kildekoden finner du via lenken nedenfor. Den er bygget på GPUI og andre bibliotek med åpen kildekode, hvert under sin egen lisens.
system-about-source-code = Kildekode
system-about-license = Lisens
system-about-changelog = Endringslogg

# A mailbox that took more than a minute to load.
system-checking-too-slow = E-posttjeneren brukte for lang tid på å svare. Last inn på nytt for å prøve igjen.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Åpne Nimbra
tray-check = Se etter e-post
tray-quit = Avslutt Nimbra
tray-still-running = Nimbra kjører fortsatt
tray-still-running-detail = Nimbra ser etter e-post og varsler deg. Åpne Nimbra igjen for å få vinduet tilbake, eller trykk { -mod }Q i det for å avslutte.
