# Settings › General › Backup

settings-backup = Záloha
settings-backup-title = Zálohovat nastavení
# Shown under the buttons until one is used.
settings-backup-detail = Předvolby, účty, podpisy, šablony, filtry, adresy, poznámky, barvy štítků, pravidla barev, dynamické schránky, zkratky, rychlé akce a akce přejetí v jednom souboru. Pravidla barev a dynamické schránky obsahují zadané adresy a slova. Hesla, přihlášení a pošta se nezálohují. Soubor není šifrovaný.
settings-backup-export = Exportovat…

# The settings as a file someone edits by hand.
settings-file-title = Soubor s nastavením
settings-file-detail = Tvoje předvolby a zkratky ve formátu JSON, k úpravám nebo k uložení mezi ostatní konfigurační soubory. Co v něm změníš, začne platit, jakmile se vrátíš do Nimbra. Účty v něm nejsou.
settings-file-open = Otevřít soubor
settings-file-not-an-object = neobsahuje žádné nastavení
settings-file-not-read = Soubor s nastavením nešlo přečíst a nic se nezměnilo: { $error }
settings-file-not-made = Soubor s nastavením nešlo vytvořit: { $error }
settings-file-not-saved = Soubor s nastavením nešlo uložit, takže v něm není to, co se změnilo v Nastavení: { $error }
settings-backup-import = Importovat…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importovat
# { $error } is the system's reason, in English.
settings-backup-not-made = Zálohu nešlo vytvořit: { $error }
# { $name } is the file's name.
settings-backup-saved = Uloženo jako „{ $name }“. Uchovej ho na bezpečném místě.
settings-backup-saved-without-filters = Filtry účtů { $accounts } se nepodařilo načíst, takže v souboru nejsou.
settings-backup-not-saved = „{ $name }“ nešlo uložit: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Nešlo ho otevřít: { $error }
settings-backup-not-read = Nešlo ho přečíst: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Importováno z „{ $name }“.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Přihlas se k { $accounts } z postranního panelu.
settings-backup-imported-templates-skipped =
    { $n ->
        [one] { $n } šablonu se nepodařilo přidat.
        [few] { $n } šablony se nepodařilo přidat.
       *[other] { $n } šablon se nepodařilo přidat.
    }
settings-backup-imported-filters-skipped =
    { $n ->
        [one] { $n } filtr se nepodařilo přidat.
        [few] { $n } filtry se nepodařilo přidat.
       *[other] { $n } filtrů se nepodařilo přidat.
    }
settings-backup-imported-filters-failed = Filtry účtů { $accounts } se nepodařilo přidat.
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
settings-backup-replace-detail = Tvé předvolby, pravidla barev, dynamické schránky, zkratky, rychlé akce a akce přejetí budou nahrazeny těmi ze souboru „{ $name }“.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Tvé předvolby, pravidla barev, dynamické schránky, zkratky, rychlé akce a akce přejetí budou nahrazeny těmi ze souboru „{ $name }“, stejně jako podpisy, adresy a barvy štítků účtů { $accounts }.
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
        [one] Jeho { $n } prostor nahradí ty tvé.
        [few] Jeho { $n } prostory nahradí ty tvé.
       *[other] Jeho { $n } prostorů nahradí ty tvé.
    }
settings-backup-replace-templates =
    { $n ->
        [one] K tvým šablonám přidá { $n } šablonu.
        [few] K tvým šablonám přidá { $n } šablony.
       *[other] K tvým šablonám přidá { $n } šablon.
    }
settings-backup-replace-filters =
    { $n ->
        [one] K tvým filtrům přidá { $n } filtr.
        [few] K tvým filtrům přidá { $n } filtry.
       *[other] K tvým filtrům přidá { $n } filtrů.
    }
settings-backup-replace-filters-trash =
    { $n ->
        [one] { $n } z nich přesouvá poštu do koše.
        [few] { $n } z nich přesouvají poštu do koše.
       *[other] { $n } z nich přesouvá poštu do koše.
    }
