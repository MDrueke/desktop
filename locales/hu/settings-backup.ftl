# Settings › General › Backup

settings-backup = Biztonsági mentés
settings-backup-title = Beállítások mentése
# Shown under the buttons until one is used.
settings-backup-detail = Beállítások, fiókok, aláírások, sablonok, szűrők, címek, jegyzetek, címkeszínek, színszabályok, intelligens postafiókok, billentyűparancsok, gyorsműveletek és húzási műveletek, egy fájlban. A színszabályok és az intelligens postafiókok tartalmazzák a bennük megadott címeket és szavakat. A jelszavak, a bejelentkezések és a levelek kimaradnak. A fájl nincs titkosítva.
settings-backup-export = Exportálás…

# The settings as a file someone edits by hand.
settings-file-title = Beállításfájl
settings-file-detail = A beállításai és billentyűparancsai JSON formátumban, szerkesztéshez vagy a többi konfigurációs fájlja mellé. Amit módosít benne, az a Nimbra alkalmazásba visszatérve lép életbe. A fiókok kimaradnak.
settings-file-open = Fájl megnyitása
settings-file-not-an-object = nem tartalmaz beállításokat
settings-file-not-read = Nem sikerült beolvasni a beállításfájlt, és semmi sem változott: { $error }
settings-file-not-made = A beállításfájl nem készült el: { $error }
settings-file-not-saved = Nem sikerült menteni a beállításfájlt, ezért nincs benne, amit a Beállításokban módosított: { $error }
settings-backup-import = Importálás…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importálás
# { $error } is the system's reason, in English.
settings-backup-not-made = A biztonsági mentés nem készült el: { $error }
# { $name } is the file's name.
settings-backup-saved = Mentve ezen a néven: „{ $name }”. Tartsa biztonságos helyen.
settings-backup-saved-without-filters = E fiókok szűrőit nem sikerült beolvasni, ezért nincsenek benne: { $accounts }.
settings-backup-not-saved = Nem sikerült menteni: „{ $name }”: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Nem sikerült megnyitni: { $error }
settings-backup-not-read = Nem sikerült beolvasni: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Importálva innen: „{ $name }”.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Jelentkezzen be az oldalsávon: { $accounts }.
settings-backup-imported-templates-skipped = { $n } sablont nem sikerült hozzáadni.
settings-backup-imported-filters-skipped = { $n } szűrőt nem sikerült hozzáadni.
settings-backup-imported-filters-failed = E fiókok szűrőit nem sikerült hozzáadni: { $accounts }.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] Importálva innen: „{ $name }”. Adja hozzá ezt a fiókot: { $accounts }, majd importáljon újra az aláírásai visszahozásához.
       *[other] Importálva innen: „{ $name }”. Adja hozzá ezeket a fiókokat: { $accounts }, majd importáljon újra az aláírásaik visszahozásához.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by the
# separator below.
settings-backup-list = { $rest } és { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Lecseréli a beállításait?
settings-backup-replace = Csere
# { $name } is the file's name.
settings-backup-replace-detail = A beállításai, színszabályai, intelligens postafiókjai, billentyűparancsai, gyorsműveletei és húzási műveletei a fájlban lévőkre cserélődnek: „{ $name }”.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = A beállításai, színszabályai, intelligens postafiókjai, billentyűparancsai, gyorsműveletei és húzási műveletei a fájlban lévőkre cserélődnek („{ $name }”), és ugyanígy ezek aláírásai, címei és címkeszínei is: { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] Ez a fiók nincs ezen a { -device }: { $accounts }. Adja hozzá, majd importáljon újra az aláírásai visszahozásához.
       *[other] Ezek a fiókok nincsenek ezen a { -device }: { $accounts }. Adja hozzá őket, majd importáljon újra az aláírásaik visszahozásához.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Hozzáadja ezeket is kijelentkezve: { $accounts }. Az importálás után jelentkezzen be.
settings-backup-replace-spaces = A benne lévő { $n } tér felváltja a sajátjait.
settings-backup-replace-templates = { $n } sablont ad a sajátjaihoz.
settings-backup-replace-filters = { $n } szűrőt ad a sajátjaihoz.
settings-backup-replace-filters-trash = Közülük { $n } a kukába helyez át leveleket.
