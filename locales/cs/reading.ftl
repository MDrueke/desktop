# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Hotovo
reading-delete = Smazat
reading-mark-done = Označit jako hotové
reading-snooze = Odložit
reading-star = Označit hvězdičkou
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = Přečtené
reading-word-unread = Nepřečtené
reading-word-move = Přesunout
reading-remove-star = Odebrat hvězdičku
reading-labels = Štítky
reading-tags = Značky
reading-move-to = Přesunout do
reading-move-to-trash = Přesunout do koše
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Zahodit koncept
reading-more-actions = Další akce
reading-back-to-list = Zpět na seznam
reading-toggle-list = Zobrazit nebo skrýt seznam zpráv
reading-edit-draft = Upravit koncept
reading-edit-draft-tip = Otevřít tento koncept v editoru
reading-previous-thread = Předchozí konverzace
reading-next-thread = Další konverzace

# The bar that finds words in the open conversation.
reading-find-placeholder = Hledat v této konverzaci
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } z { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } z { $total }+
reading-find-none = Žádné shody
reading-find-previous = Předchozí shoda
reading-find-next = Další shoda
reading-find-close = Zavřít
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = Zobrazit shody ve sbaleném textu

## A message's header

reading-reply-to-message = Odpovědět na tuto zprávu
reading-reply-all-to-message = Odpovědět všem na tuto zprávu
reading-forward-message = Přeposlat tuto zprávu
reading-text-size = Velikost textu
reading-message-actions = Další akce pro tuto zprávu
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Do: { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = komu: { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = { $n ->
        [one] komu: { $first }, { $second } a { $n } další
        [few] komu: { $first }, { $second } a { $n } další
        [many] komu: { $first }, { $second } a { $n } dalšího
       *[other] komu: { $first }, { $second } a { $n } dalších
    }
reading-to-you = komu: tobě
reading-to-undisclosed = komu: nezveřejnění příjemci
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = já
# The sender, when it is one of the user's own addresses without a name.
reading-me = Já

## The details card under a message's header

reading-field-from = Od
reading-field-to = Komu
reading-field-cc = Kopie
reading-field-reply-to = Odpovědět na
reading-field-date = Datum
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Od: { $value }
reading-copied-to = Komu: { $value }
reading-copied-cc = Kopie: { $value }
reading-copied-reply-to = Odpovědět na: { $value }
reading-copied-date = Datum: { $value }
# A pill beside the user's own address.
reading-you = Ty
reading-copied = Zkopírováno
reading-copy-all = Kopírovat vše
reading-copy-address = Kopírovat adresu
reading-copy-date = Kopírovat datum
reading-code = Ověřovací kód
reading-copy-code = Kopírovat kód

## Attachments

reading-quick-look = Rychlý náhled
reading-show-in-folder = Zobrazit ve složce
reading-add-to-calendar = Přidat do kalendáře
reading-event-all-day = Celý den
reading-event-range = { $start } – { $end }
reading-event-cancelled = Zrušeno
reading-event-join = Připojit se
reading-event-copy-phone = Kopírovat číslo
reading-saved = Uloženo
reading-save-ask = Uložit…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Uloženo do: { $folder }
reading-save-to = Uložit do: { $folder }
reading-save-all = Uložit vše
reading-save-picked = Uložit { $n }
reading-files-dragged = { $n ->
    [one] 1 soubor
    [few] { $n } soubory
    [many] { $n } souboru
   *[other] { $n } souborů
}
reading-save-all-to = Uložit vše do složky { $folder }
reading-drag-not-ready = { $name } se ještě stahuje. Za chvíli ho přetáhněte znovu.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = SOUBOR
reading-attachments-need-account = Přílohy vyžadují připojený účet.
reading-preview-failed = Náhled souboru se nepodařil: { $error }
reading-save-failed = Přílohu nešlo uložit: { $error }
reading-ask-save-failed = Nešlo se zeptat, kam uložit: { $error }
reading-download-failed = Přílohu nešlo získat: { $error }
reading-image-failed = Obrázek nešlo získat: { $error }
reading-open-not-what-it-says = Tato příloha není tím, za co ji vydává její název, a proto se neotevřela.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = Složka { $folder } neexistuje, takže se uložilo do Stažených souborů.

## The thread

reading-remove-label = Odebrat štítek
reading-remove-tag = Odebrat značku
reading-in-trash-own-server = V koši. Tvůj poštovní server to může po čase smazat.
reading-in-trash-gmail = V koši. Gmail to po 30 dnech smaže natrvalo.
reading-restore = Obnovit
reading-in-spam = Tato zpráva je ve spamu. Dávej pozor na její odkazy a přílohy.
reading-not-spam = Není spam
reading-unsubscribe = Odhlásit odběr
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Otevře { $host } v prohlížeči pro odhlášení odběru
reading-unsubscribe-opens-page = Otevře stránku seznamu v prohlížeči pro odhlášení odběru
reading-unsubscribe-prepares = Připraví e-mail pro odhlášení odběru, který odešleš
reading-unsubscribe-invalid = Adresa pro odhlášení odběru tohoto seznamu není platná.
reading-unsubscribe-busy = Dokonči nebo zavři rozepsané a pak znovu klikni na Odhlásit odběr.
reading-unsubscribe-asks = Požádá { $host } o odhlášení odběru bez otevření stránky
reading-unsubscribed = Odběr odhlášen
reading-unsubscribe-sent = Žádost o odhlášení odběru byla odeslána na { $host }.
reading-unsubscribe-refused = { $host } žádost nepřijal. Dalším kliknutím na Odhlásit odběr otevřeš jeho stránku.
reading-expand-all = Rozbalit vše
reading-collapse-all = Sbalit vše
# The button on a reply's quoted history.
reading-quoted-show = Zobrazit zkrácený obsah
reading-quoted-hide = Skrýt rozbalený obsah
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } zpráva mimo koš
        [few] { $n } zprávy mimo koš
        [many] { $n } zprávy mimo koš
       *[other] { $n } zpráv mimo koš
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } zpráva mimo spam
        [few] { $n } zprávy mimo spam
        [many] { $n } zprávy mimo spam
       *[other] { $n } zpráv mimo spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } smazaná zpráva
        [few] { $n } smazané zprávy
        [many] { $n } smazané zprávy
       *[other] { $n } smazaných zpráv
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } zpráva ve spamu
        [few] { $n } zprávy ve spamu
        [many] { $n } zprávy ve spamu
       *[other] { $n } zpráv ve spamu
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } zpráva v koši nebo ve spamu
        [few] { $n } zprávy v koši nebo ve spamu
        [many] { $n } zprávy v koši nebo ve spamu
       *[other] { $n } zpráv v koši nebo ve spamu
    }
reading-aside-show = Zobrazit
reading-message-deleted = Smazáno
reading-message-in-spam = Ve spamu
reading-message-draft = Koncept
reading-aside-hide = Skrýt
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } skrytá zpráva
        [few] { $n } skryté zprávy
        [many] { $n } skryté zprávy
       *[other] { $n } skrytých zpráv
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = od: { $names }
reading-senders-two = { $a } a { $b }
reading-senders-three = { $a }, { $b } a { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } a { $n } další
        [few] { $a }, { $b } a { $n } další
        [many] { $a }, { $b } a { $n } dalšího
       *[other] { $a }, { $b } a { $n } dalších
    }

## A message's body

reading-long-message = Tato zpráva je dlouhá, takže se zbytek nezobrazuje.
reading-show-whole-message = Zobrazit celou zprávu
reading-images-hidden = Vzdálené obrázky jsou skryté kvůli ochraně tvého soukromí.
reading-load-images = Načíst obrázky
reading-images-off = Obrázky jsou v zobrazení čtečky skryté.
reading-show-images = Zobrazit obrázky
reading-images-shown = Obrázky jsou v zobrazení čtečky zobrazené.
reading-hide-images = Skrýt obrázky
reading-images-always-from = Vždy od { $sender }
reading-images-unverified = Nimbra nemohla ověřit tohoto odesílatele.
reading-images-failed = Tento e-mail neprošel kontrolou svého odesílatele, takže se jeho obrázky nenačtou automaticky.
# An image that is not shown, with its description.
reading-image-alt = Obrázek: { $alt }
reading-no-content = Žádný obsah
reading-load-failed = Tuto zprávu nešlo načíst.
reading-message-gone = Tato zpráva už na serveru není.
reading-show-failed = Tuto zprávu nešlo zobrazit.
reading-try-again = Zkusit znovu
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Shrnutí
reading-brief-from =
    { $n ->
        [one] z { $n } zprávy
        [few] z { $n } zpráv
        [many] z { $n } zprávy
       *[other] z { $n } zpráv
    }

## Notices

reading-no-html = Tato zpráva nemá verzi HTML k zobrazení.
reading-original-unavailable = Původní zobrazení není v tomto systému k dispozici.
reading-still-loading = Zpráva se ještě načítá. Zkus to za chvíli znovu.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Vytištěno z Nimbry { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Konverzace · { $n } zpráva
        [few] Konverzace · { $n } zprávy
        [many] Konverzace · { $n } zprávy
       *[other] Konverzace · { $n } zpráv
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Zpráva { $place } z { $n }
reading-print-message = Zpráva
reading-print-no-subject = (bez předmětu)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = komu: { $names }
reading-print-cc = kopie: { $names }
reading-print-opened-pdf = Tahle plocha nemá dialog tisku, a tak se otevřelo PDF. Vytiskni ho odtamtud.
reading-print-failed = Stránky se nepodařilo připravit k tisku. Zkus to za chvíli znovu.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Tato zpráva je příliš velká, aby se tu dala zobrazit.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } kB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Podepsáno
reading-smime-signed-encrypted = Podepsáno a zašifrováno
reading-smime-unverified = Podpis neověřen
reading-smime-mismatch = Podepisující nesouhlasí
reading-smime-invalid = Neplatný podpis
reading-smime-encrypted = Zašifrováno
reading-smime-locked = Nelze dešifrovat
reading-smime-trusted-detail = Podpis je platný a jeho certifikát je důvěryhodný. Zpráva se od podepsání nezměnila.
reading-smime-unverified-detail = Podpis je platný, ale jeho certifikát pochází od autority, která na { $os ->
        [macos] tomto Macu
        [windows] tomto PC
       *[linux] tomto počítači
    } není důvěryhodná.
reading-smime-mismatch-detail = Podpis je platný, ale jeho certifikát patří k jiné adrese, než je adresa odesílatele.
reading-smime-invalid-detail = Zpráva se po podepsání změnila, nebo je podpis poškozený.
reading-smime-encrypted-detail = Tato zpráva byla zašifrována pro tebe a dešifrována na { $os ->
        [macos] tomto Macu
        [windows] tomto PC
       *[linux] tomto počítači
    }.
reading-smime-locked-detail = Tato zpráva je zašifrovaná pro certifikát, který na { $os ->
        [macos] tomto Macu
        [windows] tomto PC
       *[linux] tomto počítači
    } není. Importuj ho v Nastavení a zprávu si přečteš.
reading-openpgp-unverified = Podepsáno, klíč neověřen
reading-openpgp-trusted-detail = Podpis je platný a tento klíč OpenPGP máš ověřený. Zpráva se od podepsání nezměnila.
reading-openpgp-unverified-detail = Podpis je platný. Pro jistotu, že klíč patří odesílateli, s ním porovnej otisk klíče a pak klíč v Nastavení označ jako ověřený.
reading-openpgp-mismatch-detail = Podpis je platný, ale jeho klíč OpenPGP patří k jiné adrese, než je adresa odesílatele.
reading-openpgp-locked-detail = Tato zpráva je zašifrovaná pomocí OpenPGP. Přidej svůj klíč OpenPGP v Nastavení a zprávu si přečteš.
reading-openpgp-changed = Klíč OpenPGP pro { $address } se změnil. Než mu budeš důvěřovat, ověř si s majitelem, že nový otisk je jeho.
reading-openpgp-changed-before = Dříve: { $fingerprint }
reading-openpgp-changed-now = Nyní: { $fingerprint }
reading-openpgp-attached-key = K této zprávě je přiložený klíč OpenPGP. Přidej ho a budeš moct jeho majiteli psát šifrovaně.
reading-openpgp-add-key = Přidat klíč
reading-openpgp-key-added = Klíč OpenPGP pro { $address } je přidaný.
reading-openpgp-key-not-added = Ten klíč se nepodařilo přidat.

reading-view-eml = Zobrazit zdroj
reading-source-title = Zdroj zprávy
reading-source-tab-full = Celá zpráva
reading-source-tab-headers = Hlavičky
reading-source-copy-eml = Kopírovat zdroj
reading-source-copy-headers = Kopírovat hlavičky
reading-source-save-eml = Uložit zdroj
reading-source-loading = Načítání zdroje…
reading-source-unavailable = Zdroj této zprávy není k dispozici.
reading-source-failed = Nepodařilo se načíst zdroj: { $error }
reading-source-truncated = Zobrazuje se prvních 256 KB pro plynulé prohlížení. Pro celou zprávu použij Kopírovat zdroj nebo Uložit zdroj.
reading-source-too-large = Tato zpráva je větší než 10 MB, proto nebyla zkopírována do schránky. Použij raději Uložit zdroj.
reading-source-copied = Zdroj zkopírován
reading-source-saved = Uloženo: { $name }
notes-add = Přidat poznámku
notes-edit = Upravit poznámku
notes-placeholder = Napiš si poznámku…
notes-save = Uložit poznámku
notes-delete = Smazat poznámku
notes-deleted = Poznámka smazána


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = Odpovědět později
reply-later-remove = Odebrat z Odpovědět později
reply-later-added = { $n ->
    [one] Přidáno do Odpovědět později
    [few] { $n } přidány do Odpovědět později
    [many] { $n } přidáno do Odpovědět později
   *[other] { $n } přidáno do Odpovědět později
}
reply-later-removed = { $n ->
    [one] Odebráno z Odpovědět později
    [few] { $n } odebrány z Odpovědět později
    [many] { $n } odebráno z Odpovědět později
   *[other] { $n } odebráno z Odpovědět později
}
# Over the pile's list.
reply-later-count = { $n ->
    [one] 1 k odpovědi
    [few] { $n } k odpovědi
    [many] { $n } k odpovědi
   *[other] { $n } k odpovědi
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = Odpovídat popořadě
reply-later-skip = Přeskočit
reply-later-stop = Zastavit
reply-later-all-answered = Vše zodpovězeno
reply-later-empty-title = Nic k odpovědi
reply-later-empty-line = Konverzace, které dáš do Odpovědět později, čekají tady.

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = Zpráva od { $sender }, { $when }
reading-message-draft-a11y = Koncept od { $sender }, { $when }
reading-attachments-a11y = Přílohy
reading-more-files = +{ $n } další
reading-more-files-a11y =
    { $n ->
        [one] Zobrazit { $n } další přílohu
        [few] Zobrazit { $n } další přílohy
        [many] Zobrazit { $n } další přílohy
       *[other] Zobrazit { $n } dalších příloh
    }
reading-labels-a11y = Štítky

reading-also-in = Také v { $accounts }

screener-ask = { $name } ti píše poprvé. Přijímat poštu od tohoto odesílatele?
screener-yes = Přijmout
screener-no = Blokovat
screener-yes-tip = Přijmout: pošta od tohoto odesílatele půjde do doručené pošty
screener-no-tip = Blokovat: pošta od tohoto odesílatele půjde do Blokovaných
screener-let-in = { $name } ti teď může psát
screener-offline = Jsi offline. Zablokování odesílatele vyžaduje připojení.
screener-not-saved = Toto nastavení se nepodařilo změnit.
scam-careful = Dávej si na tento e-mail pozor.
scam-title = Tato zpráva může být podvod
scam-title-company = Toto nemusí být od { $company }
scam-look-alike = Zpráva přišla z { $domain }. Podobá se to { $like }, ale je to jiný web.
scam-name-in-domain = Zpráva přišla z { $domain }. Používá to název { $like }, ale je to jiný web.
scam-other-ending = Zpráva přišla z { $domain }, ne z { $like }.
scam-claims-company = Jméno odesílatele je „{ $name }“, ale zpráva přišla z { $domain }.
scam-personal-mailbox = Jméno odesílatele je „{ $name }“, ale zpráva přišla z osobní schránky { $address }.
scam-unreadable-sender = Jméno odesílatele je „{ $name }“, ale jeho adresu nelze přečíst.
scam-hosted-page = Odkaz vede na { $opens }, službu, kde si může stránku vytvořit kdokoli.
scam-link-mismatch = Odkaz ukazuje { $shown }, ale otevře { $opens }.
scam-link-look-alike = Odkaz ukazuje { $shown }, ale otevře { $opens }, což jen vypadá jako stejný web.
scam-opens-look-alike = Odkaz otevře { $opens }, což má vypadat jako { $like }.
scam-number-link = Odkaz otevře pouhou číselnou adresu { $opens }.
scam-known-name = { $name } obvykle píše z { $usual }, ne z { $address }.
scam-failed-checks = Zpráva tvrdí, že je z { $domain }, ale neprošla kontrolami, které by to potvrdily.
scam-address-in-name = Jméno odesílatele ukazuje e-mailovou adresu, která není jeho: { $name }.
scam-risky-file = Soubor { $name } by mohl poškodit tvůj počítač.
scam-replies-elsewhere = Odpovědi jdou na jinou adresu, { $address }.
scam-first-from-domain = Z { $domain } ti pošta obvykle nechodí.
scam-nameless = Zpráva přišla z { $domain }, ale její odkazy vedou na { $opens } a text nezmiňuje ani jedno.
scam-hidden-text = Zpráva skrývá spoustu textu, což je trik, jak projít spamovými filtry.
scam-impossible-address = Adresa odesílatele { $address } nemůže být skutečná.
scam-odd-letters = V „{ $text }“ jsou skrytá neviditelná nebo zaměnitelná písmena.
scam-your-name = Jméno odesílatele ukazuje { $name }, což je tvoje, ale zpráva přišla odjinud.
scam-mailbox-notice = Zpráva se týká tvé schránky, ale nic nedokládá, že ji poslal tvůj poskytovatel e-mailu.
scam-greets-by-address = Zpráva tě oslovuje e-mailovou adresou, ne jménem.
scam-only-picture = Zpráva je jen obrázek a nic nedokládá, kdo ji poslal.
scam-to-spam = Přesunout do spamu
scam-trust = Důvěřovat odesílateli
scam-link-title = Tento odkaz vede jinam
scam-link-detail = Text uvádí { $shown }, ale odkaz otevře { $opens }.
scam-link-stay = Neotevírat
scam-link-open = Přesto otevřít

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = Historie: { $name }
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = Zobrazit vše
reading-person-none = Žádné další konverzace
reading-person-about = O odesílateli
reading-person-count =
    { $n ->
        [one] { $n } další konverzace
        [few] { $n } další konverzace
       *[other] { $n } dalších konverzací
    }
reading-person-count-over = Více než { $n } dalších konverzací
reading-person-show-in = Vždy zobrazit v
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }: { $text }
