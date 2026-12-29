# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Tämä versio ei päivitä itseään.
system-update-not-here-notice = Tämä versio ei päivitä itseään. Lataa Nimbra osoitteesta nimbra.me saadaksesi päivitykset.
system-update-checking = Tarkistetaan päivityksiä…
# Linux: while the system installs the newer version.
system-update-installing = Päivitetään…
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version } on valmis.
system-update-available = Nimbra { $version } on saatavilla.
system-update-current = Nimbra on ajan tasalla.
system-update-check-failed = Päivityksiä ei voitu tarkistaa.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Päivityksiä ei voitu tarkistaa: { $error }.
system-update-install-failed = Päivitys epäonnistui.
system-update-install-failed-notice = Nimbraa ei voitu päivittää: { $error }.
# The update's card.
system-update-card-checking = Tarkistetaan päivityksiä…
system-update-card-current = Jo ajan tasalla
system-update-card-ready = Nimbra { $version } on valmis. Päivitä käynnistämällä uudelleen.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = päivityksen versio ei ole kelvollinen versio
system-update-error-not-ours = päivitys ei ole Nimbran julkaisuista
system-update-error-no-checksum = päivityksellä ei ole kelvollista tarkistussummaa
system-update-error-not-here = tämä versio ei päivitä itseään
system-update-error-not-bundle = ei käynnissä Nimbra.app-paketista
system-update-error-asking = uusinta versiota kysyttäessä
system-update-error-reading = uusinta versiota luettaessa
system-update-error-no-folder = ei kansiota
system-update-error-folder = Nimbra ei voi päivittää itseään kansiossa { $folder }
system-update-error-no-home = ei kotikansiota
system-update-error-making-folder = päivityskansiota luotaessa
system-update-error-too-large = päivitys on liian suuri
system-update-error-damaged = päivitys on vioittunut (tarkistussumma ei täsmää)
system-update-error-not-signed = Nimbra ei ole allekirjoittanut päivitystä
system-update-error-not-notarized = päivitystä ei ole notarisoitu
system-update-error-wrong-version = päivitys ei ole versio { $version }
system-update-error-quarantine = päivityksen karanteenia poistettaessa
system-update-error-system-installs = tämä järjestelmä asentaa päivitykset itse
system-update-error-downloading = päivitystä ladattaessa
system-update-error-saving = päivitystä tallennettaessa
system-update-error-not-deb = vain .deb-paketin Nimbra voi asentaa päivityksiä
system-update-error-reaching-system = järjestelmään yhdistettäessä
system-update-error-not-in-source = Nimbra { $version } ei ole vielä pakettilähteessä. Yritä muutaman minuutin päästä uudelleen
system-update-error-not-installed = järjestelmä ei asentanut versiota Nimbra { $version }
system-update-error-no-packagekit = PackageKit ei ole käytettävissä ({ $error }). Päivitä Nimbra Ohjelmistopäivitysten kautta
system-update-error-asking-packagekit = PackageKitilta kysyttäessä
system-update-error-listening-packagekit = PackageKitia kuunneltaessa
system-update-error-asking-packagekit-to = PackageKitia pyydettäessä: { $method }
system-update-error-reading-packagekit = PackageKitia luettaessa
system-update-error-unfinished = järjestelmä ei saanut päivitystä valmiiksi
system-update-error-packagekit-stopped = PackageKit pysähtyi ennen kuin päivitys valmistui
system-update-error-reaching-packagekit = PackageKitiin yhdistettäessä

# A mailto: link opened from another app.
system-mailto-invalid = Tämä sähköpostilinkki ei ole kelvollinen.
system-mailto-busy = Viimeistele tai sulje kirjoittamasi viesti ja avaa linkki sitten uudelleen.
system-link-not-found = Nimbra ei löytänyt sitä sähköpostia tileiltäsi.
system-link-not-understood = Nimbra ei voi avata sitä linkkiä.
system-eml-unreadable = Nimbra ei voi avata tiedostoa { $name }: se ei ole sähköposti, jota Nimbra osaa lukea.
system-eml-too-big = { $name } on liian suuri avattavaksi sähköpostina.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Avaa
system-notification-archive = Arkistoi
system-notification-mark-read = Merkitse luetuksi
system-notification-trash = Poista
system-notification-mark-read-failed = Viestiä ei voitu merkitä luetuksi.
system-notification-archive-failed = Viestiä ei voitu arkistoida.
system-notification-trash-failed = Viestiä ei voitu poistaa.
system-notification-code-copied = Vahvistuskoodi kopioitu
system-notification-code-failed = Koodia ei voitu kopioida.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Nimbra ei voi säilyttää lähettämättömiä viestejäsi, koska se ei voi lukea avaintaan Avainnipusta. Lopeta uudelleen, niin lopetat ja ne katoavat.
        [windows] Nimbra ei voi säilyttää lähettämättömiä viestejäsi, koska se ei voi lukea avaintaan Tunnistetietojen hallinnasta. Lopeta uudelleen, niin lopetat ja ne katoavat.
       *[linux] Nimbra ei voi säilyttää lähettämättömiä viestejäsi, koska se ei voi lukea avaintaan avainnipusta. Lopeta uudelleen, niin lopetat ja ne katoavat.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Avaaminen sisäänkirjautuessa toimii Nimbra.app-paketista.
system-login-item-needs-macos-13 = Avaaminen sisäänkirjautuessa vaatii macOS 13:n tai uudemman.
system-login-item-unavailable = Avaaminen sisäänkirjautuessa ei ole käytettävissä.
system-login-item-refused-macos = macOS ei sallinut Nimbran avautua sisäänkirjautuessa. Tarkista Järjestelmäasetukset › Yleiset › Sisäänkirjautumisen kohteet.
system-login-item-off-failed = Avaamista sisäänkirjautuessa ei voitu laittaa pois päältä.
system-login-item-macos-only = Avaaminen sisäänkirjautuessa on toistaiseksi käytettävissä vain macOS:ssä.
# Linux.
system-login-item-no-settings-folder = Asetuskansiotasi ei löytynyt.
system-login-item-no-program = Nimbran ohjelmatiedostoa ei löytynyt.
system-login-item-save-failed = Sisäänkirjautumisen kohdetta ei voitu tallentaa.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Nimbraa ei ole asennettu tälle työpöydälle.
system-mail-app-failed = Nimbraa ei voitu asettaa oletussähköpostisovellukseksi.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = { $n } lukematonta

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Nimbra on vapaa ohjelmisto, jonka lisenssi on GNU General Public License v3.0 tai uudempi, EHDOTTOMASTI ILMAN TAKUUTA. Sen lähdekoodi löytyy alla olevasta linkistä. Se on rakennettu GPUI:n ja muiden avoimen lähdekoodin kirjastojen varaan, joilla kullakin on oma lisenssinsä.
system-about-source-code = Lähdekoodi
system-about-license = Lisenssi
system-about-changelog = Muutosloki

# A mailbox that took more than a minute to load.
system-checking-too-slow = Sähköpostipalvelimen vastaus kesti liian kauan. Lataa uudelleen yrittääksesi taas.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Avaa Nimbra
tray-check = Tarkista uudet viestit
tray-quit = Lopeta Nimbra
tray-still-running = Nimbra on yhä käynnissä
tray-still-running-detail = Se tarkistaa uudet viestit ja ilmoittaa sinulle. Tuo ikkuna takaisin avaamalla Nimbra uudelleen tai lopeta painamalla ikkunassa { -mod }Q.
