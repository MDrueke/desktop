# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Kryer
reading-delete = Fshi
reading-mark-done = Shëno si të kryer
reading-snooze = Shtyj
reading-star = Shëno me yll
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = E lexuar
reading-word-unread = E palexuar
reading-word-move = Zhvendos
reading-remove-star = Hiq yllin
reading-labels = Etiketat
reading-tags = Shenjat
reading-move-to = Zhvendos te
reading-move-to-trash = Zhvendos në kosh
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Hidh skicën
reading-more-actions = Më shumë veprime
reading-back-to-list = Kthehu te lista
reading-toggle-list = Shfaq ose fshih listën e mesazheve
reading-edit-draft = Redakto skicën
reading-edit-draft-tip = Hape këtë skicë në redaktues
reading-previous-thread = Biseda e mëparshme
reading-next-thread = Biseda e radhës

# The bar that finds words in the open conversation.
reading-find-placeholder = Gjej në këtë bisedë
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } nga { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } nga { $total }+
reading-find-none = Asnjë përputhje
reading-find-previous = Përputhja e mëparshme
reading-find-next = Përputhja e radhës
reading-find-close = Mbyll
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = Shfaq përputhjet në tekstin e palosur

## A message's header

reading-reply-to-message = Përgjigju këtij mesazhi
reading-reply-all-to-message = Përgjigju të gjithëve për këtë mesazh
reading-forward-message = Përcill këtë mesazh
reading-text-size = Madhësia e tekstit
reading-message-actions = Më shumë veprime për këtë mesazh
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Deri { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = për { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = për { $first }, { $second } dhe { $n } të tjerë
reading-to-you = për ju
reading-to-undisclosed = për marrës të pazbuluar
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = mua
# The sender, when it is one of the user's own addresses without a name.
reading-me = Unë

## The details card under a message's header

reading-field-from = Nga
reading-field-to = Për
reading-field-cc = Cc
reading-field-reply-to = Përgjigju te
reading-field-date = Data
# The header as text, copied by "Copy all": one line each.
reading-copied-from = Nga: { $value }
reading-copied-to = Për: { $value }
reading-copied-cc = Cc: { $value }
reading-copied-reply-to = Përgjigju te: { $value }
reading-copied-date = Data: { $value }
# A pill beside the user's own address.
reading-you = Ju
reading-copied = U kopjua
reading-copy-all = Kopjoji të gjitha
reading-copy-address = Kopjo adresën
reading-copy-date = Kopjo datën
reading-code = Kodi i verifikimit
reading-copy-code = Kopjo kodin

## Attachments

reading-quick-look = Quick Look
reading-show-in-folder = Shfaq në dosje
reading-add-to-calendar = Shto në kalendar
reading-event-all-day = Gjithë ditën
reading-event-range = { $start } – { $end }
reading-event-cancelled = Anuluar
reading-event-join = Bashkohu
reading-event-copy-phone = Kopjo numrin
reading-saved = U ruajt
reading-save-ask = Ruaj…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = U ruajt te { $folder }
reading-save-to = Ruaj te { $folder }
reading-save-all = Ruaji të gjitha
reading-save-picked = Ruaj { $n }
reading-files-dragged = { $n ->
    [one] 1 skedar
   *[other] { $n } skedarë
}
reading-save-all-to = Ruaji të gjitha te { $folder }
reading-drag-not-ready = { $name } po shkarkohet ende. Tërhiqeni sërish pas pak.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = SKEDAR
reading-attachments-need-account = Bashkëngjitjet kërkojnë një llogari të lidhur.
reading-preview-failed = Skedari nuk u parapa dot: { $error }
reading-save-failed = Bashkëngjitja nuk u ruajt dot: { $error }
reading-ask-save-failed = Nuk u pyet dot ku të ruhet: { $error }
reading-download-failed = Bashkëngjitja nuk u mor dot: { $error }
reading-image-failed = Imazhi nuk u mor dot: { $error }
reading-open-not-what-it-says = Kjo bashkëngjitje nuk është ajo që thotë emri i saj, ndaj nuk u hap.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } nuk ekziston, ndaj u ruajt te { $os ->
        [macos] Downloads
       *[other] Shkarkimet
    }.

## The thread

reading-remove-label = Hiq etiketën
reading-remove-tag = Hiq shenjën
reading-in-trash-own-server = Në kosh. Serveri juaj i postës mund ta fshijë pas një kohe.
reading-in-trash-gmail = Në kosh. Gmail e fshin përgjithmonë pas 30 ditësh.
reading-restore = Rikthe
reading-in-spam = Ky mesazh është te Spam. Kini kujdes me lidhjet dhe bashkëngjitjet e tij.
reading-not-spam = Nuk është spam
reading-unsubscribe = Çabonohu
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Hap { $host } në shfletues për t’u çabonuar
reading-unsubscribe-opens-page = Hap faqen e listës në shfletues për t’u çabonuar
reading-unsubscribe-prepares = Përgatit një email çabonimi që ta dërgoni ju
reading-unsubscribe-invalid = Adresa e çabonimit e kësaj liste nuk është e vlefshme.
reading-unsubscribe-busy = Përfundoni ose mbyllni atë që po shkruani, pastaj klikoni sërish Çabonohu.
reading-unsubscribe-asks = I kërkon { $host } t’ju çabonojë, pa hapur faqen e tij
reading-unsubscribed = U çabonuat
reading-unsubscribe-sent = Iu kërkua { $host } t’ju çabonojë.
reading-unsubscribe-refused = { $host } nuk e pranoi kërkesën. Klikoni sërish Çabonohu për të hapur faqen e tij.
reading-expand-all = Zgjeroji të gjitha
reading-collapse-all = Palosi të gjitha
# The button on a reply's quoted history.
reading-quoted-show = Shfaq përmbajtjen e shkurtuar
reading-quoted-hide = Fshih përmbajtjen e zgjeruar
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } mesazh jo në kosh
       *[other] { $n } mesazhe jo në kosh
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } mesazh jo te Spam
       *[other] { $n } mesazhe jo te Spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } mesazh i fshirë
       *[other] { $n } mesazhe të fshira
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } mesazh te Spam
       *[other] { $n } mesazhe te Spam
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } mesazh në kosh ose te Spam
       *[other] { $n } mesazhe në kosh ose te Spam
    }
reading-aside-show = Shfaq
reading-message-deleted = I fshirë
reading-message-in-spam = Në spam
reading-message-draft = Skicë
reading-aside-hide = Fshih
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } mesazh i fshehur
       *[other] { $n } mesazhe të fshehura
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = nga { $names }
reading-senders-two = { $a } dhe { $b }
reading-senders-three = { $a }, { $b } dhe { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } dhe { $n } tjetër
       *[other] { $a }, { $b } dhe { $n } të tjerë
    }

## A message's body

reading-long-message = Ky mesazh është i gjatë, ndaj pjesa tjetër nuk shfaqet.
reading-show-whole-message = Shfaq gjithë mesazhin
reading-images-hidden = Imazhet e largëta janë fshehur për të mbrojtur privatësinë tuaj.
reading-load-images = Ngarko imazhet
reading-images-off = Imazhet janë fshehur në pamjen e leximit.
reading-show-images = Shfaq imazhet
reading-images-shown = Imazhet shfaqen në pamjen e leximit.
reading-hide-images = Fshih imazhet
reading-images-always-from = Gjithmonë nga { $sender }
reading-images-unverified = Nimbra nuk mundi ta verifikonte këtë dërgues.
reading-images-failed = Ky email nuk e kaloi kontrollin e dërguesit të tij, ndaj imazhet e tij nuk do të ngarkohen automatikisht.
# An image that is not shown, with its description.
reading-image-alt = Imazh: { $alt }
reading-no-content = Pa përmbajtje
reading-load-failed = Ky mesazh nuk u ngarkua dot.
reading-message-gone = Ky mesazh nuk është më në server.
reading-show-failed = Ky mesazh nuk u shfaq dot.
reading-try-again = Provo përsëri
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Përmbledhje
reading-brief-from =
    { $n ->
        [one] nga { $n } mesazh
       *[other] nga { $n } mesazhe
    }

## Notices

reading-no-html = Ky mesazh nuk ka version HTML për të shfaqur.
reading-original-unavailable = Pamja origjinale nuk ofrohet në këtë sistem.
reading-still-loading = Mesazhi ende po ngarkohet. Provoni përsëri pas pak.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Shtypur nga Nimbra më { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Bisedë · { $n } mesazh
       *[other] Bisedë · { $n } mesazhe
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Mesazhi { $place } nga { $n }
reading-print-message = Mesazh
reading-print-no-subject = (pa subjekt)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = për { $names }
reading-print-cc = cc { $names }
reading-print-opened-pdf = Ky desktop nuk ka dritare printimi, ndaj u hap si PDF. Printojeni prej andej.
reading-print-failed = Faqet nuk u përgatitën dot për printim. Provoni përsëri pas pak.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Ky mesazh është shumë i madh për t’u shfaqur këtu.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = I nënshkruar
reading-smime-signed-encrypted = I nënshkruar dhe i enkriptuar
reading-smime-unverified = Nënshkrim i paverifikuar
reading-smime-mismatch = Nënshkruesi nuk përputhet
reading-smime-invalid = Nënshkrim i pavlefshëm
reading-smime-encrypted = I enkriptuar
reading-smime-locked = Nuk deshifrohet
reading-smime-trusted-detail = Nënshkrimi është i vlefshëm dhe certifikata e tij është e besuar. Mesazhi nuk ka ndryshuar që kur u nënshkrua.
reading-smime-unverified-detail = Nënshkrimi është i vlefshëm, por certifikata e tij vjen nga një autoritet të cilit ky { -device } nuk i beson.
reading-smime-mismatch-detail = Nënshkrimi është i vlefshëm, por certifikata e tij është për një adresë tjetër nga ajo e dërguesit.
reading-smime-invalid-detail = Mesazhi ndryshoi pasi u nënshkrua, ose nënshkrimi është i dëmtuar.
reading-smime-encrypted-detail = Ky mesazh u enkriptua për ju dhe u deshifrua në këtë { -device }.
reading-smime-locked-detail = Ky mesazh është enkriptuar për një certifikatë që nuk është në këtë { -device }. Importojeni te Preferencat për ta lexuar.
reading-openpgp-unverified = I nënshkruar, çelës i paverifikuar
reading-openpgp-trusted-detail = Nënshkrimi është i vlefshëm dhe ju e keni verifikuar këtë çelës OpenPGP. Mesazhi nuk ka ndryshuar që kur u nënshkrua.
reading-openpgp-unverified-detail = Nënshkrimi është i vlefshëm. Për t’u siguruar që çelësi është i dërguesit, krahasoni shenjën e gishtit me të, pastaj shënojeni si të verifikuar te Preferencat.
reading-openpgp-mismatch-detail = Nënshkrimi është i vlefshëm, por çelësi i tij OpenPGP është për një adresë tjetër nga ajo e dërguesit.
reading-openpgp-locked-detail = Ky mesazh është enkriptuar me OpenPGP. Shtoni çelësin tuaj OpenPGP te Preferencat për ta lexuar.
reading-openpgp-changed = Çelësi OpenPGP për { $address } ndryshoi. Para se t’i besoni, verifikoni me pronarin që shenja e re e gishtit është e tij.
reading-openpgp-changed-before = Më parë: { $fingerprint }
reading-openpgp-changed-now = Tani: { $fingerprint }
reading-openpgp-attached-key = Ky mesazh ka një çelës OpenPGP të bashkëngjitur. Shtojeni për t’i shkruar pronarit të tij të enkriptuar.
reading-openpgp-add-key = Shto çelësin
reading-openpgp-key-added = U shtua çelësi OpenPGP për { $address }.
reading-openpgp-key-not-added = Ai çelës nuk mund të shtohej.

reading-view-eml = Shfaq burimin
reading-source-title = Burimi i mesazhit
reading-source-tab-full = Mesazhi i plotë
reading-source-tab-headers = Kryet
reading-source-copy-eml = Kopjo burimin
reading-source-copy-headers = Kopjo kryet
reading-source-save-eml = Ruaj burimin
reading-source-loading = Po ngarkohet burimi…
reading-source-unavailable = Burimi nuk është i disponueshëm për këtë mesazh.
reading-source-failed = Nuk u ngarkua dot burimi: { $error }
reading-source-truncated = Po shfaqen 256 KB e para që pamja të mbetet e shpejtë. Përdor Kopjo burimin ose Ruaj burimin për mesazhin e plotë.
reading-source-too-large = Ky mesazh është më i madh se 10 MB, ndaj nuk u kopjua në kujtesën e përkohshme. Përdor Ruaj burimin.
reading-source-copied = Burimi u kopjua
reading-source-saved = U ruajt: { $name }
notes-add = Shto shënim
notes-edit = Ndrysho shënimin
notes-placeholder = Shkruaj një shënim për veten…
notes-save = Ruaj shënimin
notes-delete = Fshi shënimin
notes-deleted = Shënimi u fshi


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = Përgjigju më vonë
reply-later-remove = Hiq nga Përgjigju më vonë
reply-later-added = { $n ->
    [one] U shtua te Përgjigju më vonë
   *[other] { $n } u shtuan te Përgjigju më vonë
}
reply-later-removed = { $n ->
    [one] U hoq nga Përgjigju më vonë
   *[other] { $n } u hoqën nga Përgjigju më vonë
}
# Over the pile's list.
reply-later-count = { $n ->
    [one] 1 për t’u përgjigjur
   *[other] { $n } për t’u përgjigjur
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = Përgjigju me radhë
reply-later-skip = Anashkalo
reply-later-stop = Ndalo
reply-later-all-answered = Të gjitha u përgjigjën
reply-later-empty-title = Asgjë për t’u përgjigjur
reply-later-empty-line = Bisedat që i vendos te Përgjigju më vonë presin këtu.

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = Mesazh nga { $sender }, { $when }
reading-message-draft-a11y = Skicë nga { $sender }, { $when }
reading-attachments-a11y = Bashkëngjitjet
reading-more-files = +{ $n } të tjera
reading-more-files-a11y =
    { $n ->
        [one] Shfaq edhe { $n } bashkëngjitje
       *[other] Shfaq edhe { $n } bashkëngjitje
    }
reading-labels-a11y = Etiketat

reading-also-in = Edhe në { $accounts }

screener-ask = { $name } po të shkruan për herë të parë. Ta pranosh postën?
screener-yes = Prano
screener-no = Blloko
screener-yes-tip = Prano: posta shkon te kutia hyrëse tani e tutje
screener-no-tip = Blloko: posta shkon te Të bllokuarat tani e tutje
screener-let-in = { $name } tani mund të të shkruajë
screener-offline = Je jashtë linje. Bllokimi i një dërguesi kërkon lidhje.
screener-not-saved = Ky cilësim nuk u ndryshua dot.
scam-careful = Kini kujdes me këtë email.
scam-title = Ky mesazh mund të jetë mashtrim
scam-title-company = Ky mund të mos jetë nga { $company }
scam-look-alike = Mesazhi erdhi nga { $domain }, që ngjan me { $like }, por është një sajt tjetër.
scam-name-in-domain = Mesazhi erdhi nga { $domain }, që përdor emrin e { $like }, por është një sajt tjetër.
scam-other-ending = Mesazhi erdhi nga { $domain }, jo nga { $like }.
scam-claims-company = Emri i dërguesit është “{ $name }”, por mesazhi erdhi nga { $domain }.
scam-personal-mailbox = Emri i dërguesit është “{ $name }”, por mesazhi erdhi nga një kuti postare personale, { $address }.
scam-unreadable-sender = Emri i dërguesit është “{ $name }”, por adresa e tij nuk lexohet.
scam-hosted-page = Një lidhje çon te { $opens }, një shërbim ku kushdo mund të krijojë një faqe.
scam-link-mismatch = Një lidhje tregon { $shown }, por hap { $opens }.
scam-link-look-alike = Një lidhje tregon { $shown }, por hap { $opens }, që vetëm duket si i njëjti sajt.
scam-opens-look-alike = Një lidhje hap { $opens }, e bërë që të ngjajë me { $like }.
scam-number-link = Një lidhje hap një adresë vetëm me numra, { $opens }.
scam-known-name = { $name } zakonisht shkruan nga { $usual }, jo nga { $address }.
scam-failed-checks = Mesazhi pretendon se është nga { $domain }, por nuk i kaloi kontrollet që do ta vërtetonin këtë.
scam-address-in-name = Emri i dërguesit tregon një adresë emaili që nuk është e tij: { $name }.
scam-risky-file = Skedari { $name } mund të dëmtojë kompjuterin tuaj.
scam-replies-elsewhere = Përgjigjet shkojnë te një adresë tjetër, { $address }.
scam-first-from-domain = Zakonisht nuk merrni email nga { $domain }.
scam-nameless = Mesazhi erdhi nga { $domain }, por lidhjet e tij çojnë te { $opens }, dhe teksti nuk përmend asnjërën.
scam-hidden-text = Mesazhi fsheh shumë tekst, një truk për të kaluar filtrat e spamit.
scam-impossible-address = Adresa e dërguesit, { $address }, nuk mund të jetë e vërtetë.
scam-odd-letters = Te “{ $text }” janë fshehur shkronja të padukshme ose që ngjajnë me të tjera.
scam-your-name = Emri i dërguesit tregon { $name }, që është i juaji, por mesazhi erdhi nga diku tjetër.
scam-mailbox-notice = Mesazhi flet për kutinë tuaj postare, por asgjë nuk tregon se e dërgoi ofruesi juaj i emailit.
scam-greets-by-address = Mesazhi ju drejtohet me adresën e emailit, jo me emër.
scam-only-picture = Mesazhi është vetëm një figurë, dhe asgjë nuk vërteton kush e dërgoi.
scam-to-spam = Zhvendos te Spam
scam-trust = Beso këtë dërgues
scam-link-title = Kjo lidhje çon diku tjetër
scam-link-detail = Teksti thotë { $shown }, por lidhja hap { $opens }.
scam-link-stay = Mos e hap
scam-link-open = Hape gjithsesi

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = Historiku me { $name }
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = Shfaqi të gjitha
reading-person-none = Asnjë bisedë tjetër
reading-person-about = Rreth dërguesit
reading-person-count =
    { $n ->
        [one] { $n } bisedë tjetër
       *[other] { $n } biseda të tjera
    }
reading-person-count-over = Më shumë se { $n } biseda të tjera
reading-person-show-in = Shfaq gjithmonë te
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }: { $text }
