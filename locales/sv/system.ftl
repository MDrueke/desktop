# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Den här versionen uppdaterar inte sig själv.
system-update-not-here-notice = Den här versionen uppdaterar inte sig själv. Hämta Nimbra från nimbra.me för att få uppdateringar.
system-update-checking = Söker efter uppdateringar…
# Linux: while the system installs the newer version.
system-update-installing = Uppdaterar…
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version } är klar.
system-update-available = Nimbra { $version } är tillgänglig.
system-update-current = Nimbra är uppdaterad.
system-update-check-failed = Det gick inte att söka efter uppdateringar.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Det gick inte att söka efter uppdateringar: { $error }.
system-update-install-failed = Det gick inte att uppdatera.
system-update-install-failed-notice = Det gick inte att uppdatera Nimbra: { $error }.
# The update's card.
system-update-card-checking = Söker efter uppdateringar…
system-update-card-current = Redan uppdaterad
system-update-card-ready = Nimbra { $version } är klar. Starta om för att uppdatera.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = uppdateringens version är inte ett versionsnummer
system-update-error-not-ours = uppdateringen kommer inte från Nimbras utgåvor
system-update-error-no-checksum = uppdateringen saknar giltig kontrollsumma
system-update-error-not-here = den här versionen uppdaterar inte sig själv
system-update-error-not-bundle = körs inte från Nimbra.app
system-update-error-asking = vid frågan om den senaste versionen
system-update-error-reading = vid läsning av den senaste versionen
system-update-error-no-folder = ingen mapp
system-update-error-folder = Nimbra kan inte uppdatera sig själv i { $folder }
system-update-error-no-home = ingen hemmapp
system-update-error-making-folder = när uppdateringsmappen skulle skapas
system-update-error-too-large = uppdateringen är för stor
system-update-error-damaged = uppdateringen är skadad (kontrollsumman stämmer inte)
system-update-error-not-signed = uppdateringen är inte signerad av Nimbra
system-update-error-not-notarized = uppdateringen är inte notariserad
system-update-error-wrong-version = uppdateringen är inte version { $version }
system-update-error-quarantine = när uppdateringens karantän skulle tas bort
system-update-error-system-installs = det här systemet installerar uppdateringar självt
system-update-error-downloading = vid hämtning av uppdateringen
system-update-error-saving = när uppdateringen skulle sparas
system-update-error-not-deb = bara Nimbra från .deb-paketet kan installera uppdateringar
system-update-error-reaching-system = när systemet skulle nås
system-update-error-not-in-source = Nimbra { $version } finns inte i paketkällan än. Försök igen om några minuter
system-update-error-not-installed = systemet installerade inte Nimbra { $version }
system-update-error-no-packagekit = PackageKit är inte tillgängligt ({ $error }). Uppdatera Nimbra via Programuppdateraren
system-update-error-asking-packagekit = vid frågan till PackageKit
system-update-error-listening-packagekit = vid lyssning på PackageKit
system-update-error-asking-packagekit-to = när PackageKit ombads att { $method }
system-update-error-reading-packagekit = vid läsning från PackageKit
system-update-error-unfinished = systemet slutförde inte uppdateringen
system-update-error-packagekit-stopped = PackageKit stannade innan uppdateringen var klar
system-update-error-reaching-packagekit = när PackageKit skulle nås

# A mailto: link opened from another app.
system-mailto-invalid = E-postlänken är inte giltig.
system-mailto-busy = Avsluta eller stäng meddelandet du skriver och öppna sedan länken igen.
system-link-not-found = Nimbra hittade inte det mejlet i dina konton.
system-link-not-understood = Nimbra kan inte öppna den länken.
system-eml-unreadable = Nimbra kan inte öppna { $name }: det är inte ett mejl som Nimbra kan läsa.
system-eml-too-big = { $name } är för stor för att öppnas som ett mejl.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Öppna
system-notification-archive = Arkivera
system-notification-mark-read = Markera som läst
system-notification-trash = Radera
system-notification-mark-read-failed = Det gick inte att markera meddelandet som läst.
system-notification-archive-failed = Det gick inte att arkivera meddelandet.
system-notification-trash-failed = Det gick inte att radera meddelandet.
system-notification-code-copied = Verifieringskoden har kopierats
system-notification-code-failed = Det gick inte att kopiera koden.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Nimbra kan inte spara din oskickade e-post: appen kan inte läsa nyckeln i nyckelringen. Avsluta igen för att avsluta och förlora den.
        [windows] Nimbra kan inte spara din oskickade e-post: appen kan inte läsa nyckeln i Autentiseringshanteraren. Avsluta igen för att avsluta och förlora den.
       *[linux] Nimbra kan inte spara din oskickade e-post: appen kan inte läsa nyckeln i nyckelringen. Avsluta igen för att avsluta och förlora den.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Öppna vid inloggning fungerar från Nimbra.app.
system-login-item-needs-macos-13 = Öppna vid inloggning kräver macOS 13 eller senare.
system-login-item-unavailable = Öppna vid inloggning är inte tillgängligt.
system-login-item-refused-macos = macOS tillät inte att Nimbra öppnas vid inloggning. Kontrollera Systeminställningar › Allmänt › Inloggningsobjekt.
system-login-item-off-failed = Det gick inte att stänga av öppning vid inloggning.
system-login-item-macos-only = Öppna vid inloggning finns bara på macOS just nu.
# Linux.
system-login-item-no-settings-folder = Det gick inte att hitta din inställningsmapp.
system-login-item-no-program = Det gick inte att hitta Nimbras programfil.
system-login-item-save-failed = Det gick inte att spara inloggningsobjektet.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Nimbra är inte installerat för det här skrivbordet.
system-mail-app-failed = Det gick inte att göra Nimbra till standardapp för e-post.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = { $n } olästa

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Nimbra är fri programvara under GNU General Public License v3.0 eller senare, UTAN NÅGRA SOM HELST GARANTIER. Källkoden finns via länken nedan. Den bygger på GPUI och andra bibliotek med öppen källkod, vart och ett under sin egen licens.
system-about-source-code = Källkod
system-about-license = Licens
system-about-changelog = Ändringslogg

# A mailbox that took more than a minute to load.
system-checking-too-slow = E-postservern tog för lång tid på sig att svara. Läs in igen för att försöka på nytt.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Öppna Nimbra
tray-check = Hämta ny post
tray-quit = Avsluta Nimbra
tray-still-running = Nimbra körs fortfarande
tray-still-running-detail = Nimbra hämtar ny post och meddelar dig. Öppna Nimbra igen för att få tillbaka fönstret, eller tryck på { -mod }Q i det för att avsluta.
