# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Tato verze se neaktualizuje sama.
system-update-not-here-notice = Tato verze se neaktualizuje sama. Pro aktualizace stáhni Nimbru z nimbra.me.
system-update-checking = Hledání aktualizací…
# Linux: while the system installs the newer version.
system-update-installing = Aktualizace…
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version } je připravená.
system-update-available = Je k dispozici Nimbra { $version }.
system-update-current = Nimbra je aktuální.
system-update-check-failed = Aktualizace nešlo vyhledat.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Aktualizace nešlo vyhledat: { $error }.
system-update-install-failed = Aktualizace se nezdařila.
system-update-install-failed-notice = Nimbru nešlo aktualizovat: { $error }.
# The update's card.
system-update-card-checking = Hledání aktualizací…
system-update-card-current = Už je aktuální
system-update-card-ready = Nimbra { $version } je připravená. Restartuj a aktualizuj.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = verze aktualizace není platná verze
system-update-error-not-ours = aktualizace nepochází z vydání Nimbry
system-update-error-no-checksum = aktualizace nemá platný kontrolní součet
system-update-error-not-here = tato verze se neaktualizuje sama
system-update-error-not-bundle = neběží z Nimbra.app
system-update-error-asking = dotaz na nejnovější verzi
system-update-error-reading = čtení nejnovější verze
system-update-error-no-folder = žádná složka
system-update-error-folder = Nimbra se nemůže aktualizovat ve složce { $folder }
system-update-error-no-home = žádná domovská složka
system-update-error-making-folder = vytváření složky pro aktualizaci
system-update-error-too-large = aktualizace je příliš velká
system-update-error-damaged = aktualizace je poškozená (kontrolní součet nesouhlasí)
system-update-error-not-signed = aktualizace není podepsaná Nimbrou
system-update-error-not-notarized = aktualizace není notarizovaná
system-update-error-wrong-version = aktualizace není verze { $version }
system-update-error-quarantine = odstraňování karantény aktualizace
system-update-error-system-installs = tento systém instaluje aktualizace sám
system-update-error-downloading = stahování aktualizace
system-update-error-saving = ukládání aktualizace
system-update-error-not-deb = aktualizace umí instalovat jen Nimbra z balíčku .deb
system-update-error-reaching-system = spojení se systémem
system-update-error-not-in-source = Nimbra { $version } ještě není ve zdroji balíčků. Zkus to znovu za pár minut
system-update-error-not-installed = systém nenainstaloval Nimbru { $version }
system-update-error-no-packagekit = PackageKit není k dispozici ({ $error }). Aktualizuj Nimbru ve Správci aktualizací
system-update-error-asking-packagekit = dotaz na PackageKit
system-update-error-listening-packagekit = naslouchání PackageKitu
system-update-error-asking-packagekit-to = žádost pro PackageKit: { $method }
system-update-error-reading-packagekit = čtení z PackageKitu
system-update-error-unfinished = systém aktualizaci nedokončil
system-update-error-packagekit-stopped = PackageKit se zastavil před dokončením aktualizace
system-update-error-reaching-packagekit = spojení s PackageKitem

# A mailto: link opened from another app.
system-mailto-invalid = Tento e-mailový odkaz není platný.
system-mailto-busy = Dokonči nebo zavři rozepsanou zprávu a pak odkaz otevři znovu.
system-link-not-found = Nimbra ten e-mail ve tvých účtech nenašla.
system-link-not-understood = Nimbra tento odkaz neumí otevřít.
system-eml-unreadable = Nimbra nemůže otevřít { $name }: není to e-mail, který umí přečíst.
system-eml-too-big = { $name } je příliš velký na to, aby se otevřel jako e-mail.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Otevřít
system-notification-archive = Archivovat
system-notification-mark-read = Označit jako přečtené
system-notification-trash = Smazat
system-notification-mark-read-failed = Zprávu nešlo označit jako přečtenou.
system-notification-archive-failed = Zprávu nešlo archivovat.
system-notification-trash-failed = Zprávu nešlo smazat.
system-notification-code-copied = Ověřovací kód zkopírován
system-notification-code-failed = Kód nešlo zkopírovat.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Nimbra nemůže uchovat tvou neodeslanou poštu: nemůže přečíst svůj klíč v Klíčence. Ukonči ji znovu a pošta se ztratí.
        [windows] Nimbra nemůže uchovat tvou neodeslanou poštu: nemůže přečíst svůj klíč ve Správci pověření. Ukonči ji znovu a pošta se ztratí.
       *[linux] Nimbra nemůže uchovat tvou neodeslanou poštu: nemůže přečíst svůj klíč v klíčence. Ukonči ji znovu a pošta se ztratí.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Otevírání při přihlášení funguje z Nimbra.app.
system-login-item-needs-macos-13 = Otevírání při přihlášení vyžaduje macOS 13 nebo novější.
system-login-item-unavailable = Otevírání při přihlášení není k dispozici.
system-login-item-refused-macos = macOS nepovolil Nimbře otevírat se při přihlášení. Zkontroluj Nastavení systému › Obecné › Položky při přihlášení.
system-login-item-off-failed = Otevírání při přihlášení nešlo vypnout.
system-login-item-macos-only = Otevírání při přihlášení je zatím k dispozici jen v macOS.
# Linux.
system-login-item-no-settings-folder = Nepodařilo se najít tvou složku nastavení.
system-login-item-no-program = Nepodařilo se najít programový soubor Nimbry.
system-login-item-save-failed = Položku pro přihlášení nešlo uložit.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Nimbra není pro toto prostředí nainstalovaná.
system-mail-app-failed = Nimbru nešlo nastavit jako výchozí poštovní aplikaci.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = Nepřečtené: { $n }

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Nimbra je svobodný software pod licencí GNU General Public License v3.0 nebo novější, BEZ JAKÉKOLI ZÁRUKY. Zdrojový kód najdeš na odkazu níže. Je postavená na GPUI a dalších open-source knihovnách, každé pod vlastní licencí.
system-about-source-code = Zdrojový kód
system-about-license = Licence
system-about-changelog = Seznam změn

# A mailbox that took more than a minute to load.
system-checking-too-slow = Poštovní server odpovídal příliš dlouho. Načti znovu a zkus to ještě jednou.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Otevřít Nimbru
tray-check = Zkontrolovat poštu
tray-quit = Ukončit Nimbru
tray-still-running = Nimbra stále běží
tray-still-running-detail = Kontroluje poštu a upozorní tě. Okno vrátíš, když Nimbru znovu otevřeš, a ukončíš ji v něm klávesami { -mod }Q.
