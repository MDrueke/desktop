# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Vybráno vše: { $n }
# Some threads are picked; { $n } is how many.
list-selected = Vybráno: { $n }
list-select-all = Vybrat vše
list-clear-selection = Zrušit výběr
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Vybrána první { $count } konverzace.
        [few] Vybrány první { $count } konverzace.
        [many] Vybráno prvních { $count } konverzace.
       *[other] Vybráno prvních { $count } konverzací.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } vybraná konverzace
        [few] { $n } vybrané konverzace
        [many] { $n } vybrané konverzace
       *[other] { $n } vybraných konverzací
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Označit jako hotové
list-move-to-inbox = Přesunout do doručené pošty
list-read-or-unread = Přečtené nebo nepřečtené
list-star = Hvězdička
list-label = Štítek
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Přijato
list-move-to = Přesunout do
list-snooze = Odložit
list-spam = Spam
list-trash = Koš
list-select = Vybrat
list-deselect = Zrušit výběr
list-saving-to-drafts = Ukládání do konceptů
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Uloženo místně, čeká na synchronizaci
list-scheduled-to-send = Naplánováno k odeslání
list-remind-if-no-reply = Připomenout, když do 3 dnů nikdo neodpoví

## Pull to refresh

list-pull-to-refresh = Táhni pro obnovení
list-release-to-refresh = Pusť pro obnovení
list-checking-for-mail = Kontrola pošty…
# Shown when a refresh has finished.
list-pull-done = Hotovo

## The list's header

# Filter: every thread.
list-filter-all = Vše
# Filter: unread threads only.
list-filter-unread = Nepřečtené
list-filter-needs-reply = Vyžaduje odpověď
list-compose = Napsat
list-new-message = Nová zpráva

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Ve schránce { $mailbox } není nic nepřečteného
list-empty-unread-line = Přečtené zprávy tu pořád zůstávají.
list-empty-search-title = Žádné výsledky
# { $query } is what was searched for.
list-empty-search-line = „{ $query }“ nic neodpovídá.
list-search-for = Výsledky pro „{ $query }“
list-create-filter = Vytvořit filtr
list-search-count =
    { $n ->
        [one] { $count } výsledek
        [few] { $count } výsledky
        [many] { $count } výsledku
       *[other] { $count } výsledků
    }
list-search-about =
    { $n ->
        [one] Přibližně { $count } výsledek
        [few] Přibližně { $count } výsledky
        [many] Přibližně { $count } výsledku
       *[other] Přibližně { $count } výsledků
    }
list-empty-unlisted-title = Ještě tu není vše
list-empty-unlisted-line = Zbytek nešlo zkontrolovat. Načti znovu a zkus to ještě jednou.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = Ve schránce { $mailbox } nic není
list-empty-snoozed-line = Stiskni H na konverzaci a odlož ji na později.
new-senders-show-all = Zobrazit vše ({ $n })
list-empty-screener-title = Nikdo nečeká
list-empty-screener-line = Pošta od lidí, které neznáš, tu čeká na tvou odpověď.
list-empty-scheduled-line = Zprávy odeslané později tu čekají, než odejdou.
list-empty-reminders-line = Stiskni H a vyber „Připomenout, když nikdo neodpoví“ a dostaneš upozornění, když se nikdo neozve.
list-empty-line = Konverzace se zobrazí tady.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Nic nepřečteného.
        [one] { $count } nepřečtená konverzace.
        [few] { $count } nepřečtené konverzace.
        [many] { $count } nepřečtené konverzace.
       *[other] { $count } nepřečtených konverzací.
    }
list-idle-drafts-line = Rozepsané zprávy tu čekají, dokud je neodešleš.
# Beside the J and K keys: they move through the list.
list-idle-move = Procházet
# Beside the Return key: it opens the conversation.
list-idle-open = Otevřít

## Inbox Zero

list-inbox-zero = Inbox Zero.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Stiskni
list-undo-after = pro vrácení
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Naplánované
list-mailbox-trash = Koš
list-mailbox-spam = Spam
list-mailbox-inbox = Doručená pošta
list-mailbox-drafts = Koncepty
list-mailbox-sent = Odeslané
list-mailbox-done = Hotovo

## The list's sections

list-section-senders = NOVÍ ODESÍLATELÉ
list-section-starred = S HVĚZDIČKOU
list-section-rest = VŠE OSTATNÍ

## Dragging threads

list-drag-other-account = Tyto konverzace patří k jinému účtu a tento je nemůže přijmout.
list-drag-already-in-inbox = Už je v doručené poště.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Já

## Screen readers

list-filters-a11y = Filtr
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Nepřečtené
list-row-starred-a11y = S hvězdičkou
list-row-draft = Koncept
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } a { $n } další
        [few] { $sender } a { $n } další
        [many] { $sender } a { $n } dalších
       *[other] { $sender } a { $n } dalších
    }
list-row-snoozed-a11y = Odloženo do { $when }
list-row-reminder-a11y = Vrátí se { $when }, pokud nikdo neodpoví
list-row-messages-a11y =
    { $n ->
        [one] { $n } zpráva
        [few] { $n } zprávy
        [many] { $n } zprávy
       *[other] { $n } zpráv
    }
list-row-group-a11y = Skupina
list-group-count-more-a11y = { $n } nebo více
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Zpět do doručené pošty
list-group-done-title =
    { $n ->
        [one] Označit { $n } konverzaci jako hotovou?
        [few] Označit { $n } konverzace jako hotové?
        [many] Označit { $n } konverzace jako hotové?
       *[other] Označit { $n } konverzací jako hotové?
    }
list-group-trash-title =
    { $n ->
        [one] Přesunout { $n } konverzaci do koše?
        [few] Přesunout { $n } konverzace do koše?
        [many] Přesunout { $n } konverzace do koše?
       *[other] Přesunout { $n } konverzací do koše?
    }
list-group-ask-starred = S hvězdičkou: { $n }.
list-group-ask-older = Starší konverzace s tímto odesílatelem zůstanou.
list-row-invite-a11y = Pozvánka
list-row-attachments-a11y = Přílohy
list-row-note-a11y = Poznámka: { $note }
list-loading-a11y = Načítání pošty
list-loading-more-a11y = Načítání dalších konverzací

list-duplicate-also-in = Také v { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Všechny soubory
files-kind-image = Obrázky
files-kind-pdf = PDF
files-kind-document = Dokumenty
files-kind-sheet = Tabulky
files-kind-slides = Prezentace
files-kind-video = Videa
files-kind-audio = Zvuk
files-kind-archive = Soubory ZIP
files-kind-invite = Pozvánky
files-kind-code = Kód
files-kind-other = Ostatní soubory
files-anyone = Kdokoli
files-you = Já
files-find = Najít soubor
files-kinds-a11y = Typ souboru
files-senders-a11y = Odesílatel
files-since = Soubory od { $date }
files-everything = Všechny soubory
files-kept = Soubory z uchované pošty každého účtu
files-keep-more = Uchovat starší poštu
files-downloading = Starší pošta se ještě stahuje.
files-empty = Zatím žádné soubory
files-empty-line = Tvoje odeslané a přijaté soubory.
files-empty-match = Žádné odpovídající soubory
files-show-all = Zobrazit všechny soubory
files-save-all = Uložit vše
files-clear = Zrušit
files-picked = { $n ->
    [one] Vybrán 1 soubor
    [few] Vybrány { $n } soubory
    [many] Vybráno { $n } souboru
   *[other] Vybráno { $n } souborů
}
files-saved = { $n ->
    [one] 1 soubor uložen do složky { $folder }.
    [few] { $n } soubory uloženy do složky { $folder }.
    [many] { $n } souboru uloženo do složky { $folder }.
   *[other] { $n } souborů uloženo do složky { $folder }.
}
