# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Ez a kiadás nem frissíti magát.
system-update-not-here-notice = Ez a kiadás nem frissíti magát. A frissítésekhez töltse le a Nimbrát a nimbra.me oldalról.
system-update-checking = Frissítések keresése…
# Linux: while the system installs the newer version.
system-update-installing = Frissítés…
# $version is the new version's number, as "1.4.0".
system-update-ready = A Nimbra { $version } készen áll.
system-update-available = Elérhető: Nimbra { $version }.
system-update-current = A Nimbra naprakész.
system-update-check-failed = Nem sikerült frissítéseket keresni.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Nem sikerült frissítéseket keresni: { $error }.
system-update-install-failed = Nem sikerült frissíteni.
system-update-install-failed-notice = Nem sikerült frissíteni a Nimbrát: { $error }.
# The update's card.
system-update-card-checking = Frissítések keresése…
system-update-card-current = Már naprakész
system-update-card-ready = A Nimbra { $version } készen áll. A frissítéshez indítsa újra.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = a frissítés verziószáma érvénytelen
system-update-error-not-ours = a frissítés nem a Nimbra kiadásai közül való
system-update-error-no-checksum = a frissítésnek nincs érvényes ellenőrzőösszege
system-update-error-not-here = ez a kiadás nem frissíti magát
system-update-error-not-bundle = nem a Nimbra.app alkalmazásból fut
system-update-error-asking = a legújabb verzió lekérdezése
system-update-error-reading = a legújabb verzió beolvasása
system-update-error-no-folder = nincs mappa
system-update-error-folder = a Nimbra nem tudja frissíteni magát itt: { $folder }
system-update-error-no-home = nincs saját mappa
system-update-error-making-folder = a frissítési mappa létrehozása
system-update-error-too-large = a frissítés túl nagy
system-update-error-damaged = a frissítés sérült (az ellenőrzőösszeg nem egyezik)
system-update-error-not-signed = a frissítést nem a Nimbra írta alá
system-update-error-not-notarized = a frissítés nincs hitelesítve
system-update-error-wrong-version = a frissítés nem ez a verzió: { $version }
system-update-error-quarantine = a frissítés karanténjának feloldása
system-update-error-system-installs = ez a rendszer maga telepíti a frissítéseket
system-update-error-downloading = a frissítés letöltése
system-update-error-saving = a frissítés mentése
system-update-error-not-deb = csak a .deb csomagból telepített Nimbra tud frissítéseket telepíteni
system-update-error-reaching-system = a rendszer elérése
system-update-error-not-in-source = a Nimbra { $version } még nincs a csomagforrásban. Próbálja újra néhány perc múlva
system-update-error-not-installed = a rendszer nem telepítette ezt: Nimbra { $version }
system-update-error-no-packagekit = a PackageKit nem érhető el ({ $error }). Frissítse a Nimbrát a Szoftverfrissítőből
system-update-error-asking-packagekit = a PackageKit lekérdezése
system-update-error-listening-packagekit = a PackageKit figyelése
system-update-error-asking-packagekit-to = PackageKit-kérés: { $method }
system-update-error-reading-packagekit = a PackageKit válaszának beolvasása
system-update-error-unfinished = a rendszer nem fejezte be a frissítést
system-update-error-packagekit-stopped = a PackageKit leállt, mielőtt a frissítés befejeződött
system-update-error-reaching-packagekit = a PackageKit elérése

# A mailto: link opened from another app.
system-mailto-invalid = Ez az e-mail-hivatkozás nem érvényes.
system-mailto-busy = Fejezze be vagy zárja be az éppen írt üzenetet, majd nyissa meg újra a hivatkozást.
system-link-not-found = A Nimbra nem találta ezt az e-mailt a fiókjaiban.
system-link-not-understood = A Nimbra nem tudja megnyitni ezt a hivatkozást.
system-eml-unreadable = A Nimbra nem tudja megnyitni ezt: { $name }. Ez nem olyan e-mail, amelyet el tud olvasni.
system-eml-too-big = { $name } túl nagy ahhoz, hogy e-mailként megnyíljon.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Megnyitás
system-notification-archive = Archiválás
system-notification-mark-read = Olvasottnak jelölés
system-notification-trash = Törlés
system-notification-mark-read-failed = Nem sikerült olvasottnak jelölni az üzenetet.
system-notification-archive-failed = Nem sikerült archiválni az üzenetet.
system-notification-trash-failed = Nem sikerült törölni az üzenetet.
system-notification-code-copied = Ellenőrző kód kimásolva
system-notification-code-failed = Nem sikerült kimásolni a kódot.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] A Nimbra nem tudja megőrizni az el nem küldött leveleit: nem tudja beolvasni a kulcsát a kulcskarikából. Lépjen ki újra, ha kilépne, és elvetné őket.
        [windows] A Nimbra nem tudja megőrizni az el nem küldött leveleit: nem tudja beolvasni a kulcsát a Hitelesítőadat-kezelőből. Lépjen ki újra, ha kilépne, és elvetné őket.
       *[linux] A Nimbra nem tudja megőrizni az el nem küldött leveleit: nem tudja beolvasni a kulcsát a kulcstartóból. Lépjen ki újra, ha kilépne, és elvetné őket.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = A bejelentkezéskor való megnyitás a Nimbra.app alkalmazásból működik.
system-login-item-needs-macos-13 = A bejelentkezéskor való megnyitáshoz macOS 13 vagy újabb kell.
system-login-item-unavailable = A bejelentkezéskor való megnyitás nem érhető el.
system-login-item-refused-macos = A macOS nem engedte, hogy a Nimbra bejelentkezéskor megnyíljon. Nézze meg itt: Rendszerbeállítások › Általános › Bejelentkezési elemek.
system-login-item-off-failed = Nem sikerült kikapcsolni a bejelentkezéskor való megnyitást.
system-login-item-macos-only = A bejelentkezéskor való megnyitás egyelőre csak macOS-en érhető el.
# Linux.
system-login-item-no-settings-folder = Nem található a beállítások mappája.
system-login-item-no-program = Nem található a Nimbra programfájlja.
system-login-item-save-failed = Nem sikerült menteni a bejelentkezési elemet.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = A Nimbra nincs telepítve ehhez az asztali környezethez.
system-mail-app-failed = Nem sikerült a Nimbrát alapértelmezett levelezőalkalmazássá tenni.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = { $n } olvasatlan

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. A Nimbra szabad szoftver a GNU General Public License v3.0 vagy újabb licenc alatt, SEMMIFÉLE GARANCIA NÉLKÜL. A forráskódja az alábbi hivatkozáson érhető el. A GPUI és más nyílt forráskódú könyvtárak alapján készült, amelyek mindegyike saját licenc alá tartozik.
system-about-source-code = Forráskód
system-about-license = Licenc
system-about-changelog = Változásnapló

# A mailbox that took more than a minute to load.
system-checking-too-slow = A levelezőszerver túl sokáig nem válaszolt. Töltse újra a próbálkozáshoz.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = A Nimbra megnyitása
tray-check = Levelek ellenőrzése
tray-quit = Kilépés a Nimbrából
tray-still-running = A Nimbra továbbra is fut
tray-still-running-detail = Ellenőrzi a leveleket és értesíti Önt. Az ablak visszahozásához nyissa meg újra a Nimbrát, a kilépéshez pedig nyomja meg benne a { -mod }Q billentyűket.
