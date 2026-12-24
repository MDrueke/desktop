# Settings › General › Backup

settings-backup = Резервна копія
settings-backup-title = Резервна копія параметрів
# Shown under the buttons until one is used.
settings-backup-detail = Параметри, облікові записи, підписи, адреси, нотатки, кольори міток, скорочення й дії жестів в одному файлі. Паролі, дані входу й пошта не потрапляють у нього. Файл не зашифровано.
settings-backup-export = Експортувати…
settings-backup-import = Імпортувати…
# The button of the system's Open dialog.
settings-backup-import-prompt = Імпортувати
# { $error } is the system's reason, in English.
settings-backup-not-made = Не вдалося створити резервну копію: { $error }
# { $name } is the file's name.
settings-backup-saved = Збережено як «{ $name }». Зберігайте його в безпечному місці.
settings-backup-not-saved = Не вдалося зберегти «{ $name }»: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Не вдалося відкрити файл: { $error }
settings-backup-not-read = Не вдалося прочитати файл: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Імпортовано з «{ $name }».
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Увійдіть у { $accounts } на бічній панелі.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [1] Імпортовано з «{ $name }». Додайте { $accounts }, а потім імпортуйте ще раз, щоб відновити його підписи.
       *[other] Імпортовано з «{ $name }». Додайте { $accounts }, а потім імпортуйте ще раз, щоб відновити їхні підписи.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by the
# separator below.
settings-backup-list = { $rest } і { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Замінити ваші параметри?
settings-backup-replace = Замінити
# { $name } is the file's name.
settings-backup-replace-detail = Ваші параметри, скорочення й дії жестів буде замінено тими, що в «{ $name }».
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Ваші параметри, скорочення й дії жестів буде замінено тими, що в «{ $name }», як і підписи, адреси та кольори міток для { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [1] { $accounts } немає на цьому { -device }: додайте його, а потім імпортуйте ще раз, щоб відновити його підписи.
       *[other] { $accounts } немає на цьому { -device }: додайте їх, а потім імпортуйте ще раз, щоб відновити їхні підписи.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Також буде додано { $accounts }, без входу: увійдіть, коли імпорт завершиться.
settings-backup-replace-spaces =
    { $n ->
        [few] Його { $n } простори замінять ваші.
       *[other] Його { $n } просторів замінять ваші.
    }
