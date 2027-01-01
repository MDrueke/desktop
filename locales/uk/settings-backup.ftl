# Settings › General › Backup

settings-backup = Резервна копія
settings-backup-title = Резервна копія параметрів
# Shown under the buttons until one is used.
settings-backup-detail = Параметри, облікові записи, підписи, шаблони, фільтри, адреси, нотатки, кольори міток, правила кольорів, динамічні скриньки, скорочення, швидкі дії й дії жестів в одному файлі. Правила кольорів і динамічні скриньки містять указані вами адреси й слова. Паролі, дані входу й пошта не потрапляють у нього. Файл не зашифровано.
settings-backup-export = Експортувати…

# The settings as a file someone edits by hand.
settings-file-title = Файл параметрів
settings-file-detail = Ваші параметри й скорочення у форматі JSON: їх можна редагувати або зберігати разом з іншими файлами конфігурації. Зміни у файлі набувають чинності, коли ви повертаєтеся до Nimbra. Облікові записи не потрапляють у нього.
settings-file-open = Відкрити файл
settings-file-not-an-object = у ньому немає параметрів
settings-file-not-read = Не вдалося прочитати файл параметрів, нічого не змінено: { $error }
settings-file-not-made = Не вдалося створити файл параметрів: { $error }
settings-file-not-saved = Не вдалося зберегти файл параметрів, тому в ньому немає того, що ви змінили в Параметрах: { $error }
settings-backup-import = Імпортувати…
# The button of the system's Open dialog.
settings-backup-import-prompt = Імпортувати
# { $error } is the system's reason, in English.
settings-backup-not-made = Не вдалося створити резервну копію: { $error }
# { $name } is the file's name.
settings-backup-saved = Збережено як «{ $name }». Зберігайте його в безпечному місці.
settings-backup-saved-without-filters = Не вдалося прочитати фільтри облікових записів { $accounts }, тому їх немає у файлі.
settings-backup-not-saved = Не вдалося зберегти «{ $name }»: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Не вдалося відкрити файл: { $error }
settings-backup-not-read = Не вдалося прочитати файл: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Імпортовано з «{ $name }».
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Увійдіть у { $accounts } на бічній панелі.
settings-backup-imported-templates-skipped =
    { $n ->
        [one] Не вдалося додати { $n } шаблон.
        [few] Не вдалося додати { $n } шаблони.
       *[other] Не вдалося додати { $n } шаблонів.
    }
settings-backup-imported-filters-skipped =
    { $n ->
        [one] Не вдалося додати { $n } фільтр.
        [few] Не вдалося додати { $n } фільтри.
       *[other] Не вдалося додати { $n } фільтрів.
    }
settings-backup-imported-filters-failed = Не вдалося додати фільтри облікових записів { $accounts }.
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
settings-backup-replace-detail = Ваші параметри, правила кольорів, динамічні скриньки, скорочення, швидкі дії й дії жестів буде замінено тими, що в «{ $name }».
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Ваші параметри, правила кольорів, динамічні скриньки, скорочення, швидкі дії й дії жестів буде замінено тими, що в «{ $name }», як і підписи, адреси та кольори міток для { $accounts }.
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
        [one] Його { $n } простір замінить ваші.
        [few] Його { $n } простори замінять ваші.
       *[other] Його { $n } просторів замінять ваші.
    }
settings-backup-replace-templates =
    { $n ->
        [one] До ваших додасться { $n } шаблон.
        [few] До ваших додадуться { $n } шаблони.
       *[other] До ваших додасться { $n } шаблонів.
    }
settings-backup-replace-filters =
    { $n ->
        [one] До ваших додасться { $n } фільтр.
        [few] До ваших додадуться { $n } фільтри.
       *[other] До ваших додасться { $n } фільтрів.
    }
settings-backup-replace-filters-trash =
    { $n ->
        [one] { $n } з них переміщує пошту в кошик.
        [few] { $n } з них переміщують пошту в кошик.
       *[other] { $n } з них переміщують пошту в кошик.
    }
