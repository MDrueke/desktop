# Settings › General › Backup

settings-backup = Kopia zapasowa
settings-backup-title = Kopia zapasowa ustawień
# Shown under the buttons until one is used.
settings-backup-detail = Preferencje, konta, podpisy, szablony, filtry, adresy, notatki, kolory etykiet, reguły kolorów, inteligentne skrzynki, skróty, szybkie akcje i czynności przesunięcia w jednym pliku. Reguły kolorów i inteligentne skrzynki zawierają podane w nich adresy i słowa. Hasła, logowania i poczta nie są w nim zapisywane. Plik nie jest zaszyfrowany.
settings-backup-export = Eksportuj…

# The settings as a file someone edits by hand.
settings-file-title = Plik ustawień
settings-file-detail = Twoje preferencje i skróty w formacie JSON, do edycji lub do trzymania z innymi plikami konfiguracyjnymi. Zmiany w pliku zaczynają działać po powrocie do Nimbra. Konta nie są w nim zapisywane.
settings-file-open = Otwórz plik
settings-file-not-an-object = nie zawiera ustawień
settings-file-not-read = Nie udało się odczytać pliku ustawień i nic nie zostało zmienione: { $error }
settings-file-not-made = Nie udało się utworzyć pliku ustawień: { $error }
settings-file-not-saved = Nie udało się zapisać pliku ustawień, więc nie ma w nim zmian wprowadzonych w Ustawieniach: { $error }
settings-backup-import = Importuj…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importuj
# { $error } is the system's reason, in English.
settings-backup-not-made = Nie udało się utworzyć kopii zapasowej: { $error }
# { $name } is the file's name.
settings-backup-saved = Zapisano jako „{ $name }”. Przechowuj go w bezpiecznym miejscu.
settings-backup-saved-without-filters = Nie udało się odczytać filtrów kont { $accounts }, więc nie ma ich w pliku.
settings-backup-not-saved = Nie udało się zapisać „{ $name }”: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Nie udało się go otworzyć: { $error }
settings-backup-not-read = Nie udało się go odczytać: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Zaimportowano z „{ $name }”.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Zaloguj się do kont { $accounts } z paska bocznego.
settings-backup-imported-templates-skipped =
    { $n ->
        [one] Nie udało się dodać { $n } szablonu.
        [few] Nie udało się dodać { $n } szablonów.
       *[other] Nie udało się dodać { $n } szablonów.
    }
settings-backup-imported-filters-skipped =
    { $n ->
        [one] Nie udało się dodać { $n } filtra.
        [few] Nie udało się dodać { $n } filtrów.
       *[other] Nie udało się dodać { $n } filtrów.
    }
settings-backup-imported-filters-failed = Nie udało się dodać filtrów kont { $accounts }.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] Zaimportowano z „{ $name }”. Dodaj { $accounts }, a potem zaimportuj ponownie, aby przywrócić podpisy tego konta.
        [few] Zaimportowano z „{ $name }”. Dodaj { $accounts }, a potem zaimportuj ponownie, aby przywrócić podpisy tych kont.
        [many] Zaimportowano z „{ $name }”. Dodaj { $accounts }, a potem zaimportuj ponownie, aby przywrócić podpisy tych kont.
       *[other] Zaimportowano z „{ $name }”. Dodaj { $accounts }, a potem zaimportuj ponownie, aby przywrócić podpisy tych kont.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by the
# separator below.
settings-backup-list = { $rest } i { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Zastąpić ustawienia?
settings-backup-replace = Zastąp
# { $name } is the file's name.
settings-backup-replace-detail = Twoje preferencje, reguły kolorów, inteligentne skrzynki, skróty, szybkie akcje i czynności przesunięcia zostaną zastąpione tymi z „{ $name }”.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Twoje preferencje, reguły kolorów, inteligentne skrzynki, skróty, szybkie akcje i czynności przesunięcia zostaną zastąpione tymi z „{ $name }”, podobnie jak podpisy, adresy i kolory etykiet kont { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] Konta { $accounts } nie ma na tym { -device }: dodaj je, a potem zaimportuj ponownie, aby przywrócić jego podpisy.
        [few] Kont { $accounts } nie ma na tym { -device }: dodaj je, a potem zaimportuj ponownie, aby przywrócić ich podpisy.
        [many] Kont { $accounts } nie ma na tym { -device }: dodaj je, a potem zaimportuj ponownie, aby przywrócić ich podpisy.
       *[other] Kont { $accounts } nie ma na tym { -device }: dodaj je, a potem zaimportuj ponownie, aby przywrócić ich podpisy.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Doda też konta { $accounts }, bez zalogowania: zaloguj się po zakończeniu.
settings-backup-replace-spaces =
    { $n ->
        [one] Jego { $n } przestrzeń zastąpi Twoje.
        [few] Jego { $n } przestrzenie zastąpią Twoje.
       *[other] Jego { $n } przestrzeni zastąpi Twoje.
    }
settings-backup-replace-templates =
    { $n ->
        [one] Doda { $n } szablon do twoich.
        [few] Doda { $n } szablony do twoich.
       *[other] Doda { $n } szablonów do twoich.
    }
settings-backup-replace-filters =
    { $n ->
        [one] Doda { $n } filtr do twoich.
        [few] Doda { $n } filtry do twoich.
       *[other] Doda { $n } filtrów do twoich.
    }
settings-backup-replace-filters-trash =
    { $n ->
        [one] { $n } z nich przenosi pocztę do kosza.
        [few] { $n } z nich przenoszą pocztę do kosza.
       *[other] { $n } z nich przenosi pocztę do kosza.
    }
