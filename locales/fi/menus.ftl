# The menu bar (macOS), its menus and their items. A key shown after an item's name, as in
# "Reply  (R)", is added by the app.

menu-app-about-nimbra = Tietoja Nimbrasta
menu-app-check-for-updates = Tarkista päivitykset…
menu-app-settings = Asetukset…
menu-app-hide-nimbra = Kätke Nimbra
menu-app-hide-others = Kätke muut
menu-app-show-all = Näytä kaikki
menu-app-quit-nimbra = Lopeta Nimbra

menu-file = Arkisto
menu-file-new-message = Uusi viesti
menu-file-check-for-mail = Tarkista uudet viestit
menu-file-print-conversation = Tulosta keskustelu…
menu-file-print-this-message = Tulosta tämä viesti…
menu-file-close-window = Sulje ikkuna

menu-edit = Muokkaa
menu-edit-cut = Leikkaa
menu-edit-copy = Kopioi
menu-edit-paste = Sijoita
menu-edit-select-all = Valitse kaikki
menu-edit-find-mail = Etsi viestejä
menu-edit-command-palette = Komentopaletti…

menu-view = Näytä
menu-view-show-or-hide-sidebar = Näytä tai kätke sivupalkki
menu-view-show-or-hide-list = Näytä tai kätke lista
menu-view-original-formatting-or-reader = Alkuperäinen muotoilu tai lukunäkymä
menu-view-default-text-size = Oletustekstikoko
menu-view-bigger-text = Suurempi teksti
menu-view-smaller-text = Pienempi teksti
menu-view-actual-size = Todellinen koko
menu-view-zoom-in = Lähennä
menu-view-zoom-out = Loitonna

# View › Appearance: the theme, followed from the system or picked.
menu-appearance = Ulkoasu
menu-appearance-system = Järjestelmä
menu-appearance-light = Vaalea
menu-appearance-dark = Tumma
menu-appearance-switch-light-and-dark = Vaihda vaalean ja tumman välillä

menu-message = Viesti
menu-message-reply = Vastaa
menu-message-reply-all = Vastaa kaikille
menu-message-forward = Välitä
menu-message-forward-as-attachment = Välitä liitteenä
menu-message-mark-done = Merkitse valmiiksi
menu-message-mark-read-or-unread = Merkitse luetuksi tai lukemattomaksi
menu-message-star = Lisää tähti
menu-message-snooze = Torkuta…
menu-message-move-to = Siirrä…
menu-message-move-to-trash = Siirrä roskakoriin
menu-message-report-spam = Ilmoita roskapostiksi
menu-message-undo = Kumoa

# The system's Window menu: macOS adds its list of windows to it.
menu-window = Ikkuna
menu-window-minimize = Pienennä
menu-window-close-window = Sulje ikkuna

menu-window-button-minimize = Pienennä
menu-window-button-maximize = Suurenna
menu-window-button-restore = Palauta

menu-help = Ohjeet
menu-help-report-a-problem = Ilmoita ongelmasta…
menu-help-keyboard-shortcuts = Pikanäppäimet
menu-help-release-notes = Julkaisutiedot
menu-help-diagnostics = Diagnostiikka…

# The menu of Nimbra's icon in the Dock.
menu-dock-new-message = Uusi viesti
menu-dock-inbox = Saapuneet
menu-dock-starred = Tähdelliset
menu-dock-snoozed = Torkutetut
menu-dock-drafts = Luonnokset
menu-dock-sent = Lähetetyt

# The command palette (⌘K): its field, rows, group headings and footer.
palette-placeholder = Kirjoita komento, postilaatikko tai hakusanoja
# The field in Move to; $n is how many conversations are moving.
palette-move-placeholder =
    { $n ->
        [0] Kansio tai tunniste
        [one] Kansio tai tunniste
       *[other] Kansio tai tunniste { $n } keskustelulle
    }
palette-move-to = Siirrä…
palette-hide-images = Piilota kuvat lukunäkymässä
palette-show-images = Näytä kuvat lukunäkymässä
palette-snooze = Torkuta…
palette-all-inboxes = Kaikki saapuneet
# Beside an account's row, dimmed.
palette-account = Tili
# The last row while typing; $words is what was typed.
palette-search-mail = Hae viesteistä ”{ $words }”
palette-inbox = Saapuneet
palette-spam = Roskaposti
palette-new-folder = Uusi kansio…
palette-new-label = Uusi tunniste…
# Group headings, shown in capitals.
palette-head-conversation = Tämä keskustelu
palette-head-commands = Komennot
palette-head-go-to = Siirry
palette-head-mail = Viestit
palette-head-recent = Viimeisimmät
palette-head-move-to = Siirrä
palette-head-everywhere = Kaikkialla
# The badge before the field in Move to.
palette-move-to-badge = Siirrä
palette-nowhere = Tätä ei voi vielä siirtää minnekään.
palette-no-matches = Ei osumia
# The footer: what ↵ does with the lit row, and the other keys.
palette-enter-move = Siirrä
palette-enter-open = Avaa
palette-enter-search = Hae
palette-enter-run = Suorita
palette-hint-navigate = Liiku
palette-hint-commands = Komennot
palette-hint-close = Sulje
# ⌘↵: type another key for the lit row. While one is typed, ⌫ takes the row's key away.
palette-hint-shortcut = Vaihda pikanäppäin
palette-hint-remove = Poista pikanäppäin

menu-message-view-source = Näytä lähdekoodi
palette-view-source = Näytä lähdekoodi
palette-copy-source = Kopioi lähdekoodi

# For screen readers: the command palette, its list of rows, and how many rows the words
# found, said as it changes.
palette-a11y = Komentopaletti
palette-results-a11y = Tulokset
palette-count-a11y =
    { $n ->
        [one] { $n } osuma
       *[other] { $n } osumaa
    }
# Moving or copying conversations into a folder of another account. $folder is the
# folder's name, $account the other account's address, $why what went wrong.
palette-across-moving = Siirretään kansioon { $folder } tilillä { $account }…
palette-across-moved = Siirretty kansioon { $folder } tilillä { $account }. Kumoa palauttaa vain alkuperäisen.
# $n of them stay where they were too: something came or left meanwhile.
palette-across-copied =
    { $n ->
        [one] Kopioitu kansioon { $folder } tilillä { $account }. Jokin muuttui sillä välin, joten alkuperäistä ei siirretty.
       *[other] Kopioitu kansioon { $folder } tilillä { $account }. { $n } keskustelua muuttui sillä välin, joten niiden alkuperäisiä ei siirretty.
    }
# Another mailbox was opened before it was done.
palette-across-moved-away = Siirretty kansioon { $folder } tilillä { $account }. Alkuperäinen on roskakorissa.
palette-across-failed = Ei siirretty tilille { $account }, alkuperäinen on ennallaan: { $why }
# After either notice that it failed, when it stopped partway through a conversation.
palette-across-some-there = Osa sen viesteistä on jo tilillä { $account }.
palette-across-not-connected = { $account } ei ole yhteydessä.
palette-across-copy-badge = Kopioi
palette-across-copy-placeholder =
    { $n ->
        [0] Toisen tilin kansio kopiolle
        [one] Toisen tilin kansio kopiolle
       *[other] Toisen tilin kansio { $n } keskustelun kopioille
    }
palette-across-enter-copy = Kopioi
palette-across-copying = Kopioidaan kansioon { $folder } tilillä { $account }…
palette-across-copy-done = Kopioitu kansioon { $folder } tilillä { $account }. Alkuperäinen pysyy paikallaan.
palette-across-copy-failed = Ei kopioitu tilille { $account }: { $why }
palette-across-into-placeholder = Kansio tilillä { $account }
palette-across-menu-account = Tilille { $account }…
# A notice: a conversation with an unsent draft is only copied, not moved.
palette-across-has-draft = Tässä keskustelussa on lähettämätön luonnos. Lähetä tai hylkää se ensin, tai kopioi keskustelu.
# A notice: every message of the conversation is in Trash or Spam.
palette-across-nothing = Tässä keskustelussa ei ole siirrettävää tai kopioitavaa viestiä.
# A notice: $n conversations went to $account before one failed; $why is what went wrong.
palette-across-partly =
    { $n ->
        [one] Yksi on tilillä { $account }, loput pysyvät ennallaan: { $why }
       *[other] { $n } on tilillä { $account }, loput pysyvät ennallaan: { $why }
    }
