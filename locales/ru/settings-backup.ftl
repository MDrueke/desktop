# Settings › General › Backup

settings-backup = Резервная копия
settings-backup-title = Резервная копия настроек
# Shown under the buttons until one is used.
settings-backup-detail = Параметры, аккаунты, подписи, шаблоны, фильтры, адреса, заметки, цвета ярлыков, правила цветов, смарт-ящики, сочетания клавиш, быстрые действия и действия смахивания в одном файле. Правила цветов и смарт-ящики содержат указанные вами адреса и слова. Пароли, данные входа и почта в него не попадают. Файл не зашифрован.
settings-backup-export = Экспорт…

# The settings as a file someone edits by hand.
settings-file-title = Файл настроек
settings-file-detail = Ваши параметры и сочетания клавиш в формате JSON: их можно править или хранить вместе с другими файлами конфигурации. Изменения в файле вступают в силу, когда вы возвращаетесь в Nimbra. Аккаунты в него не попадают.
settings-file-open = Открыть файл
settings-file-not-an-object = в нём нет настроек
settings-file-not-read = Не удалось прочитать файл настроек, ничего не изменено: { $error }
settings-file-not-made = Не удалось создать файл настроек: { $error }
settings-file-not-saved = Не удалось сохранить файл настроек, поэтому в нём нет того, что вы изменили в Настройках: { $error }
settings-backup-import = Импорт…
# The button of the system's Open dialog.
settings-backup-import-prompt = Импортировать
# { $error } is the system's reason, in English.
settings-backup-not-made = Не удалось создать резервную копию: { $error }
# { $name } is the file's name.
settings-backup-saved = Сохранено как «{ $name }». Храните файл в надёжном месте.
settings-backup-saved-without-filters = Не удалось прочитать фильтры аккаунтов { $accounts }, поэтому в файле их нет.
settings-backup-not-saved = Не удалось сохранить «{ $name }»: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Не удалось открыть файл: { $error }
settings-backup-not-read = Не удалось прочитать файл: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Импортировано из «{ $name }».
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Войдите в { $accounts } на боковой панели.
settings-backup-imported-templates-skipped =
    { $n ->
        [one] Не удалось добавить { $n } шаблон.
        [few] Не удалось добавить { $n } шаблона.
       *[other] Не удалось добавить { $n } шаблонов.
    }
settings-backup-imported-filters-skipped =
    { $n ->
        [one] Не удалось добавить { $n } фильтр.
        [few] Не удалось добавить { $n } фильтра.
       *[other] Не удалось добавить { $n } фильтров.
    }
settings-backup-imported-filters-failed = Не удалось добавить фильтры аккаунтов { $accounts }.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [1] Импортировано из «{ $name }». Добавьте { $accounts }, затем импортируйте снова, чтобы вернуть его подписи.
       *[other] Импортировано из «{ $name }». Добавьте { $accounts }, затем импортируйте снова, чтобы вернуть их подписи.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by ", ".
settings-backup-list = { $rest } и { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Заменить настройки?
settings-backup-replace = Заменить
# { $name } is the file's name.
settings-backup-replace-detail = Ваши параметры, правила цветов, смарт-ящики, сочетания клавиш, быстрые действия и действия смахивания будут заменены на те, что в «{ $name }».
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Ваши параметры, правила цветов, смарт-ящики, сочетания клавиш, быстрые действия и действия смахивания будут заменены на те, что в «{ $name }», как и подписи, адреса и цвета ярлыков для { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [1] { $accounts } нет на этом { -device }: добавьте его, затем импортируйте снова, чтобы вернуть его подписи.
       *[other] { $accounts } нет на этом { -device }: добавьте их, затем импортируйте снова, чтобы вернуть их подписи.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Также будут добавлены { $accounts }, без входа: войдите, когда импорт завершится.
settings-backup-replace-spaces =
    { $n ->
        [one] Его { $n } пространство заменит ваши.
        [few] Его { $n } пространства заменят ваши.
       *[other] Его { $n } пространств заменят ваши.
    }
settings-backup-replace-templates =
    { $n ->
        [one] К вашим добавится { $n } шаблон.
        [few] К вашим добавятся { $n } шаблона.
       *[other] К вашим добавятся { $n } шаблонов.
    }
settings-backup-replace-filters =
    { $n ->
        [one] К вашим добавится { $n } фильтр.
        [few] К вашим добавятся { $n } фильтра.
       *[other] К вашим добавятся { $n } фильтров.
    }
settings-backup-replace-filters-trash =
    { $n ->
        [one] { $n } из них перемещает почту в корзину.
        [few] { $n } из них перемещают почту в корзину.
       *[other] { $n } из них перемещают почту в корзину.
    }
