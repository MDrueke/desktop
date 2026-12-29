# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Questa build non si aggiorna da sola.
system-update-not-here-notice = Questa build non si aggiorna da sola. Scarica Nimbra da nimbra.me per gli aggiornamenti.
system-update-checking = Verifica aggiornamenti…
# Linux: while the system installs the newer version.
system-update-installing = Aggiornamento…
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version } è pronto.
system-update-available = Nimbra { $version } è disponibile.
system-update-current = Nimbra è aggiornato.
system-update-check-failed = Impossibile verificare gli aggiornamenti.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Impossibile verificare gli aggiornamenti: { $error }.
system-update-install-failed = Impossibile aggiornare.
system-update-install-failed-notice = Impossibile aggiornare Nimbra: { $error }.
# The update's card.
system-update-card-checking = Verifica aggiornamenti…
system-update-card-current = Già aggiornato
system-update-card-ready = Nimbra { $version } è pronto. Riavvia per aggiornare.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = la versione dell’aggiornamento non è valida
system-update-error-not-ours = l’aggiornamento non proviene dalle release di Nimbra
system-update-error-no-checksum = l’aggiornamento non ha un checksum valido
system-update-error-not-here = questa build non si aggiorna da sola
system-update-error-not-bundle = non in esecuzione da Nimbra.app
system-update-error-asking = richiesta della versione più recente
system-update-error-reading = lettura della versione più recente
system-update-error-no-folder = nessuna cartella
system-update-error-folder = Nimbra non può aggiornarsi in { $folder }
system-update-error-no-home = nessuna cartella Inizio
system-update-error-making-folder = creazione della cartella dell’aggiornamento
system-update-error-too-large = l’aggiornamento è troppo grande
system-update-error-damaged = l’aggiornamento è danneggiato (checksum non corrispondente)
system-update-error-not-signed = l’aggiornamento non è firmato da Nimbra
system-update-error-not-notarized = l’aggiornamento non è autenticato da Apple
system-update-error-wrong-version = l’aggiornamento non è la versione { $version }
system-update-error-quarantine = rimozione della quarantena dell’aggiornamento
system-update-error-system-installs = questo sistema installa gli aggiornamenti da solo
system-update-error-downloading = download dell’aggiornamento
system-update-error-saving = salvataggio dell’aggiornamento
system-update-error-not-deb = solo il Nimbra installato dal .deb può installare aggiornamenti
system-update-error-reaching-system = contatto con il sistema
system-update-error-not-in-source = Nimbra { $version } non è ancora nella sorgente dei pacchetti. Riprova tra qualche minuto
system-update-error-not-installed = il sistema non ha installato Nimbra { $version }
system-update-error-no-packagekit = PackageKit non è disponibile ({ $error }). Aggiorna Nimbra da Aggiornamenti software
system-update-error-asking-packagekit = richiesta a PackageKit
system-update-error-listening-packagekit = ascolto di PackageKit
system-update-error-asking-packagekit-to = richiesta a PackageKit di { $method }
system-update-error-reading-packagekit = lettura di PackageKit
system-update-error-unfinished = il sistema non ha completato l’aggiornamento
system-update-error-packagekit-stopped = PackageKit si è fermato prima di completare l’aggiornamento
system-update-error-reaching-packagekit = contatto con PackageKit

# A mailto: link opened from another app.
system-mailto-invalid = Questo link email non è valido.
system-mailto-busy = Completa o chiudi il messaggio che stai scrivendo, poi apri di nuovo il link.
system-link-not-found = Nimbra non ha trovato quell’email nei tuoi account.
system-link-not-understood = Nimbra non può aprire quel link.
system-eml-unreadable = Nimbra non può aprire { $name }: non è un’email che Nimbra sa leggere.
system-eml-too-big = { $name } è troppo grande per essere aperto come email.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Apri
system-notification-archive = Archivia
system-notification-mark-read = Segna come letto
system-notification-trash = Elimina
system-notification-mark-read-failed = Impossibile segnare il messaggio come letto.
system-notification-archive-failed = Impossibile archiviare il messaggio.
system-notification-trash-failed = Impossibile eliminare il messaggio.
system-notification-code-copied = Codice di verifica copiato
system-notification-code-failed = Impossibile copiare il codice.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Nimbra non può conservare la posta non inviata: non riesce a leggere la sua chiave nel Portachiavi. Esci di nuovo per uscire e perderla.
        [windows] Nimbra non può conservare la posta non inviata: non riesce a leggere la sua chiave in Gestione credenziali. Esci di nuovo per uscire e perderla.
       *[linux] Nimbra non può conservare la posta non inviata: non riesce a leggere la sua chiave nel portachiavi. Esci di nuovo per uscire e perderla.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = L’apertura al login funziona da Nimbra.app.
system-login-item-needs-macos-13 = L’apertura al login richiede macOS 13 o successivo.
system-login-item-unavailable = L’apertura al login non è disponibile.
system-login-item-refused-macos = macOS non ha consentito a Nimbra di aprirsi al login. Controlla Impostazioni di Sistema › Generali › Elementi login.
system-login-item-off-failed = Impossibile disattivare l’apertura al login.
system-login-item-macos-only = Per ora l’apertura al login è disponibile solo su macOS.
# Linux.
system-login-item-no-settings-folder = Impossibile trovare la cartella delle impostazioni.
system-login-item-no-program = Impossibile trovare il file del programma Nimbra.
system-login-item-save-failed = Impossibile salvare l’elemento di login.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Nimbra non è installato per questo desktop.
system-mail-app-failed = Impossibile impostare Nimbra come app di posta predefinita.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = { $n } da leggere

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Nimbra è software libero con licenza GNU General Public License v3.0 o successiva, SENZA ALCUNA GARANZIA. Il codice sorgente è al link qui sotto. È costruito su GPUI e altre librerie open source, ciascuna con la propria licenza.
system-about-source-code = Codice sorgente
system-about-license = Licenza
system-about-changelog = Novità

# A mailbox that took more than a minute to load.
system-checking-too-slow = Il server di posta ci ha messo troppo a rispondere. Ricarica per riprovare.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Apri Nimbra
tray-check = Controlla posta
tray-quit = Esci da Nimbra
tray-still-running = Nimbra è ancora attivo
tray-still-running-detail = Controlla la posta e ti avvisa. Apri di nuovo Nimbra per far tornare la finestra, o premi { -mod }Q al suo interno per uscire.
