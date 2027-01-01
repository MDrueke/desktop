# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = INTELIGENTNE SKRZYNKI
smart-new = Nowa inteligentna skrzynka
smart-edit = Edytuj inteligentną skrzynkę…
smart-delete = Usuń inteligentną skrzynkę

smart-title-new = Nowa inteligentna skrzynka
smart-title-edit = Edytuj inteligentną skrzynkę
smart-name = Nazwa
smart-name-hint = Nazwa inteligentnej skrzynki
# Before and after the choice between any and all.
smart-match-before = Zawiera wiadomości spełniające
smart-match-after = z następujących warunków:
smart-match = Ile warunków musi być spełnionych
smart-any = dowolny
smart-all = każdy
smart-field = Co sprawdza warunek
smart-how = Jak ma pasować
smart-value = Wartość
smart-value-hint = Wartość
smart-choose = Wybierz…
# After a number of days.
smart-days = dni
smart-condition-a11y = Warunek { $n }
smart-remove = Usuń warunek { $n }
smart-add = Dodaj warunek
smart-include-trash = Uwzględnij wiadomości z Kosza
smart-include-sent = Uwzględnij wiadomości z Wysłanych
smart-save = Zapisz
smart-too-long = To za dużo jak na jedno wyszukiwanie. Usuń warunek lub skróć któryś z nich.

## Settings › Smart mailboxes

settings-tab-smart = Inteligentne skrzynki
settings-smart-what = Pokazuje wiadomości spełniające jej warunki, gdziekolwiek są. Nic nie jest przenoszone.
settings-smart-none = Brak inteligentnych skrzynek
settings-smart-how = Aby utworzyć skrzynkę, wybierz Nowa inteligentna skrzynka lub naciśnij + na pasku bocznym.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Dowolny z: { $conditions }
settings-smart-all = Każdy z: { $conditions }
settings-smart-delete-detail = Wiadomości, które pokazuje, zostają tam, gdzie są.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Importuj z Apple Mail
smart-import-what = Przenosi inteligentne skrzynki, które masz w programie Mail na tym Macu.
smart-import-choose = Importuj…
# The button of the window a file is chosen in.
smart-import-prompt = Importuj
smart-imported = { $n ->
    [one] Zaimportowano inteligentną skrzynkę z Apple Mail.
    [few] Zaimportowano { $n } inteligentne skrzynki z Apple Mail.
    [many] Zaimportowano { $n } inteligentnych skrzynek z Apple Mail.
   *[other] Zaimportowano { $n } inteligentnej skrzynki z Apple Mail.
}
smart-import-none = Apple Mail nie ma inteligentnej skrzynki, której by tu już nie było.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Pominięto z powodu warunku, którego Nimbra nie ma: { $names }.
smart-import-unreadable = Ten plik nie zawiera inteligentnych skrzynek Apple Mail. Wybierz SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Wybierz SyncedSmartMailboxes.plist w ~/Library/Mail/V10/MailData. Folder Library jest ukryty: naciśnij ⇧⌘G i wpisz ścieżkę.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = To kopia przechowywana w iCloud, która może być nieco opóźniona. Aby użyć zamiast niej własnego pliku programu Mail, wybierz go.
smart-import-file = Wybierz plik…

## What a condition looks at

smart-field-message = Cała wiadomość
smart-field-from = Nadawca
smart-field-recipient = Dowolny odbiorca
smart-field-subject = Temat
smart-field-received = Data otrzymania
smart-field-account = Konto
smart-field-flagged = Wiadomość z gwiazdką
smart-field-unflagged = Wiadomość bez gwiazdki
smart-field-read = Wiadomość przeczytana
smart-field-unread = Wiadomość nieprzeczytana
smart-field-in-mailbox = Wiadomość w skrzynce
smart-field-not-in-mailbox = Wiadomość poza skrzynką
smart-field-attachments = Zawiera załączniki
smart-field-attachment-name = Nazwa załącznika

## How it matches

smart-how-contains = zawiera
smart-how-contains-not = nie zawiera
smart-how-begins = zaczyna się od
smart-how-ends = kończy się na
smart-how-is = to
smart-how-is-not = to nie
smart-how-today = to dzisiaj
smart-how-within = w ciągu ostatnich
smart-how-not-within = nie w ciągu ostatnich
