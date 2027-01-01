# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Nová zpráva
compose-reply = Odpověď
compose-pill-draft = Koncept

# Fields
compose-from = Od
compose-from-tip = Odeslat z jiné adresy
compose-add-account = Přidat účet
compose-to = Komu
compose-cc = Kopie
compose-bcc = Skrytá kopie
compose-subject = Předmět
compose-body-placeholder = Napiš zprávu…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Kopie a skrytá
compose-add-cc-bcc = Přidat kopii a skrytou kopii
compose-hide-cc-bcc = Skrýt kopii a skrytou kopii
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = Zobrazit pole adres
compose-hide-addresses = Skrýt pole adres
compose-moving-attachments = Přesouvání příloh…

# The formatting toolbar (tooltips).
compose-format-bold = Tučné
compose-format-italic = Kurzíva
compose-format-underline = Podtržené
compose-format-link = Odkaz
compose-format-bullets = Seznam s odrážkami
compose-format-numbers = Číslovaný seznam
compose-format-quote = Citace
compose-format-clear = Vymazat formátování

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Vysunout
compose-dock = Pod konverzaci
compose-open-window = Otevřít ve vlastním okně
compose-close = Zavřít
compose-back-into-window = Zpět do okna

# Attachments
compose-attach = Přiložit
compose-attach-files = Přiložit soubory
compose-preview-file = Náhled
compose-remove-file = Odstranit
compose-files-fold = Zobrazit jeden řádek
compose-files-unfold = Zobrazit všechny přílohy
compose-no-folders = Složky nelze přiložit. Nejdřív je zabal do ZIP.
compose-too-large = Přílohy mohou mít celkem 25 MB.
compose-paste-picture-failed = Obrázek se nepodařilo vložit.
compose-paste-file-failed = Zkopírovaný soubor se nepodařilo přečíst.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Odesílání…
compose-status-saving = Ukládání…
compose-status-saved = Uloženo do konceptů
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = Uloženo místně
compose-status-sample = Ukázkový režim: nic se neodešle.
# The account it would be sent from is signed out.
compose-status-signed-out = Pro odeslání se přihlas znovu.
compose-status-drop = Přetáhni sem soubory a přilož je.
compose-discard-draft = Zahodit koncept
compose-send-later = Odeslat později
compose-send-later-tip = Odešle se z { $os ->
        [macos] tohoto Macu
        [windows] tohoto PC
       *[linux] tohoto počítače
    }, dokud Nimbra běží
compose-send = Odeslat

# Asked when a composer with something written is closed.
compose-save-title = Uložit tento koncept?
compose-save-detail = Nech si ho v konceptech a dokonči později, nebo napsané zahoď.
compose-discard = Zahodit
compose-cancel = Zrušit
compose-save-draft = Uložit koncept

# Notices and errors
compose-draft-discarded = Koncept zahozen
compose-draft-saved = Koncept uložen
compose-desk-busy = Nejdřív dokonči zprávu v tom okně a pak tuto vrať zpět.
compose-not-connected = Tento účet ještě není připojený. Zkus to za chvíli znovu.
compose-sample-mode-drafts = Ukázkový režim: koncepty se neukládají.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = Koncept nebyl uložen: { $error }
compose-not-deleted = Koncept nebyl smazán: { $error }
compose-from-not-changed = Odesílatel nebyl změněn: přílohy nešlo načíst ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = „{ $subject }“ vyžaduje pozornost: { $error }
compose-still-saving = Koncept se ještě ukládá. Zkus to za chvíli znovu.
compose-draft-deleted-elsewhere = Tento koncept byl smazán z jiného zařízení. Piš dál a uloží se jako nový koncept.
compose-draft-gone-on-send = Neodesláno: tento koncept byl odeslán nebo smazán z jiného zařízení. Odešli znovu a odejde jako nová zpráva.
compose-sent-elsewhere = Tato zpráva už byla odeslána z jiného zařízení. Piš dál a změny se uloží jako nový koncept.
compose-forwarded-gone = Přeposílaná zpráva už na serveru není, takže její přílohy byly odebrány. Odešli zprávu bez nich, nebo ji přepošli znovu z místa, kde je teď.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Vlož nebo napiš HTML podpisu
compose-editor-signature-tip = Vybrat podpis
compose-editor-quote-remove = Odebrat citaci
compose-editor-signature-add = Přidat podpis
compose-editor-signature-edited = Upraveno
compose-editor-quote-tip = Zobrazit citovanou zprávu
compose-editor-label = Zpráva
compose-editor-link-placeholder = Vlož nebo napiš odkaz a stiskni Enter
compose-smime-sign = Podepsat tvým certifikátem
compose-smime-signed = Podepsáno tvým certifikátem
compose-smime-encrypt = Šifrovat
compose-smime-encrypted = Zašifrováno pro příjemce
compose-smime-no-certificate = Tato zpráva má být podepsaná nebo zašifrovaná, ale tento účet nemá na { $os ->
        [macos] tomto Macu
        [windows] tomto PC
       *[linux] tomto počítači
    } žádný certifikát. Vypni obojí, nebo importuj certifikát v Nastavení.
compose-smime-missing =
    { $count ->
        [one] Pro { $addresses } nelze šifrovat: pro tuto adresu zatím není žádný certifikát. Přinese ho podepsaná zpráva z této adresy.
        [few] Pro { $addresses } nelze šifrovat: pro tyto adresy zatím nejsou žádné certifikáty. Přinese je podepsaná zpráva z každé z nich.
        [many] Pro { $addresses } nelze šifrovat: pro tyto adresy zatím nejsou žádné certifikáty. Přinese je podepsaná zpráva z každé z nich.
       *[other] Pro { $addresses } nelze šifrovat: pro tyto adresy zatím nejsou žádné certifikáty. Přinese je podepsaná zpráva z každé z nich.
    }
compose-openpgp-sign = Podepsat tvým klíčem OpenPGP
compose-openpgp-signed = Podepsáno tvým klíčem OpenPGP
compose-openpgp-attach-key = Přiložit můj veřejný klíč
compose-openpgp-key-attached = Tvůj veřejný klíč je přiložen
compose-openpgp-key-not-attached = Tvůj veřejný klíč se nepodařilo přiložit.
compose-openpgp-no-key = Tato zpráva má být podepsaná nebo zašifrovaná, ale tento účet nemá na { $os ->
        [macos] tomto Macu
        [windows] tomto PC
       *[linux] tomto počítači
    } žádný klíč OpenPGP. Vypni obojí, nebo přidej klíč v Nastavení.
compose-openpgp-missing =
    { $count ->
        [one] Pro { $addresses } nelze šifrovat: pro tuto adresu zatím není žádný klíč OpenPGP.
        [few] Pro { $addresses } nelze šifrovat: pro tyto adresy zatím nejsou žádné klíče OpenPGP.
        [many] Pro { $addresses } nelze šifrovat: pro tyto adresy zatím nejsou žádné klíče OpenPGP.
       *[other] Pro { $addresses } nelze šifrovat: pro tyto adresy zatím nejsou žádné klíče OpenPGP.
    }
compose-openpgp-find =
    { $count ->
        [one] Najít klíč
        [few] Najít klíče
        [many] Najít klíče
       *[other] Najít klíče
    }
compose-openpgp-finding =
    { $count ->
        [one] Hledám klíč…
        [few] Hledám klíče…
        [many] Hledám klíče…
       *[other] Hledám klíče…
    }
compose-openpgp-none-on-domain =
    { $count ->
        [one] Doména této adresy klíč nezveřejňuje. Můžeš hledat na keys.openpgp.org, který se pak dozví, čí klíč hledáš.
        [few] Domény těchto adres klíče nezveřejňují. Můžeš hledat na keys.openpgp.org, který se pak dozví, čí klíče hledáš.
        [many] Domény těchto adres klíče nezveřejňují. Můžeš hledat na keys.openpgp.org, který se pak dozví, čí klíče hledáš.
       *[other] Domény těchto adres klíče nezveřejňují. Můžeš hledat na keys.openpgp.org, který se pak dozví, čí klíče hledáš.
    }
compose-openpgp-none-on-server =
    { $count ->
        [one] Ani keys.openpgp.org pro tuto adresu nemá žádný klíč. Popros majitele, ať ti klíč pošle, nebo vypni Šifrovat.
        [few] Ani keys.openpgp.org pro tyto adresy nemá žádné klíče. Popros majitele, ať ti klíče pošlou, nebo vypni Šifrovat.
        [many] Ani keys.openpgp.org pro tyto adresy nemá žádné klíče. Popros majitele, ať ti klíče pošlou, nebo vypni Šifrovat.
       *[other] Ani keys.openpgp.org pro tyto adresy nemá žádné klíče. Popros majitele, ať ti klíče pošlou, nebo vypni Šifrovat.
    }
compose-openpgp-search-server = Hledat na keys.openpgp.org
compose-openpgp-search-failed = Hledání se nepovedlo: { $error }
compose-openpgp-found = Klíče jsou nalezené. Teď můžeš zprávu poslat zašifrovanou.
compose-format-undo = Zpět
compose-format-redo = Znovu
compose-format-font = Písmo
compose-format-size = Velikost
compose-format-strikethrough = Přeškrtnutí
compose-format-color = Barva textu
compose-format-align = Zarovnání
compose-format-outdent = Zmenšit odsazení
compose-format-indent = Zvětšit odsazení
compose-font-sans = Bezpatkové
compose-font-serif = Patkové
compose-font-fixed = Pevná šířka
compose-font-wide = Široké
compose-font-narrow = Úzké
compose-size-small = Malé
compose-size-normal = Normální
compose-size-large = Velké
compose-size-huge = Obrovské
compose-color-background = Barva pozadí
compose-color-text = Barva textu
compose-color-default = Výchozí barva
compose-align-left = Zarovnat vlevo
compose-align-center = Na střed
compose-align-right = Zarovnat vpravo
compose-editor-link-go = Přejít na odkaz:
compose-editor-link-change = Změnit
compose-editor-link-remove = Odstranit
compose-image-small = Malý
compose-image-fit = Přizpůsobit
compose-image-original = Původní velikost
compose-image-full = Celá šířka
compose-image-beside = Vedle textu
compose-image-inline = V textu
compose-image-alt = Alternativní text
compose-image-alt-edit = Upravit alternativní text
compose-image-alt-placeholder = Popiš obrázek pro ty, kdo ho nevidí
compose-image-remove = Odstranit
compose-forgot-attachment = Píšeš „{ $word }“, ale nic není přiloženo. Chceš přiložit soubory?
compose-forgot-subject = Tato zpráva nemá předmět.
compose-add-subject = Přidat předmět
compose-send-anyway = Přesto odeslat
compose-attachment-words = v příloze, přiložen*, přikládám, příloha, přílohu, přílohy, attached, attachment
compose-answer-reply = Odpovědět
compose-answer-reply-all = Odpovědět všem
compose-answer-forward = Přeposlat
compose-answer-tip = Odpovědět, odpovědět všem, nebo přeposlat

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = Zpráva
compose-toolbar-a11y = Formátování
compose-remove-recipient-a11y = Odstranit { $address }
compose-attachments-a11y = Přílohy
compose-suggestions-a11y = Návrhy
compose-signature-a11y = Podpis
compose-quoted-a11y = Citovaná zpráva
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position } z { $count }
compose-suggestion-address-a11y = { $address }, { $position } z { $count }

compose-editor-quote-failed = Náhled není k dispozici. Citace se odešle.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Šablony
compose-templates-search = Hledat šablony
compose-templates-none = Žádné uložené šablony
compose-templates-none-yet = Zatím žádné šablony. Vytvoř ji pomocí „Nová šablona“ v Nastavení › Psaní, nebo pomocí „Uložit jako šablonu“ při psaní zprávy.
compose-templates-save = Uložit jako šablonu…
compose-templates-manage = Spravovat šablony…
compose-templates-save-title = Uložit jako šablonu
compose-templates-save-detail = Uloží předmět a text zprávy. Příjemci, přílohy, podpis a citovaný text se neukládají.
compose-templates-name = Název šablony
# The name a template gets when none is typed.
compose-templates-untitled = Bez názvu
compose-templates-replace = Nahradit
compose-templates-do-save = Uložit
compose-templates-replaces = Šablona s tímto názvem už existuje. Nahradit ji?
# Under the name field until a name already used is typed.
compose-templates-replace-how = Chceš-li nahradit existující šablonu, zadej její název.
compose-templates-saved = Uloženo jako šablona „{ $name }“
compose-templates-empty = Napiš něco do zprávy, abys ji mohl uložit jako šablonu.
compose-templates-too-large = Na šablonu je to moc velké. Odeber obrázek a zkus to znovu.
compose-templates-full = Šablon může být nejvýš { $n }. Nějakou smaž v Nastavení › Psaní.
compose-templates-no-room = Pro šablony už není místo. Smaž některou v Nastavení › Psaní.
compose-templates-taken = Šablona s tímto názvem už existuje.
scam-reply-note = Tato zpráva byla odeslána od { $name } <{ $address }>, ale odpovědi jdou na { $reply }, adresu, na kterou jsi nikdy nepsal(a).
scam-reply-warned = E-mail, na který odpovídáš, může být podvod. Tvoje odpověď by šla na { $reply }, adresu, na kterou jsi nikdy nepsal(a), ne na { $address }.
scam-reply-instead = Odpovědět raději na { $address }
