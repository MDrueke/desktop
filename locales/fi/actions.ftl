# A row's right-click menu in the message list.

actions-menu-mark-read = Merkitse luetuksi
actions-menu-mark-unread = Merkitse lukemattomaksi
actions-menu-star = Lisää tähti
actions-menu-unstar = Poista tähti
actions-menu-mark-done = Merkitse valmiiksi
actions-menu-move-to-inbox = Siirrä saapuneisiin
actions-menu-move-to-trash = Siirrä roskakoriin
actions-menu-delete-forever = Poista pysyvästi
actions-menu-report-spam = Ilmoita roskapostiksi
actions-menu-open-in-gmail = Avaa Gmailissa
actions-menu-find-from = Viestit lähettäjältä { $address }
actions-menu-find-with = Kaikki viestit: { $address }
actions-menu-find-subject = Viestit tällä aiheella

# The pill shown while an account's mail first loads. { $service } is the provider's name ("Gmail").
actions-menu-first-sync = Ladataan ensimmäistä kertaa: { $service }…
# The same, for an account with no service name to show (IMAP, JMAP).
actions-menu-first-sync-mail = Ladataan sähköposteja ensimmäistä kertaa…
# Beside it: how many conversations were kept so far.
actions-menu-first-sync-count =
    { $n ->
        [one] { $n } keskustelu
       *[other] { $n } keskustelua
    }

# The update pill. { $version } is Nimbra's version number.
actions-menu-version = Nimbra { $version }
actions-menu-restart = Käynnistä uudelleen
actions-menu-update = Päivitä
actions-menu-updating = Päivitetään: Nimbra { $version }…
actions-menu-checking = Tarkistetaan: Nimbra { $version }…

# Notices and the Undo pill.
actions-menu-dismiss = Sulje
actions-notice-in-palette-a11y = { $action } löytyy myös komentopaletista, { $key }.
actions-menu-undo = Kumoa
actions-menu-undo-key = { -mod }Z
# In the Undo pill once a message went.
actions-menu-sent = Lähetetty

# The composer's From menu.
actions-menu-edit-addresses = Muokkaa osoitteita…

# The label picker.
actions-menu-search = Hae
actions-menu-no-matches = Ei osumia
actions-menu-labels-need-account = Tunnisteet vaativat yhdistetyn tilin.
actions-menu-one-account = Valitse keskustelut yhdeltä tililtä.
actions-menu-no-labels = Sinulla ei ole vielä tunnisteita.
actions-menu-no-tags = Sinulla ei ole vielä avainsanoja.
actions-menu-create-new = Luo uusi…

# Move to: the system mailboxes, then labels.
actions-menu-inbox = Saapuneet
actions-menu-spam = Roskaposti
actions-menu-nowhere = Tätä ei voi vielä siirtää minnekään.

actions-menu-copy = Kopioi
actions-menu-open-link = Avaa linkki
actions-menu-copy-link = Kopioi linkki
actions-menu-save-image = Tallenna kuva nimellä…
actions-menu-copy-image = Kopioi kuva
actions-menu-open-image = Avaa kuva
actions-menu-copy-nimbra-link = Kopioi Nimbra-linkki
actions-link-copied = Linkki kopioitu
actions-address-copied = Osoite kopioitu

# The composer's signature menu.
actions-menu-no-signature = Ei allekirjoitusta
actions-menu-edit-signatures = Muokkaa allekirjoituksia…
actions-menu-reset-signature = Palauta tallennettu allekirjoitus
# A signature saved without a name.
actions-menu-untitled-signature = Nimetön

# A label's or folder's right-click menu in the sidebar.
actions-menu-edit = Muokkaa…
actions-menu-new-folder-inside = Uusi kansio tämän sisään…
actions-menu-delete-folder = Poista kansio…
actions-menu-new-label-inside = Uusi tunniste tämän alle…
actions-menu-delete-label = Poista tunniste…
actions-menu-delete-tag = Poista avainsana…
actions-menu-move-up = Siirrä ylös
actions-menu-move-down = Siirrä alas
actions-menu-mute-notifications = Mykistä ilmoitukset
actions-menu-unmute-notifications = Poista ilmoitusten mykistys

# A mailbox's right-click menu in the sidebar.
actions-menu-show-in-sidebar = Näytä sivupalkissa
actions-menu-show-mailbox = Näytä { $name }
actions-menu-show-all-hidden = Näytä kaikki
actions-menu-sidebar-settings = Sivupalkin asetukset…
actions-menu-hide-from-sidebar = Piilota sivupalkista
# Puts a sidebar section's mailboxes back in their first order. { $section } is "split" (the Split Inbox), "labels" or another.
actions-menu-reset-order =
    { $section ->
        [split] Palauta saapuneiden luokkien järjestys
        [labels] Palauta tunnisteiden järjestys
        [folders] Palauta kansioiden järjestys
       *[other] Palauta postilaatikoiden järjestys
    }
# Deletes everything in Trash or Spam for good. { $bin } is "spam" or "trash".
actions-menu-empty-bin =
    { $bin ->
        [spam] Tyhjennä roskaposti…
       *[trash] Tyhjennä roskakori…
    }

# The reading pane's ⋯ menu.
actions-menu-reader-view = Lukunäkymä
actions-menu-original = Alkuperäinen näkymä
actions-menu-forward-attachment = Välitä liitteenä
actions-menu-print-conversation = Tulosta keskustelu
actions-menu-print = Tulosta
actions-menu-save-all-attachments = Tallenna kaikki liitteet
actions-menu-avatar-color = Avatarin väri
actions-menu-always-show-in = Näytä aina kohteessa…
actions-menu-category-automatic = Automaattinen
actions-menu-category-put = { $name }: näytetään aina kohteessa { $category }
actions-menu-category-put-automatic = { $name }: lajitellaan taas automaattisesti
actions-menu-filter-like-this = Suodata tällaiset viestit
actions-menu-block-name = Estä { $name }
actions-menu-unblock-name = Poista esto: { $name }
actions-menu-delete-message = Poista tämä viesti
actions-menu-restore-message = Palauta tämä viesti
actions-menu-mark-unread-from-here = Merkitse lukemattomaksi tästä alkaen
actions-menu-translate = Käännä
actions-menu-remind-if-no-reply = Muistuta, jos vastausta ei tule

# Emptying Spam or Trash. { $name } is the bin's name (actions-bin-spam or actions-bin-trash).

actions-emptying = Tyhjennetään: { $name }…
actions-empty-already = { $name } oli jo tyhjä.
actions-emptied =
    { $n ->
        [one] { $name }: { $n } viesti poistettiin pysyvästi.
       *[other] { $name }: { $n } viestiä poistettiin pysyvästi.
    }
# Shown with the error that stopped it.
actions-empty-failed = { $name }: tyhjennys epäonnistui
# { $email } is another account's address.
actions-empty-other-account = Jos haluat tyhjentää kohteen { $name } tilillä { $email }, avaa se tili ja tyhjennä siellä kerran.

# Trash or Spam, as the sidebar names it.
actions-bin-spam = Roskaposti
actions-bin-trash = Roskakori

# Deleting permanently.
actions-deleted-forever =
    { $n ->
        [one] { $n } keskustelu poistettiin pysyvästi.
       *[other] { $n } keskustelua poistettiin pysyvästi.
    }
# { $email } is another account's address.
actions-delete-other-account = Jos haluat poistaa pysyvästi tililtä { $email }, avaa se tili ja poista siellä kerran.

# The Undo pill after several picked conversations leave the list. { $n } is how many.
actions-removed-many-discarded = Hylätty: { $n }
actions-removed-many-trash = Siirretty roskakoriin: { $n }
actions-removed-many-inbox = Siirretty saapuneisiin: { $n }
actions-removed-many-spam = Ilmoitettu roskapostiksi: { $n }
actions-removed-many-restored = Palautettu: { $n }
actions-removed-many-done = Merkitty valmiiksi: { $n }

# The Undo pill after one conversation leaves the list.
actions-removed-discarded = Luonnos hylätty
actions-removed-trash = Siirretty roskakoriin
actions-removed-inbox = Siirretty saapuneisiin
actions-removed-spam = Ilmoitettu roskapostiksi
actions-removed-restored = Palautettu
actions-removed-done = Merkitty valmiiksi

# The times offered when snoozing.
actions-snooze-later-today = Myöhemmin tänään
actions-snooze-in-three-hours = Kolmen tunnin päästä
actions-snooze-tomorrow-morning = Huomenna aamulla
actions-snooze-this-weekend = Tänä viikonloppuna
actions-snooze-next-week = Ensi viikolla
actions-snooze-no-reply-three-days = Muistuta, jos ei vastausta 3 päivässä
actions-snooze-no-reply-week = Muistuta, jos ei vastausta viikossa

# After snoozing. { $when } is when it comes back, as said in a sentence: "today at 9:41 PM",
# "tomorrow at 9:00 AM", "Mon 9:00 AM" or "Fri, Nov 21, 9:41 PM".
actions-snoozed-reminder = Palautan sen { $when }, jos kukaan ei vastaa
actions-snoozed-until = Torkutettu, palaa { $when }
# The same, as a notice: { $said } is one of the two above.
actions-snoozed-notice = { $said }.
# The server refused a change (Archive, Star, a move). { $error } is its own explanation, often in
# English; { $back } is "yes" when the conversation had left the list and is in it again.
actions-change-refused =
    { $back ->
        [yes] Viestiä ”{ $subject }” ei voitu muuttaa, ja se on taas luettelossa: { $error }
       *[no] Viestiä ”{ $subject }” ei voitu muuttaa: { $error }
    }

# A snoozed conversation coming back: the notification's title.
actions-woke-no-reply = Ei vielä vastausta
actions-woke-back = Palasi torkusta
# The notice: { $title } is one of the two above, { $subject } the conversation's subject.
actions-woke-notice = { $title }: { $subject }

actions-account-offline = Tämä tili ei ole nyt yhdistettynä.
actions-not-in-mailbox = Tämä keskustelu ei ole enää avoimessa postilaatikossa.

# Marking done what may be done already.
actions-marked-done = Merkitty valmiiksi.
actions-done-already =
    { $n ->
        [one] Tämä keskustelu on jo valmis.
       *[other] Nämä keskustelut ovat jo valmiita.
    }

# The swipe actions, as Settings › General › Swipe Actions names them.
actions-swipe-none = Ei mitään
actions-swipe-done = Valmis
actions-swipe-snooze = Torkuta
actions-swipe-trash = Roskakori
actions-swipe-read = Luettu
actions-swipe-star = Tähti

# The buttons behind a swiped row: the word under the icon (short), and the full name in
# its tooltip.
actions-swipe-button-inbox = Saapuneet
actions-swipe-button-inbox-tip = Siirrä saapuneisiin
actions-swipe-button-done = Valmis
actions-swipe-button-done-tip = Merkitse valmiiksi
actions-swipe-button-snooze = Torkuta
actions-swipe-button-snooze-tip = Torkuta
actions-swipe-button-delete = Poista
actions-swipe-button-delete-tip = Poista pysyvästi
actions-swipe-button-trash = Roskakori
actions-swipe-button-trash-tip = Siirrä roskakoriin
actions-swipe-button-read = Luettu
actions-swipe-button-read-tip = Merkitse luetuksi
actions-swipe-button-unread = Lukematon
actions-swipe-button-unread-tip = Merkitse lukemattomaksi
actions-swipe-button-star = Tähti
actions-swipe-button-star-tip = Lisää tähti
actions-swipe-button-unstar = Ei tähteä
actions-swipe-button-unstar-tip = Poista tähti
actions-message-deleted = Viesti siirretty roskakoriin
actions-menu-send-now = Lähetä nyt

actions-menu-view-source = Näytä lähdekoodi
actions-menu-appearance = Ulkoasu

# For screen readers: the names of menus that have no button of their own (a row's
# right-click menu, a mailbox's, a label's).
actions-menu-conversation-a11y = Keskustelun toiminnot
actions-menu-mailbox-a11y = Postilaatikon toiminnot
actions-menu-account-a11y = Tilin toiminnot
actions-menu-label-a11y = Tunnisteen toiminnot
actions-menu-image-a11y = Kuvan toiminnot
# For screen readers: the arrows beside the month in the Snooze and Send later calendar.
actions-snooze-previous-month-a11y = Edellinen kuukausi
actions-snooze-next-month-a11y = Seuraava kuukausi
