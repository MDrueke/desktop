# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Ця збірка не оновлюється сама.
system-update-not-here-notice = Ця збірка не оновлюється сама. Завантажте Nimbra з nimbra.me, щоб отримувати оновлення.
system-update-checking = Перевірка оновлень…
# Linux: while the system installs the newer version.
system-update-installing = Оновлення…
# $version is the new version's number, as "1.4.0".
system-update-ready = Nimbra { $version } готова.
system-update-available = Доступна Nimbra { $version }.
system-update-current = Nimbra оновлена.
system-update-check-failed = Не вдалося перевірити оновлення.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Не вдалося перевірити оновлення: { $error }.
system-update-install-failed = Не вдалося оновити.
system-update-install-failed-notice = Не вдалося оновити Nimbra: { $error }.
# The update's card.
system-update-card-checking = Перевірка оновлень…
system-update-card-current = Уже оновлено
system-update-card-ready = Nimbra { $version } готова. Перезапустіть для оновлення.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = версія оновлення не є версією
system-update-error-not-ours = оновлення не з випусків Nimbra
system-update-error-no-checksum = оновлення не має дійсної контрольної суми
system-update-error-not-here = ця збірка не оновлюється сама
system-update-error-not-bundle = програму запущено не з Nimbra.app
system-update-error-asking = запит найновішої версії
system-update-error-reading = читання найновішої версії
system-update-error-no-folder = немає папки
system-update-error-folder = Nimbra не може оновитися в { $folder }
system-update-error-no-home = немає домашньої папки
system-update-error-making-folder = створення папки оновлення
system-update-error-too-large = оновлення завелике
system-update-error-damaged = оновлення пошкоджене (контрольна сума не збігається)
system-update-error-not-signed = оновлення не підписане Nimbra
system-update-error-not-notarized = оновлення не нотаризоване
system-update-error-wrong-version = оновлення не має версії { $version }
system-update-error-quarantine = зняття карантину з оновлення
system-update-error-system-installs = ця система сама встановлює оновлення
system-update-error-downloading = завантаження оновлення
system-update-error-saving = збереження оновлення
system-update-error-not-deb = оновлення може встановлювати лише Nimbra з пакета .deb
system-update-error-reaching-system = звернення до системи
system-update-error-not-in-source = Nimbra { $version } ще немає в джерелі пакетів. Спробуйте ще раз за кілька хвилин
system-update-error-not-installed = система не встановила Nimbra { $version }
system-update-error-no-packagekit = PackageKit недоступний ({ $error }). Оновіть Nimbra через «Оновлення програм»
system-update-error-asking-packagekit = запит до PackageKit
system-update-error-listening-packagekit = очікування відповіді PackageKit
system-update-error-asking-packagekit-to = запит до PackageKit на { $method }
system-update-error-reading-packagekit = читання PackageKit
system-update-error-unfinished = система не завершила оновлення
system-update-error-packagekit-stopped = PackageKit зупинився до завершення оновлення
system-update-error-reaching-packagekit = звернення до PackageKit

# A mailto: link opened from another app.
system-mailto-invalid = Це посилання на ел. пошту недійсне.
system-mailto-busy = Завершіть або закрийте лист, який пишете, а потім знову відкрийте посилання.
system-link-not-found = Nimbra не знайшла цей лист у ваших облікових записах.
system-link-not-understood = Nimbra не може відкрити це посилання.
system-eml-unreadable = Nimbra не може відкрити { $name }: це не лист, який Nimbra вміє читати.
system-eml-too-big = { $name } завеликий, щоб відкрити його як лист.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Відкрити
system-notification-archive = Архівувати
system-notification-mark-read = Позначити прочитаним
system-notification-trash = Видалити
system-notification-mark-read-failed = Не вдалося позначити лист прочитаним.
system-notification-archive-failed = Не вдалося архівувати лист.
system-notification-trash-failed = Не вдалося видалити лист.
system-notification-code-copied = Код підтвердження скопійовано
system-notification-code-failed = Не вдалося скопіювати код.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] Nimbra не може зберегти ваші ненадіслані листи: не вдається прочитати її ключ у Зв’язці ключів. Вийдіть ще раз, щоб вийти й утратити їх.
        [windows] Nimbra не може зберегти ваші ненадіслані листи: не вдається прочитати її ключ у Диспетчері облікових даних. Вийдіть ще раз, щоб вийти й утратити їх.
       *[linux] Nimbra не може зберегти ваші ненадіслані листи: не вдається прочитати її ключ у в’язці ключів. Вийдіть ще раз, щоб вийти й утратити їх.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Відкриття під час входу працює з Nimbra.app.
system-login-item-needs-macos-13 = Для відкриття під час входу потрібна macOS 13 або новіша.
system-login-item-unavailable = Відкриття під час входу недоступне.
system-login-item-refused-macos = macOS не дозволила Nimbra відкриватися під час входу. Перевірте «Системні параметри › Загальні › Об’єкти входу».
system-login-item-off-failed = Не вдалося вимкнути відкриття під час входу.
system-login-item-macos-only = Відкриття під час входу поки доступне лише на macOS.
# Linux.
system-login-item-no-settings-folder = Не вдалося знайти папку ваших налаштувань.
system-login-item-no-program = Не вдалося знайти файл програми Nimbra.
system-login-item-save-failed = Не вдалося зберегти об’єкт входу.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = Nimbra не встановлено для цього робочого столу.
system-mail-app-failed = Не вдалося зробити Nimbra поштовою програмою за замовчуванням.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = Непрочитаних: { $n }

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. Nimbra є вільним програмним забезпеченням за ліцензією GNU General Public License v3.0 або новішою, БЕЗ БУДЬ-ЯКИХ ГАРАНТІЙ. Її вихідний код доступний за посиланням нижче. Вона побудована на GPUI та інших бібліотеках з відкритим кодом, кожна з яких має власну ліцензію.
system-about-source-code = Вихідний код
system-about-license = Ліцензія
system-about-changelog = Журнал змін

# A mailbox that took more than a minute to load.
system-checking-too-slow = Поштовий сервер відповідав задовго. Оновіть, щоб спробувати ще раз.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Відкрити Nimbra
tray-check = Перевірити пошту
tray-quit = Вийти з Nimbra
tray-still-running = Nimbra досі працює
tray-still-running-detail = Вона перевіряє пошту й надсилає сповіщення. Щоб повернути вікно, відкрийте Nimbra знову, а щоб вийти з неї, натисніть у ньому { -mod }Q.
