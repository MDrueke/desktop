# The message list: its header, rows, selection and empty states.

## Threads picked: the toolbar that takes the list header's place

# Every thread of the list is picked; { $n } is how many.
list-all-selected = Valittu kaikki { $n }
# Some threads are picked; { $n } is how many.
list-selected = { $n } valittu
list-select-all = Valitse kaikki
list-clear-selection = Tyhjennä valinta
# Select all stops at a limit. { $count } is that number, written with its thousands separator.
list-selected-first =
    { $n ->
        [one] Valittiin ensimmäinen { $count } keskustelu.
       *[other] Valittiin ensimmäiset { $count } keskustelua.
    }
# The heading beside the list when several threads are picked.
list-bulk-selected =
    { $n ->
        [one] { $n } keskustelu valittu
       *[other] { $n } keskustelua valittu
    }

## Actions on picked threads, and on a row's hover buttons

list-mark-done = Merkitse valmiiksi
list-move-to-inbox = Siirrä saapuneisiin
list-read-or-unread = Luettu tai lukematon
list-star = Tähti
list-label = Tunniste
# Over the dates, in the list's column titles (From, Subject, Received).
list-column-received = Vastaanotettu
list-move-to = Siirrä
list-snooze = Torkuta
list-spam = Roskaposti
list-trash = Roskakori
list-select = Valitse
list-deselect = Poista valinta
list-saving-to-drafts = Tallennetaan luonnoksiin
# Tooltip on a draft kept on this computer whose server has not taken it yet.
list-saved-locally = Tallennettu paikallisesti, odottaa synkronointia
list-scheduled-to-send = Ajastettu lähetettäväksi
list-remind-if-no-reply = Muistuta, jos ei vastausta 3 päivässä

## Pull to refresh

list-pull-to-refresh = Päivitä vetämällä
list-release-to-refresh = Päivitä päästämällä irti
list-checking-for-mail = Tarkistetaan uusia viestejä…
# Shown when a refresh has finished.
list-pull-done = Valmis

## The list's header

# Filter: every thread.
list-filter-all = Kaikki
# Filter: unread threads only.
list-filter-unread = Lukemattomat
list-filter-needs-reply = Vastattavat
list-compose = Kirjoita
list-new-message = Uusi viesti

## Empty mailboxes

# { $mailbox } is the mailbox's name, such as Inbox.
list-empty-unread-title = Ei lukemattomia: { $mailbox }
list-empty-unread-line = Lukemasi viestit ovat yhä täällä.
list-empty-search-title = Ei tuloksia
# { $query } is what was searched for.
list-empty-search-line = Mikään ei vastaa hakua ”{ $query }”.
list-search-for = Tulokset haulle “{ $query }”
list-create-filter = Luo suodatin
list-search-count =
    { $n ->
        [one] { $count } tulos
       *[other] { $count } tulosta
    }
list-search-about =
    { $n ->
        [one] Noin { $count } tulos
       *[other] Noin { $count } tulosta
    }
list-empty-unlisted-title = Kaikki eivät ole vielä täällä
list-empty-unlisted-line = Loppuja ei voitu tarkistaa. Lataa uudelleen yrittääksesi taas.
# { $mailbox } is the mailbox's name, such as Snoozed.
list-empty-title = { $mailbox } on tyhjä
list-empty-snoozed-line = Paina H keskustelun kohdalla siirtääksesi sen syrjään myöhemmäksi.
new-senders-show-all = Näytä kaikki ({ $n })
list-empty-screener-title = Kukaan ei odota
list-empty-screener-line = Tuntemattomien lähettämät viestit odottavat täällä vastaustasi.
list-empty-scheduled-line = Myöhemmin lähetettävät viestit odottavat täällä lähtöään.
list-empty-reminders-line = Paina H ja valitse ”Muistuta, jos ei vastausta”, niin saat tiedon, kun kukaan ei vastaa.
list-empty-line = Keskustelut näkyvät täällä.

## Beside the list, before a conversation is opened

# Under the mailbox's name. { $count } is { $n } written with its thousands separator.
list-idle-unread =
    { $n ->
        [0] Ei lukemattomia.
        [one] { $count } lukematon keskustelu.
       *[other] { $count } lukematonta keskustelua.
    }
list-idle-drafts-line = Aloittamasi viestit odottavat täällä, kunnes lähetät ne.
# Beside the J and K keys: they move through the list.
list-idle-move = Siirry
# Beside the Return key: it opens the conversation.
list-idle-open = Avaa

## Inbox Zero

list-inbox-zero = Inbox Zero.
# "Press ⌘Z to undo": the words before and after the key.
list-undo-press = Paina
list-undo-after = kumotaksesi
# The Undo key, when no other key is set for it.
list-undo-key = { -mod }Z

## The mailbox a search result is in

list-mailbox-scheduled = Ajastetut
list-mailbox-trash = Roskakori
list-mailbox-spam = Roskaposti
list-mailbox-inbox = Saapuneet
list-mailbox-drafts = Luonnokset
list-mailbox-sent = Lähetetyt
list-mailbox-done = Valmiit

## The list's sections

list-section-senders = UUDET LÄHETTÄJÄT
list-section-starred = TÄHDELLISET
list-section-rest = KAIKKI MUU

## Dragging threads

list-drag-other-account = Nuo keskustelut kuuluvat toiselle tilille, eikä tämä tili voi vastaanottaa niitä.
list-drag-already-in-inbox = Jo saapuneissa.
# The user, among the people a conversation names in the list ("Ana, Me").
list-me = Minä

## Screen readers

list-filters-a11y = Suodatin
list-row-a11y = { $sender }, { $subject }, { $time }
list-row-unread-a11y = Lukematon
list-row-starred-a11y = Tähdellinen
list-row-draft = Luonnos
list-row-more-people-a11y =
    { $n ->
        [one] { $sender } ja { $n } muu
       *[other] { $sender } ja { $n } muuta
    }
list-row-snoozed-a11y = Torkutettu { $when } asti
list-row-reminder-a11y = Palaa { $when }, jos kukaan ei vastaa
list-row-messages-a11y =
    { $n ->
        [one] { $n } viesti
       *[other] { $n } viestiä
    }
list-row-group-a11y = Ryhmä
list-group-count-more-a11y = { $n } tai enemmän
# Above an open group's conversations: the button that goes back to the inbox.
list-group-back = Takaisin saapuneisiin
list-group-done-title =
    { $n ->
        [one] Merkitäänkö { $n } keskustelu valmiiksi?
       *[other] Merkitäänkö { $n } keskustelua valmiiksi?
    }
list-group-trash-title =
    { $n ->
        [one] Siirretäänkö { $n } keskustelu roskakoriin?
       *[other] Siirretäänkö { $n } keskustelua roskakoriin?
    }
list-group-ask-starred = Tähdellä merkittyjä: { $n }.
list-group-ask-older = Vanhemmat keskustelut tämän lähettäjän kanssa jäävät.
list-row-invite-a11y = Kutsu
list-row-attachments-a11y = Liitteet
list-row-note-a11y = Muistiinpano: { $note }
list-loading-a11y = Ladataan postia
list-loading-more-a11y = Ladataan lisää keskusteluja

list-duplicate-also-in = Myös tilillä { $accounts }

## Files: every file attached to the mail kept on this device.

files-all = Kaikki tiedostot
files-kind-image = Kuvat
files-kind-pdf = PDF:t
files-kind-document = Asiakirjat
files-kind-sheet = Laskentataulukot
files-kind-slides = Esitykset
files-kind-video = Videot
files-kind-audio = Ääni
files-kind-archive = ZIP-tiedostot
files-kind-invite = Kalenterikutsut
files-kind-code = Koodi
files-kind-other = Muut tiedostot
files-anyone = Kuka tahansa
files-you = Minä
files-find = Etsi tiedosto
files-kinds-a11y = Tiedostotyyppi
files-senders-a11y = Lähettäjä
files-since = Tiedostot { $date } alkaen
files-everything = Kaikki tiedostot
files-kept = Tiedostot kunkin tilin säilytetyistä viesteistä
files-keep-more = Säilytä vanhemmat viestit
files-downloading = Vanhempia viestejä ladataan vielä.
files-empty = Ei vielä tiedostoja
files-empty-line = Lähettämäsi ja vastaanottamasi tiedostot.
files-empty-match = Ei sopivia tiedostoja
files-show-all = Näytä kaikki tiedostot
files-save-all = Tallenna kaikki
files-clear = Tyhjennä
files-picked = { $n ->
    [one] 1 tiedosto valittu
   *[other] { $n } tiedostoa valittu
}
files-saved = { $n ->
    [one] 1 tiedosto tallennettiin kansioon { $folder }.
   *[other] { $n } tiedostoa tallennettiin kansioon { $folder }.
}
