# Settings › General › Backup

settings-backup = Záloha
settings-backup-title = Zálohovat nastavení
# Shown under the buttons until one is used.
settings-backup-detail = Předvolby, účty, podpisy, adresy, poznámky, barvy štítků, zkratky a akce přejetí v jednom souboru. Hesla, přihlášení a pošta se nezálohují. Soubor není šifrovaný.
settings-backup-export = Exportovat…
settings-backup-import = Importovat…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importovat
# { $error } is the system's reason, in English.
settings-backup-not-made = Zálohu nešlo vytvořit: { $error }
# { $name } is the file's name.
settings-backup-saved = Uloženo jako „{ $name }“. Uchovej ho na bezpečném místě.
settings-backup-not-saved = „{ $name }“ nešlo uložit: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Nešlo ho otevřít: { $error }
settings-backup-not-read = Nešlo ho přečíst: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Importováno z „{ $name }“.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Přihlas se k { $accounts } z postranního panelu.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] Importováno z „{ $name }“. Přidej { $accounts } a importuj znovu, aby se vrátily jeho podpisy.
        [few] Importováno z „{ $name }“. Přidej { $accounts } a importuj znovu, aby se vrátily jejich podpisy.
        [many] Importováno z „{ $name }“. Přidej { $accounts } a importuj znovu, aby se vrátily jejich podpisy.
       *[other] Importováno z „{ $name }“. Přidej { $accounts } a importuj znovu, aby se vrátily jejich podpisy.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by the
# separator below.
settings-backup-list = { $rest } a { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Nahradit tvá nastavení?
settings-backup-replace = Nahradit
# { $name } is the file's name.
settings-backup-replace-detail = Tvé předvolby, zkratky a akce přejetí budou nahrazeny těmi ze souboru „{ $name }“.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Tvé předvolby, zkratky a akce přejetí budou nahrazeny těmi ze souboru „{ $name }“, stejně jako podpisy, adresy a barvy štítků účtů { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } není na { $os ->
            [macos] tomto Macu
            [windows] tomto PC
           *[linux] tomto počítači
        }: přidej ho a importuj znovu, aby se vrátily jeho podpisy.
        [few] { $accounts } nejsou na { $os ->
            [macos] tomto Macu
            [windows] tomto PC
           *[linux] tomto počítači
        }: přidej je a importuj znovu, aby se vrátily jejich podpisy.
        [many] { $accounts } nejsou na { $os ->
            [macos] tomto Macu
            [windows] tomto PC
           *[linux] tomto počítači
        }: přidej je a importuj znovu, aby se vrátily jejich podpisy.
       *[other] { $accounts } nejsou na { $os ->
            [macos] tomto Macu
            [windows] tomto PC
           *[linux] tomto počítači
        }: přidej je a importuj znovu, aby se vrátily jejich podpisy.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Přidá také { $accounts }, bez přihlášení: po importu se přihlas.
settings-backup-replace-spaces =
    { $n ->
        [few] Jeho { $n } prostory nahradí ty vaše.
       *[other] Jeho { $n } prostorů nahradí ty vaše.
    }
