# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = This build doesn’t update itself.
system-update-not-here-notice = This build doesn’t update itself. Download Nimbra from nimbra.me for updates.
system-update-checking = Checking for updates…
# Linux: while the system installs the newer version.
system-update-installing = Updating…
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version } is ready.
system-update-available = Nimbra { $version } is available.
system-update-current = Nimbra is up to date.
system-update-check-failed = Couldn’t check for updates.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Couldn’t check for updates: { $error }.
system-update-install-failed = Couldn’t update.
system-update-install-failed-notice = Couldn’t update Nimbra: { $error }.
# The update's card.
system-update-card-checking = Checking for updates…
system-update-card-current = Already up to date
system-update-card-ready = Nimbra { $version } is ready. Restart to update.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = the update's version is not a version
system-update-error-not-ours = the update is not from Nimbra's releases
system-update-error-no-checksum = the update has no valid checksum
system-update-error-not-here = this build does not update itself
system-update-error-not-bundle = not running from Nimbra.app
system-update-error-asking = asking for the newest version
system-update-error-reading = reading the newest version
system-update-error-no-folder = no folder
system-update-error-folder = Nimbra can't update itself in { $folder }
system-update-error-no-home = no home folder
system-update-error-making-folder = making the update folder
system-update-error-too-large = the update is too large
system-update-error-damaged = the update is damaged (checksum mismatch)
system-update-error-not-signed = the update is not signed by Nimbra
system-update-error-not-notarized = the update is not notarized
system-update-error-wrong-version = the update is not version { $version }
system-update-error-quarantine = clearing the update's quarantine
system-update-error-system-installs = this system installs updates by itself
system-update-error-downloading = downloading the update
system-update-error-saving = saving the update
system-update-error-not-deb = only the .deb’s Nimbra can install updates
system-update-error-reaching-system = reaching the system
system-update-error-not-in-source = Nimbra { $version } isn’t in the package source yet. Try again in a few minutes
system-update-error-not-installed = the system did not install Nimbra { $version }
system-update-error-no-packagekit = PackageKit isn’t available ({ $error }). Update Nimbra from Software Updater
system-update-error-asking-packagekit = asking PackageKit
system-update-error-listening-packagekit = listening to PackageKit
system-update-error-asking-packagekit-to = asking PackageKit to { $method }
system-update-error-reading-packagekit = reading PackageKit
system-update-error-unfinished = the system did not finish the update
system-update-error-packagekit-stopped = PackageKit stopped before the update was done
system-update-error-reaching-packagekit = reaching PackageKit

# A mailto: link opened from another app.
system-mailto-invalid = This email link is not valid.
system-mailto-busy = Finish or close the message you are writing, then open the link again.
# A link to an email (`nimbra://message/…`) opened from another app: no account has that
# email, or the link is not one this version reads.
system-link-not-found = Nimbra couldn't find that email in your accounts.
system-link-not-understood = Nimbra can't open that link.
# An .eml file opened from the file manager, or a message attached to another, that
# can't be shown. { $name } is the file's name.
system-eml-unreadable = Nimbra can't open { $name }: it isn't an email Nimbra can read.
system-eml-too-big = { $name } is too big to open as an email.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Open
system-notification-archive = Archive
system-notification-mark-read = Mark as Read
system-notification-trash = Delete
system-notification-mark-read-failed = Could not mark the message as read.
system-notification-archive-failed = Could not archive the message.
system-notification-trash-failed = Could not delete the message.
# Said once the Copy code button of a new mail's notification was clicked.
system-notification-code-copied = Verification code copied
system-notification-code-failed = Could not copy the code.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Nimbra can’t keep your unsent mail: it can’t read its Keychain key. Quit again to quit and lose it.
        [windows] Nimbra can’t keep your unsent mail: it can’t read its Credential Manager key. Quit again to quit and lose it.
       *[linux] Nimbra can’t keep your unsent mail: it can’t read its keyring key. Quit again to quit and lose it.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Open at login works from Nimbra.app.
system-login-item-needs-macos-13 = Open at login needs macOS 13 or later.
system-login-item-unavailable = Open at login is not available.
system-login-item-refused-macos = macOS did not allow Nimbra to open at login. Check System Settings › General › Login Items.
system-login-item-off-failed = Could not turn off opening at login.
system-login-item-macos-only = Open at login is only available on macOS for now.
# Linux.
system-login-item-no-settings-folder = Could not find your settings folder.
system-login-item-no-program = Could not find Nimbra's program file.
system-login-item-save-failed = Could not save the login item.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Nimbra is not installed for this desktop.
system-mail-app-failed = Could not make Nimbra the default mail app.

# Windows: what the taskbar button's badge says to a screen reader, and the tray icon's tooltip, under Nimbra; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = { $n } unread

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Nimbra is free software under the GNU General Public License v3.0 or later, with ABSOLUTELY NO WARRANTY. Its source is at the link below. It's built on GPUI and other open-source libraries, each under its own license.
system-about-source-code = Source code
system-about-license = License
system-about-changelog = Changelog

# A mailbox that took more than a minute to load.
system-checking-too-slow = The mail server took too long to answer. Reload to try again.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Open Nimbra
tray-check = Check for Mail
tray-quit = Quit Nimbra

# Linux, on a desktop with no tray: a notification, the first time the window is closed.
tray-still-running = Nimbra is still running
tray-still-running-detail = It checks for mail and notifies you. Open Nimbra again to bring the window back, or press { -mod }Q in it to quit.
