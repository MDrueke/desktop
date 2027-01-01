# Settings › General

settings-language = Taal
settings-language-detail = Menu’s, instellingen en meldingen. Systeem gebruikt de taal die op je { -device } is ingesteld.
settings-language-system = Systeem

# The sections, in the sidebar and as each page's title.
settings-tab-general = Algemeen
settings-tab-accounts = Accounts
settings-tab-appearance = Uiterlijk
settings-tab-reading = Lezen
settings-tab-composing = Opstellen
settings-tab-notifications = Meldingen
settings-tab-privacy = Privacy en beveiliging
settings-tab-assistants = MCP-assistenten
settings-tab-filters = Filters
settings-tab-shortcuts = Sneltoetsen
settings-tab-about = Over
settings-tab-diagnostics = Diagnose
settings-sections-a11y = Onderdelen van Instellingen

settings-cancel = Annuleer

# Placeholders of Settings' fields: a new signature's name, the name mail goes out with
# (a sample person's name), an added address's name, and the search fields.
settings-signature-name-placeholder = Naamloos
settings-address-name-placeholder = Jan Jansen
settings-template-recipients-placeholder = naam@example.com
settings-always-bcc-placeholder = archief@example.com
settings-alias-name-placeholder = Naam
settings-search = Zoek instellingen
settings-shortcuts-search = Zoek sneltoetsen

# Settings search results.
settings-search-empty = Geen overeenkomende instellingen

# Settings › Diagnostics

settings-diagnostics-detail = Een rapport over hoe het met Nimbra gaat, als hulp bij een probleem zoals een account dat niet klaar wordt met laden. Het wordt op deze computer gemaakt en gaat nergens heen tot je het verstuurt of kopieert. Adressen, wachtwoorden en inloggegevens zijn verborgen, en er staat geen e-mail van je in.
settings-diagnostics-making = Rapport maken…
settings-diagnostics-email = E-mail naar support
# { $address } is support's email address.
settings-diagnostics-emailed = Er staat een bericht aan { $address } open in het hoofdvenster, met het rapport bijgevoegd. Vul aan wat er gebeurde en verstuur het.
settings-diagnostics-copy = Kopieer
settings-diagnostics-copied = Gekopieerd. Plak het in een bericht aan { $address } of in een melding op GitHub.
settings-diagnostics-log = Toon logbestand
settings-diagnostics-refresh = Vernieuw
# The page's explanation, and under it, beside a lock, what is never in the report
# (settings-diagnostics-detail, in two).
settings-diagnostics-intro = Een rapport over hoe het met Nimbra gaat, als hulp bij een probleem zoals een account dat niet klaar wordt met laden. Het wordt op deze computer gemaakt en gaat nergens heen tot je het verstuurt of kopieert.
settings-diagnostics-private = Adressen, wachtwoorden en inloggegevens zijn verborgen, en er staat geen e-mail van je in.
# The summary card: when the report was made, and the mailbox shown with its state.
settings-diagnostics-made = Rapport gemaakt
settings-diagnostics-mailbox = Getoonde mailbox
settings-diagnostics-state-sample = Voorbeeldmail
settings-diagnostics-state-signed-out = Afgemeld
settings-diagnostics-state-signing-in = Bezig met inloggen
settings-diagnostics-state-loading = Bezig met laden
settings-diagnostics-state-loaded = Geladen
settings-diagnostics-state-failed = Mislukt
# Under the mailbox's state while the first load waits on a server. { $n } is the count,
# for the plural; { $count } is the same count as shown.
settings-diagnostics-busy =
    { $n ->
        [one] Wacht op de server, 1 poging
       *[other] Wacht op de server, { $count } pogingen
    }
# The Accounts card: each account by its kind, "Shown" on the one shown, and how far its
# mail has come down to this computer.
settings-diagnostics-no-accounts = Nog geen accounts
settings-diagnostics-shown = Getoond
settings-diagnostics-all-kept = Alles bewaard
settings-diagnostics-downloading = Bezig met downloaden
settings-diagnostics-paused = Gepauzeerd
settings-diagnostics-stopped = Gestopt
settings-diagnostics-not-started = Niet begonnen
# { $count } is the number of conversations kept, as shown ("2,841").
settings-diagnostics-conversations =
    { $n ->
        [one] { $count } gesprek
       *[other] { $count } gesprekken
    }
# After the conversations: { $month } is the oldest month kept ("December 2025").
settings-diagnostics-back-to = tot en met { $month }
# In amber under an account. { $why } is why its download last stopped.
settings-diagnostics-error = Laatste fout: { $why }
# Then what waits to go out, its parts after it ("Waiting to go out · 3 changes").
settings-diagnostics-waiting = Wacht op verzenden
settings-diagnostics-changes =
    { $n ->
        [one] { $count } wijziging
       *[other] { $count } wijzigingen
    }
settings-diagnostics-stuck =
    { $n ->
        [one] Eén keer gestopt
       *[other] { $count } keer op rij gestopt
    }
# { $said } is what the app's log said of the last try, as it was written.
settings-diagnostics-last-try = Laatste poging: { $said }
# The log's last lines, folded under its title with how many there are.
settings-diagnostics-log-title = Log
settings-diagnostics-lines =
    { $n ->
        [one] { $count } regel
       *[other] { $count } regels
    }
settings-diagnostics-no-log = Er is geen log op dit systeem.
settings-diagnostics-log-empty = De log is leeg.
# In the log's title: each line wrapped, rather than on one line scrolling sideways.
settings-diagnostics-wrap = Breek regels af
# Clear log, in the log's title, and the question it asks first.
settings-diagnostics-clear = Wis log
settings-diagnostics-clear-title = Log wissen?
settings-diagnostics-clear-detail = De log van Nimbra op deze computer wordt leeggemaakt, en nieuwe regels beginnen vanaf nu. Dit kan niet ongedaan worden gemaakt.
settings-diagnostics-clear-confirm = Wis
settings-diagnostics-clear-failed = De log kon niet worden gewist.

settings-screener = Gatekeeper
settings-screener-what = De eerste e-mail van iemand die je niet kent wacht in Gatekeeper tot je diegene accepteert of blokkeert. Die staat niet in je inbox en geeft geen melding. Andere mailapps tonen de e-mail nog wel.

# Settings › Privacy & Security › Blocked senders

settings-blocked = Geblokkeerde afzenders
settings-blocked-what = Hun e-mail gaat direct naar het label Geblokkeerd, gemarkeerd als gelezen, en geeft nooit een melding.
settings-blocked-how = Om iemand te blokkeren, open je een bericht van die persoon en kies je Blokkeer in het ⋯-menu van dat bericht.
settings-blocked-none = Niemand is geblokkeerd
settings-blocked-unblock = Deblokkeer
# Beside "Blocked senders" when no one is blocked (else the number).
settings-blocked-count-none = Geen

# A notice when the system refused to make Nimbra the default mail app.
settings-mail-app-not-made =
    { $os ->
        [macos] macOS heeft Nimbra niet de standaard-mailapp gemaakt. Probeer het zo opnieuw.
        [windows] Windows heeft Nimbra niet de standaard-mailapp gemaakt. Probeer het zo opnieuw.
       *[linux] Je systeem heeft Nimbra niet de standaard-mailapp gemaakt. Probeer het zo opnieuw.
    }

# The dialog before removing an account.
settings-sign-out = Log uit
# { $email } is the account's address.
settings-sign-out-title = Uitloggen bij { $email }?
settings-sign-out-detail = Nimbra logt uit en verwijdert de e-mail van dit account en je notities daarbij van deze { -device }. De e-mail op de server en je andere accounts blijven zoals ze zijn.
# Under it, when the account still has something waiting; { $n } is how many.
settings-sign-out-unsent =
    { $n ->
        [one] { $n } bericht is nog niet verstuurd. Bij uitloggen wordt het verwijderd.
       *[other] { $n } berichten zijn nog niet verstuurd. Bij uitloggen worden ze verwijderd.
    }
settings-sign-out-changes =
    { $n ->
        [one] { $n } wijziging heeft de server nog niet bereikt. Bij uitloggen gaat die verloren.
       *[other] { $n } wijzigingen hebben de server nog niet bereikt. Bij uitloggen gaan ze verloren.
    }
settings-sign-out-scheduled =
    { $n ->
        [one] { $n } gepland bericht wordt niet verstuurd. Het blijft in Concepten.
       *[other] { $n } geplande berichten worden niet verstuurd. Ze blijven in Concepten.
    }
# The switch beside each account in Settings › Accounts: off, Nimbra stops checking the
# account and leaves it out of the main window, keeping its sign-in and mail.
settings-account-turn-off = Account uitzetten
settings-account-turn-on = Account aanzetten
# The switch's tip when the account is the only one on.
settings-account-last-on = Er blijft minstens één account aan

# Settings › General

settings-login = Open Nimbra bij inloggen
settings-check-every = Haal nieuwe e-mail op
# The choices of how often to check: "10 s", "1 min".
settings-seconds = { $n } s
settings-minutes = { $n } min
settings-save-to = Bewaar bijlagen in
settings-save-downloads = Downloads
# The choice that picks a folder (before one is picked).
settings-save-other = Andere…
settings-save-ask = Vraag elke keer
# The button of the system's folder picker.
settings-save-choose = Kies
# { $folder } is the folder's name.
settings-save-ask-detail = Vraagt het voor elk bestand, te beginnen in { $folder }.
# Nimbra's icon in the tray (the menu bar on a Mac), and closing the window leaving it running.
settings-tray =
    { $os ->
        [macos] Toon Nimbra in de menubalk
       *[other] Houd Nimbra in het systeemvak
    }
settings-tray-detail =
    { $os ->
        [macos] Open Nimbra, haal e-mail op of stop via het symbool in de menubalk.
       *[other] Als je het venster sluit, blijft Nimbra actief in het systeemvak, haalt e-mail op en stuurt je meldingen. Stop via het menu van het symbool.
    }
# Linux, on a desktop with no tray (GNOME without an extension): in place of the two above.
settings-tray-none = Houd Nimbra actief op de achtergrond
settings-tray-none-detail = Als je het venster sluit, blijft Nimbra actief, haalt e-mail op en stuurt je meldingen. Open Nimbra opnieuw om het venster terug te halen, of druk daarin op { -mod }Q om te stoppen.
settings-auto-update = Werk automatisch bij
# What the update check does: where it looks differs (the Mac's feed is on nimbra.me,
# Windows' on Nimbra's GitHub releases, Linux's package source).
settings-auto-update-detail =
    { $os ->
        [macos] Zoekt om de paar uur op nimbra.me naar een nieuwe versie, downloadt die op de achtergrond en vraagt je om te herstarten. De controle verstuurt niets behalve het verzoek.
        [windows] Zoekt om de paar uur in de releases van Nimbra op GitHub naar een nieuwe versie, downloadt die op de achtergrond en vraagt je om te herstarten. De controle verstuurt niets behalve het verzoek.
       *[linux] Zoekt om de paar uur op nimbra.me naar een nieuwe versie en biedt die aan. Je systeem installeert die uit de pakketbron van Nimbra, daarna herstart je. De controle verstuurt niets behalve het verzoek.
    }
settings-auto-update-detail-github = Zoekt om de paar uur in de releases van Nimbra op GitHub naar een nieuwe versie, downloadt die op de achtergrond en vraagt je om te herstarten. De controle verstuurt niets behalve het verzoek.
settings-mail-app = Standaard-mailapp
settings-mail-app-make-default = Maak standaard
settings-mail-app-windows = Opent Instellingen van Windows, waar je Nimbra kiest voor e-mail.

# Settings › Accounts

settings-account-add = Voeg account toe
settings-no-account = Nog geen account
settings-drag-to-reorder = Sleep om de volgorde te wijzigen
# Tooltips of an account's photo.
settings-account-choose-picture = Kies een afbeelding
settings-account-remove-picture = Verwijder afbeelding
settings-account-sign-in-again = Log opnieuw in
settings-account-sign-in-again-tip = Log in met een nieuw wachtwoord of nieuwe API-sleutel
# A Fastmail account's button, for a new API token.
settings-account-new-token = Nieuwe token
settings-account-new-token-tip = Log in met een nieuwe API-token
settings-account-photo-sign-in-tip = Om je Microsoft-foto te tonen
settings-account-photo-microsoft = Toon je Microsoft-foto
settings-account-photo-microsoft-detail = Klik hierboven op Log opnieuw in zodat Microsoft hem deelt. Tot die tijd kun je een eigen afbeelding kiezen.
settings-account-photo-google = Toon je Google-foto
settings-account-photo-google-detail = Sta je basisprofiel één keer toe in je browser, met ditzelfde account.
settings-account-photo-allow = Sta toe
settings-account-photo-letter = Een letter in plaats van je foto?
settings-account-photo-letter-detail = Google geeft elke app deze afbeelding. Voor je eigen foto moet de People API aan staan in het Google Cloud-project van Nimbra.
settings-account-photo-check-again = Controleer opnieuw
settings-account-photo-none = Google heeft geen foto voor dit account
settings-account-photo-none-detail = Als je er een hebt ingesteld, houdt je Workspace-beheerder die misschien weg van apps.

# Settings › Appearance

settings-theme = Thema
settings-theme-system = Systeem
settings-theme-light = Licht
settings-theme-dark = Donker
settings-colors = Kleuren
# The sets of colours' names.
settings-colors-nimbra = Nimbra
settings-colors-mono = Mono
settings-colors-one = One
settings-colors-nord = Nord
settings-colors-jetbrains = JetBrains
settings-colors-meridian = Meridian
settings-colors-catppuccin = Catppuccin
settings-colors-tokyonight = Tokyo Night
settings-colors-gruvbox = Gruvbox
settings-colors-rosepine = Rosé Pine
settings-colors-custom = Aangepast
settings-theme-json = Thema als JSON
settings-theme-json-detail = Kopieer deze kleuren om ze te delen, of plak een thema dat iemand heeft gedeeld.
settings-theme-json-copied = Gekopieerd. Plak het ergens om het te delen.
settings-theme-json-pasted = Het geplakte thema staat nu in je aangepaste kleuren
settings-theme-json-pasted-name = ‘{ $name }’ staat nu in je aangepaste kleuren
settings-theme-json-none = Er staat geen thema op het klembord. Kopieer de JSON en plak die hier.
settings-theme-json-bad-color = { $field } is ‘{ $value }’, geen kleur zoals #6e5cf6
settings-community-themes = Thema’s van de community
settings-community-themes-detail = Een galerie in je browser: kopieer daar een thema en plak het hier.
settings-community-themes-open = Bekijken
settings-custom-start = Beginnen met
settings-custom-start-detail = Kopieert de lichte en donkere kleuren van een set om ze daarna aan te passen
settings-custom-start-pick = Kies…
settings-custom-editing = Bewerken
settings-custom-editing-detail = Het lichte en het donkere thema hebben elk hun eigen kleuren
settings-custom-background = Achtergrond
settings-custom-text = Tekst
settings-custom-sidebar = Zijbalk
settings-custom-sidebar-text = Tekst in de zijbalk
settings-custom-icons = Pictogrammen in de zijbalk
settings-custom-icons-detail = Mappen en labels elk in hun eigen kleur, of allemaal in de tekstkleur van de zijbalk
settings-custom-icons-color = Meerkleurig
settings-custom-icons-plain = Eén kleur
settings-custom-accent = Accent
settings-custom-gradient-end = Einde van verloop
settings-custom-alert = Verwijderen en meldingen
settings-custom-star = Sterren en herinneringen
settings-custom-done = Klaar
settings-custom-hex-detail = Een hexkleur, of een van deze
settings-custom-low-contrast = Sommige tekst is mogelijk moeilijk leesbaar op de achtergrond
settings-custom-send = Versturen
settings-interface-size = Interfacegrootte
settings-interface-size-detail = Alles in de vensters van Nimbra ({ -alt }{ -mod }+ en { -alt }{ -mod }−)
settings-follow-text-size = Tekstgrootte van het systeem volgen
settings-follow-text-size-detail = De interfacegrootte groeit mee met de tekstgrootte uit de toegankelijkheidsinstellingen van het systeem
settings-text-size = Tekstgrootte van e-mail
# { $size } is the size's name, in lowercase ("default").
settings-text-size-detail = De tekst van je e-mails: { $size } ({ -mod }+ en { -mod }−)
settings-contrast = Contrast
settings-contrast-detail = Verhoogd tekent tekst en randen krachtiger. Systeem volgt de toegankelijkheidsinstellingen van het systeem.
settings-contrast-system = Systeem
settings-contrast-increased = Verhoogd
settings-scrollbars = Schuifbalken tonen
settings-scrollbars-detail = Een balk naast elke lijst en e-mail die scrolt, om te zien waar je bent en te slepen.
settings-app-icon = Appsymbool
settings-inbox-type = Type inbox
settings-inbox-categories-off = Uit
settings-inbox-categories-categories = Categorieën
settings-inbox-categories-important-other = Belangrijk en overig
settings-inbox-default = Standaard
settings-inbox-starred-first = Met ster eerst
settings-reading-pane = Leesvenster
settings-pane-right = Rechts van lijst
settings-pane-below = Onder lijst
settings-pane-no-split = Niet gesplitst
settings-density = Dichtheid
settings-density-default = Standaard
settings-density-comfortable = Ruim
settings-density-compact = Compact
settings-separation = Tussen berichten
settings-separation-none = Niets
settings-separation-lines = Lijnen
settings-separation-stripes = Strepen
settings-subject-own-line = Onderwerp op eigen regel
settings-subject-own-line-detail = In de berichtenlijst staat het begin van de e-mail onder het onderwerp.
settings-two-line-preview = Voorbeeld op twee regels
settings-two-line-preview-detail = Onder het onderwerp neemt het begin van de e-mail twee regels in, in de hoogte van één.
settings-unread-stand-out = Ongelezen e-mail laten opvallen
settings-unread-stand-out-detail = Ongelezen e-mail vet, gelezen e-mail rustiger.
settings-account-colors = Accountkleuren
settings-account-colors-detail = In een lijst van meerdere accounts, zoals Alle inboxen, toont een smalle balk links van elke e-mail de kleur van zijn account. Een ring in dezelfde kleur staat rond de foto van het account in de zijbalk: klik daar met rechts op het account om de kleur te wijzigen.
settings-inbox-zero = Inbox zero
# What Inbox Zero shows: the sun or the moon as the clock puts them, or the old big headline.
settings-inbox-zero-daylight = Zon en maan
settings-inbox-zero-classic = Klassiek
settings-row-buttons = Knoppen bij een gesprek, maximaal vier
settings-worded-buttons = Tekst op de knoppen van de knoppenbalk
settings-worded-buttons-detail = Waar ruimte is, met ook Beantwoord, Beantwoord allen en Stuur door.
settings-column-titles = Kolomtitels
settings-column-titles-detail = Afzender, Onderwerp en Ontvangen boven de lijst.
settings-checkboxes = Selectievakjes altijd tonen
settings-checkboxes-detail = In plaats van de foto’s van afzenders, niet alleen onder de aanwijzer.
settings-mailbox-names = Namen van mailboxen
settings-mailbox-names-detail = Hoe Verstuurd, Klaar, Spam en Prullenmand heten. Op de server verandert niets.
# The mark on an email to come back to: a star, or a flag as in Apple Mail and Outlook.
settings-mark = Ster of vlag
settings-mark-detail = Hoe een e-mail die je markeert om op terug te komen eruitziet. In andere mailapps zijn het dezelfde markering.
settings-mark-star = Ster
settings-mark-flag = Vlag
settings-row-button-done = Markeren als klaar
settings-row-button-snooze = Uitstellen
settings-row-button-remind = Herinner me als er geen antwoord komt
settings-row-button-read = Markeren als gelezen of ongelezen
settings-row-button-star = Ster
settings-row-button-trash = Naar prullenmand
settings-row-button-spam = Spam melden
settings-newest-first = Nieuwste bericht eerst
settings-newest-first-detail = Gesprekken openen met het nieuwste bericht bovenaan.
settings-conversations = Berichten groeperen in gesprekken
settings-conversations-detail = Antwoorden staan samen op één rij. Uit, toont de lijst elke e-mail apart.
settings-group-by-sender = E-mail groeperen op afzender
settings-group-by-sender-detail = Gesprekken met één persoon of dienst delen één rij.
# Settings › Appearance: layouts to start from. { $preset } is one's name: Nimbra, Gmail,
# Apple Mail or Outlook.
settings-presets = Voorinstellingen
settings-presets-detail = Een indeling om mee te beginnen. Bepaalt het leesvenster, de lijst, de knoppenbalk en de namen van mailboxen, en ook gesprekken, de volgorde van berichten en waar een nieuw bericht opent. Daarna kun je alles apart wijzigen.
settings-presets-changed =
    { $n ->
        [one] Eén instelling gewijzigd ten opzichte van { $preset }
       *[other] { $n } instellingen gewijzigd ten opzichte van { $preset }
    }
# The dialog before a preset replaces settings changed by hand.
settings-presets-title = Voorinstelling { $preset } gebruiken?
settings-presets-confirm = Gebruik { $preset }
settings-presets-asks =
    { $n ->
        [one] Dit vervangt de ene indelingsinstelling die je hebt gewijzigd.
       *[other] Dit vervangt de { $n } indelingsinstellingen die je hebt gewijzigd.
    }
settings-deduplicate-mail = Dubbele e-mails samenvoegen
settings-deduplicate-mail-detail = Als dezelfde e-mail in meerdere van je accounts aankomt, toont Alle inboxen die als één rij en krijg je maar één melding. Wat je ermee doet, geldt voor elke kopie.
settings-pictures = Profielfoto’s

# The mail text size's names, in Settings and over each message.
settings-text-size-small = Klein
settings-text-size-default = Standaard
settings-text-size-medium = Middel
settings-text-size-large = Groot
settings-text-size-extra-large = Extra groot
settings-text-size-huge = Enorm
settings-text-size-largest = Grootst
# The popover's line and a notice: { $size } is the size's name ("Large text size").
settings-text-size-named = Tekstgrootte: { $size }
settings-text-size-back-to-default = Terug naar standaard

# The app icons' names (Settings › Appearance › App Icon).
settings-app-icon-nimbra = Automatisch
settings-app-icon-nimbra-light = Nimbra licht
settings-app-icon-nimbra-dark = Nimbra donker
settings-app-icon-daybreak = Dageraad
settings-app-icon-borealis = Borealis
settings-app-icon-ember = Gloed
settings-app-icon-tide = Getij
settings-app-icon-graphite = Grafiet
settings-app-icon-paper = Papier
settings-app-icon-full-moon = Volle maan
settings-app-icon-synthwave = Synthwave
settings-app-icon-sakura = Sakura
settings-app-icon-spectrum = Spectrum
settings-app-icon-luxe = Luxe
settings-app-icon-blue-moon = Blauwe maan
settings-app-icon-lunar-tide = Maangetij
settings-app-icon-starlight = Sterrenlicht
settings-app-icon-detail = Zichtbaar in { -dock }, ook als Nimbra gesloten is.

# Settings › Privacy & Security › Contacts and Profile Pictures

settings-contacts = Contacten
settings-apple-contacts = Apple Contacten
# The buttons under what went wrong with Apple Contacts.
settings-contacts-try-again = Probeer opnieuw
settings-contacts-allow = Sta toegang toe
settings-contacts-open-settings = Open Systeeminstellingen
settings-encrypted-dns = Versleutelde DNS
settings-encrypted-dns-detail = Opzoekingen van afbeeldingen gaan via HTTPS naar 1.1.1.1.

# Settings › Reading

settings-mark-read = Markeer als gelezen
settings-mark-read-opened = Bij openen
settings-mark-read-after =
    { $n ->
        [one] Na { $n } seconde
       *[other] Na { $n } seconden
    }
settings-mark-read-manually = Handmatig
settings-keep-read = Houd gelezen mail in Ongelezen
settings-keep-read-detail = Een gesprek dat je opent in Ongelezen, blijft in de lijst staan tot je de lijst verlaat en terugkomt.
settings-space-next-unread = Spatie opent het volgende ongelezen bericht
settings-space-next-unread-detail = Aan het einde van een bericht gaat de spatiebalk door naar het volgende ongelezen gesprek.
# Where in the message list a message lands: top, middle or bottom.
settings-landing = Volgend bericht verschijnt
settings-landing-detail = Als ↓ of J naar een bericht gaat dat niet volledig in beeld is.
settings-landing-top = Bovenaan
settings-landing-middle = In het midden
settings-landing-bottom = Onderaan
settings-attachments = Bijlagen tonen
settings-attachments-below = Onder het bericht
settings-attachments-above = Boven het bericht
settings-file-pictures = Toon miniaturen van bijlagen
settings-file-pictures-detail = Afbeeldingen, gedownload wanneer je een bericht met maximaal 5 MB aan bijlagen opent. Nooit in Spam.
settings-file-pictures-detail-pdf = Afbeeldingen en pdf’s, gedownload wanneer je een bericht met maximaal 5 MB aan bijlagen opent. Nooit in Spam.
settings-original = Toon originele opmaak
settings-original-detail = Druk op ⇧V om één bericht te wisselen.
settings-renderer = E-mailweergave
settings-renderer-detail = Blitz tekent e-mails in Nimbra zelf, in Rust. Het is nieuw: sommige e-mails kunnen er verkeerd uitzien.
settings-renderer-no-webkit = WebKit werkt niet op deze computer, dus Blitz tekent de e-mails.
settings-editor = Berichteditor
settings-editor-detail = Nimbra’s eigen editor is nieuw. Hij geldt voor berichten die vanaf nu worden geopend; een bericht dat hij niet volledig kan behouden, opent in die van WebKit.
settings-editor-no-webkit = WebKit werkt niet op deze computer, dus berichten worden in Nimbra’s eigen editor geschreven.
settings-editor-forced = NIMBRA_EDITOR kiest voor deze sessie de editor { $editor }; de keuze hier geldt vanaf de volgende start zonder die variabele.
settings-renderer-forced = NIMBRA_HTML laat { $engine } in deze sessie de e-mails tekenen; de keuze hier geldt vanaf de volgende start zonder die variabele.
settings-images = Laad externe afbeeldingen
settings-images-detail = Afbeeldingen kunnen afzenders laten weten dat je hun e-mail hebt geopend.
settings-images-from = Afbeeldingen altijd laden van
settings-images-from-what = Hun externe afbeeldingen laden ook als afbeeldingen uit staan, als de e-mail bewijst dat hij van hen komt.
settings-images-from-how = Kies ‘Altijd van’ onder ‘Laad afbeeldingen’ in een van hun e-mails om een afzender of domein toe te voegen.
settings-images-from-none = Nog niemand
settings-images-from-remove = Verwijder
settings-reader-images = Toon afbeeldingen in de lezerweergave
settings-reader-images-detail = Zet uit om rustig te lezen. Je kunt de afbeeldingen van een e-mail nog steeds tonen.
settings-dark-emails = Maak e-mails donker in donker thema
settings-dark-emails-detail = Afbeeldingen behouden hun kleuren.

# Settings › Composing

settings-undo-send = Versturen ongedaan maken
settings-undo-send-off = Uit
settings-quote = Neem het origineel op in antwoorden
settings-done-after-answer = Markeer als klaar na beantwoorden of doorsturen
settings-done-after-answer-detail = Zodra het verstuurd is, verlaat het gesprek de inbox, net als bij Klaar.
settings-send-from = Verstuur nieuwe berichten vanaf
settings-send-from-detail = Gebruikt bij Alle inboxen en voor links uit andere apps. Bij één account wordt het eigen adres daarvan gebruikt.

# Settings › Composing › Addresses

settings-addresses = Adressen
settings-addresses-no-account = Voeg een account toe om vanaf de andere adressen ervan te versturen.
settings-addresses-account = Account
settings-addresses-account-gmail = De adressen waarvandaan dit account kan versturen, zoals Gmail ze toont.
settings-addresses-account-jmap = De adressen waarvandaan dit account kan versturen, zoals de server ze toont, en alle die je toevoegt.
settings-addresses-account-other = Andere adressen waarvandaan dit account verstuurt. Een antwoord gaat uit vanaf het adres waar het bericht naartoe was gestuurd.
settings-addresses-name = Je naam
settings-addresses-name-detail = E-mail vanaf dit adres gaat met deze naam de deur uit, zoals in “Jan Jansen <jan@jansen.nl>”. Laat het leeg om alleen het adres te versturen.
settings-always-bcc = Altijd Bcc
settings-always-bcc-detail = Elk bericht dat dit account verstuurt, ook antwoorden en doorgestuurde berichten, gaat als Bcc naar deze adressen. Scheid ze met komma’s. Haal er een uit een bericht weg in de Bcc.
# { $address } is where replies go.
settings-addresses-reply-to = Antwoorden gaan naar { $address }
# A pill beside an address that Gmail lists.
settings-addresses-from-gmail = Uit Gmail
# A pill: { $server } is the SMTP server Gmail sends the address's mail through.
settings-addresses-via = Via { $server }
# A pill: { $server } is the provider's name ("Fastmail").
settings-addresses-from-server = Uit { $server }
settings-addresses-gmail-default = Nieuwe berichten beginnen ermee, zoals in Gmail.
settings-addresses-default = Standaard
settings-addresses-make-default = Maak standaard
settings-addresses-default-detail = Nieuwe berichten beginnen ermee, in dit account en in Alle inboxen.
settings-addresses-remove = Verwijder adres
settings-addresses-unaligned = Gmail verstuurt het vanaf de eigen servers, dus sommige ontvangers zien het misschien als spam. Verstuur het in Gmail via de eigen SMTP-server van het adres, of voeg Gmail toe aan de SPF en DKIM van het domein.
settings-addresses-add-gmail = Voeg een adres toe
settings-addresses-add-gmail-detail = Gmail controleert eerst of het van jou is. Nimbra neemt het over zodra het klaar is.
settings-addresses-open-gmail = Open Gmail-instellingen
settings-addresses-add = Voeg toe
# Under the card of addresses.
settings-addresses-caption-gmail = Deze komen uit Verzenden als in Gmail en blijven daarmee gelijk. Gmail verstuurt pas vanaf een adres als het daar is bevestigd.
settings-addresses-caption-jmap = Voeg een adres eerst toe als identiteit in de instellingen van je provider. Nimbra neemt het over zodra het klaar is, en verstuurt alleen vanaf een getypt adres als een identiteit het dekt.
settings-addresses-caption-other = Stel het adres eerst in bij je e-mailprovider. Nimbra verstuurt ermee via de server van dit account, en een server die het niet kent, kan het bericht weigeren of het vanaf je eigen adres versturen.
# Why an address typed in could not be added.
settings-addresses-not-an-address = Dat is geen e-mailadres.
settings-addresses-own-address = Dat is het eigen adres van het account.
settings-addresses-already-there = Dat adres staat er al.

# Settings › Composing › Signatures

settings-signatures = Handtekeningen
settings-signatures-by-address = Handtekeningen per adres
settings-signature-gmail-own = Gmail heeft een handtekening voor dit adres. Gebruik die als standaard voor het account.
settings-signature-use-gmail = Gebruik die van Gmail
settings-signature-use-gmail-tip = Voegt de handtekening toe die Gmail voor dit adres heeft
settings-signature-account-default = Standaard voor account
settings-signature-none = Geen handtekening
settings-signatures-no-account = Voeg een account toe om het handtekeningen te geven.
settings-signatures-account = Elk account heeft zijn eigen handtekeningen, plus de gedeelde.
# A notice: { $n } is how many signatures an account can have.
settings-signature-limit = Een account kan { $n } handtekeningen hebben.
settings-signature-new = Nieuwe handtekening
settings-signature-sent-with = Verzonden met Nimbra
# Beside the default signature, and its badge.
settings-signature-default = Standaard
settings-signature-make-default = Maak standaard
settings-signature-none-detail-empty = Berichten van dit account hebben geen handtekening. Maak er een met Nieuwe handtekening.
settings-signature-none-detail = Berichten van dit account beginnen zonder handtekening. Kies er een in het opstelvenster wanneer je wilt.
settings-signature-shared = Gebruik in elk account
settings-signature-shared-detail = Dezelfde handtekening in al je accounts. Een wijziging hier geldt voor allemaal.
# Over the signature's name field (shown in capitals).
settings-signature-name = Naam
settings-signature-delete = Verwijder handtekening
# The editor's three forms.
settings-signature-text = Tekst
settings-signature-html = HTML
settings-signature-preview = Voorvertoning
settings-signature-mode-a11y = Opmaak van handtekening
settings-signature-text-hint = Opgemaakt als een bericht: { -mod }B, { -mod }I, { -mod }U en { -mod }K voor links.
settings-signature-html-hint = Scripts, formulieren en onveilige links worden bij het bewaren verwijderd.
settings-signature-preview-hint = Afbeeldingen worden op deze { -device } bewaard.
settings-signature-image-private = Een afbeelding kon niet worden geladen: het adres ligt op een privénetwerk. Gebruik ‘Voeg afbeelding toe…’ om haar uit een bestand toe te voegen.
settings-signature-image-failed = Een afbeelding kon niet worden geladen. Controleer het adres of probeer het opnieuw met ‘Vernieuw afbeeldingen’.
settings-signature-refresh-images = Vernieuw afbeeldingen
settings-signature-ai-tip = Maken met schrijfhulp
settings-signature-ai-placeholder = Beschrijf je handtekening: naam, functie, telefoon, links…
settings-signature-ai-change = Vraag om een wijziging: kleiner, een link, twee kolommen…
settings-signature-ai-hint = Zeg wat erin moet: je naam, functie, bedrijf, telefoon, website en kleuren. Geef voor een logo het https://-adres. Elk antwoord vervangt de handtekening, en Herstel haalt de vorige terug.
settings-signature-ai-go = Maak
settings-signature-ai-stop = Stop
settings-signature-ai-writing = Je handtekening wordt geschreven…
settings-signature-ai-notice = Dit stuurt wat je vraagt, en je huidige handtekening, naar { $provider }, onder diens voorwaarden. Dit wordt maar één keer gevraagd.
settings-signature-ai-undo = Herstel
settings-signature-ai-undo-tip = Terug naar de handtekening van voordat schrijfhulp hem veranderde
settings-signature-html-only = Deze handtekening bevat HTML die de teksteditor niet kan behouden. Wijzig hem in HTML.
settings-signature-edit-html = Wijzig in HTML
settings-signature-empty = Deze handtekening is leeg.
settings-signature-placeholder = Schrijf je handtekening…
# The signature's picture (a logo), in rows under its editor. It is sent inside each
# message, not as an attachment.
settings-signature-picture = Afbeelding
settings-signature-picture-detail = Een logo of foto: PNG, JPEG, GIF of WebP. Hij staat in elk bericht, niet als bijlage. Hij komt op de plek van de cursor: sleep om hem te verplaatsen en klik erop om het formaat te wijzigen.
settings-signature-picture-add = Voeg afbeelding toe…
# On the button while the chosen file is being prepared.
settings-signature-picture-adding = Toevoegen…
# The Open dialog's button.
settings-signature-picture-prompt = Kies
# Why the file chosen could not be the picture.
settings-signature-picture-unreadable = Het bestand kon niet worden gelezen.
settings-signature-picture-too-large = Dat bestand is groter dan 10 MB. Kies een kleiner bestand.
settings-signature-picture-not-picture = Nimbra kan dat bestand niet gebruiken. Kies een PNG-, JPEG-, GIF- of WebP-afbeelding.
settings-signature-picture-too-detailed = Die afbeelding is te gedetailleerd voor een handtekening. Een eenvoudiger logo werkt het best.
settings-signature-picture-not-saved = De afbeelding kon niet op deze { -device } worden bewaard.

# The dialog before deleting a signature. { $name } is its name.
settings-signature-delete-title = “{ $name }” verwijderen?
settings-signature-delete-shared = Hij is gedeeld, dus elk account raakt hem kwijt. Al verstuurde berichten en concepten houden hem zoals hij is.
settings-signature-delete-detail = Nieuwe berichten kunnen hem niet meer gebruiken. Al verstuurde berichten en concepten houden hem zoals hij is.
settings-signature-delete-confirm = Verwijder

# Settings › Shortcuts
# { $preset } is a set of keys to start from, named after an app: Nimbra, Gmail, Apple
# Mail or Outlook.

settings-shortcuts-keys-like = Toetsen zoals
# Under "Keys like": how many shortcuts were changed from the preset's.
settings-shortcuts-changed-from =
    { $n ->
        [one] Eén gewijzigd ten opzichte van { $preset }
       *[other] { $n } gewijzigd ten opzichte van { $preset }
    }
# The dialog before putting every shortcut back.
settings-shortcuts-reset-title = Alle sneltoetsen herstellen?
settings-shortcuts-reset-confirm = Herstel
settings-shortcuts-reset-own =
    { $n ->
        [one] De ene sneltoets die je hebt gewijzigd, krijgt weer zijn eigen toetsen.
       *[other] De { $n } sneltoetsen die je hebt gewijzigd, krijgen weer hun eigen toetsen.
    }
settings-shortcuts-reset-to =
    { $n ->
        [one] De ene sneltoets die je hebt gewijzigd, krijgt weer de toetsen van { $preset }.
       *[other] De { $n } sneltoetsen die je hebt gewijzigd, krijgen weer de toetsen van { $preset }.
    }
# The dialog before taking another preset's keys over keys changed by hand.
settings-shortcuts-preset-title = Sneltoetsen van { $preset } gebruiken?
settings-shortcuts-preset-confirm = Gebruik die van { $preset }
settings-shortcuts-preset-detail =
    { $n ->
        [one] De ene sneltoets die je hebt gewijzigd, krijgt ook de toetsen van { $preset }.
       *[other] De { $n } sneltoetsen die je hebt gewijzigd, krijgen ook de toetsen van { $preset }.
    }

# Settings › Notifications

settings-notify = Meld nieuwe e-mail
settings-mute-new-mail = Meldingen voor nieuwe e-mail dempen
settings-mute-spaces = Ruimtes dempen
# Under a switch the system's settings keep from working.
settings-notifications-blocked = Uitgeschakeld voor Nimbra in { -notification-settings }.
# Setup in the macOS Notifications pane. Allow Notifications is the system switch.
settings-notification-send-test = Stuur test
settings-notification-testing = Wachten op het systeem…
settings-notification-failed = Kan geen melding sturen. Controleer je systeeminstellingen.
settings-guide-ask = Meldingen voor nieuwe e-mail toestaan
settings-guide-ask-detail = Je { -device } vraagt of Nimbra je meldingen mag sturen.
settings-guide-allow = Vraag toestemming
settings-guide-prompt = Wachten op toestemming
settings-guide-prompt-detail = Kies ‘Sta toe’ in het verzoek van { -os }.
settings-guide-checking = Berichtgevingsinstellingen controleren…
settings-guide-bundle = Open Nimbra.app om meldingen in te stellen.
settings-guide-unavailable = Kan de berichtgevingsinstellingen niet openen
settings-guide-manual = Open Systeeminstellingen › Berichtgeving › Nimbra en kom dan hier terug.
settings-guide-blocked = Meldingen staan uit voor Nimbra op deze { -device }
settings-guide-still-blocked = Meldingen staan nog uit in Systeeminstellingen
settings-guide-still-quiet = Stroken staan nog uit in Systeeminstellingen
settings-guide-allow-detail = Zet in Systeeminstellingen › Berichtgeving › Nimbra ‘Sta berichtgeving toe’ aan. Kom hier terug om te testen.
settings-guide-quiet = Stroken staan uit
settings-guide-banner-detail = Kies in Systeeminstellingen › Berichtgeving › Nimbra ‘Stroken’ of ‘Meldingen’. Kom hier terug om te testen.
settings-guide-open = Open Systeeminstellingen
settings-guide-check = Controleer opnieuw
settings-guide-ready = Meldingen zijn toegestaan
settings-guide-sample = Dit is een testmelding van Nimbra.
settings-guide-test-detail = Stuur een teststrook zonder je e-mail te gebruiken.
settings-guide-confirm = Heb je de teststrook gezien?
settings-guide-seen = Ja, gezien
settings-guide-not-seen = Nee
settings-guide-done = Meldingen werken
settings-guide-missing = Controleer Focus en stroken
settings-guide-focus = Controleer in het bedieningspaneel of een focus Nimbra dempt. Kies in Systeeminstellingen › Berichtgeving › Nimbra ‘Stroken’ of ‘Meldingen’. Probeer het dan opnieuw.
settings-notify-about = Meld voor
settings-notify-inbox = Inbox
settings-notify-all-folders = Alle mappen
settings-notify-all-folders-detail = Ook je eigen mappen en labels. Nooit Spam, Prullenmand of Verstuurd.
settings-notify-except = Behalve
settings-notify-except-detail = Mail hierin geeft nooit een melding.
settings-notify-except-detail-inbox = Mail hierin geeft nooit een melding, ook niet in je inbox.
settings-notify-except-add = Toevoegen
settings-notify-unmute = { $name } niet meer dempen
settings-notify-muted = Gedempt
settings-notify-except-idle = { $name } telt alleen bij Alle mappen: mail die hier wordt opgeborgen, geeft toch al geen melding.
settings-sound = Speel een geluid af
settings-sound-hear = Beluister
settings-notification-pictures = Toon foto’s van afzenders
settings-notification-buttons = Knoppen in meldingen
settings-badge = Badge op appsymbool
# macOS: the unread count beside Nimbra's icon in the menu bar, and why it is greyed out
# while that icon is off (Settings › General).
settings-menu-bar-count = Toon aantal ongelezen in de menubalk
settings-menu-bar-count-off = Zet Toon Nimbra in de menubalk aan bij Algemeen om dit te gebruiken.
settings-badge-counts = Aantal in badge
settings-badge-spaces = Ruimtes in de badge

# Settings › Privacy & Security

settings-mail-here = E-mail op deze { -device }
settings-keep-mail = Bewaar e-mail op deze { -device } voor
settings-keep-mail-every = Voor alle accounts. Een account kan een eigen keuze hebben op zijn pagina onder Accounts.
# How far back mail is kept.
settings-keep-weeks =
    { $n ->
        [one] { $n } week
       *[other] { $n } weken
    }
settings-keep-months =
    { $n ->
        [one] { $n } maand
       *[other] { $n } maanden
    }
settings-keep-years =
    { $n ->
        [one] { $n } jaar
       *[other] { $n } jaar
    }
settings-keep-everything = Alles
settings-clear = Wis e-mail op deze { -device }
settings-clear-detail = Je e-mail blijft op de server en wordt opnieuw gedownload wanneer nodig.
settings-clear-detail-contacts = Je e-mail blijft op de server en wordt opnieuw gedownload wanneer nodig. Wat Nimbra uit Apple Contacten bewaart, wordt ook verwijderd, en Apple Contacten wordt uitgeschakeld.
settings-clear-button = Wis
# Privacy's Clear: every account's mail.
settings-clear-all-button = Wis alles
# The Clear button once clicked, asking for a second click.
settings-clear-armed = Klik nogmaals om te wissen
# Every account's mail on this device. { $size } is a size such as "4.8 GB".
settings-used = Gebruikt op deze { -device }
# { $messages } is settings-messages; { $accounts } is how many accounts.
settings-used-detail =
    { $accounts ->
        [one] { $messages } in 1 account
       *[other] { $messages } in { $accounts } accounts
    }
# How many messages are kept. { $count } is the number, written for the language.
settings-messages =
    { $n ->
        [one] { $count } bericht
       *[other] { $count } berichten
    }
# The storage bar's key. { $size }, { $free } and { $total } are sizes such as "4.8 GB".
settings-storage-nimbra = Nimbra · { $size }
settings-storage-this-account = Dit account · { $size }
settings-storage-other-accounts = Andere accounts · { $size }
settings-storage-other-apps = Andere apps · { $size }
settings-storage-free = Vrij · { $free } van { $total }
settings-usage-counts = Anonieme gebruikstelling
settings-usage-counts-detail = Elke start stuurt één telling met de versies van de app en { -os }: geen ID, geen adres, niets over je e-mail. Zo weten we hoeveel mensen Nimbra gebruiken.
# What Nimbra does to keep mail private, under the settings.
settings-fact-encrypted = Versleuteld op schijf
settings-fact-encrypted-detail =
    { $os ->
        [macos] E-mail op deze { -device } is vergrendeld met een sleutel die alleen in je sleutelhanger staat.
        [windows] E-mail op deze { -device } is vergrendeld met een sleutel die alleen in Windows Referentiebeheer staat.
       *[linux] E-mail op deze { -device } is vergrendeld met een sleutel die alleen in je aanmeldsleutelbos staat.
    }
settings-fact-sign-ins =
    { $os ->
        [macos] Inloggegevens in de sleutelhanger
        [windows] Inloggegevens in Referentiebeheer
       *[linux] Inloggegevens in de sleutelbos
    }
settings-fact-sign-ins-detail = Wachtwoorden en inloggegevens worden nooit naar een bestand geschreven.
settings-fact-scopes = Alleen wat nodig is
settings-fact-scopes-detail = Nimbra vraagt om te lezen, te ordenen en te versturen. Definitief verwijderen wordt één keer gevraagd.
settings-fact-safe = E-mail wordt veilig getoond
settings-fact-safe-detail = Scripts worden nooit uitgevoerd en links openen in je browser. Externe afbeeldingen, die afzenders kunnen laten weten dat je hun e-mail hebt geopend, zijn jouw keuze in Instellingen › Lezen.
settings-shortcuts-how = Klik op een sneltoets om hem te wijzigen. Esc annuleert.
settings-shortcuts-search-clear = Wis
settings-shortcuts-no-match = Geen overeenkomende sneltoetsen
# { $query } is what was typed in the search.
settings-shortcuts-no-match-detail = Niets heet “{ $query }”. Probeer een ander woord.
settings-shortcuts-reset-all = Herstel alle sneltoetsen
# In a shortcut's field while its new key is typed.
settings-shortcuts-type = Typ een sneltoets
settings-shortcuts-no-key = Geen toets
# The tooltip of a shortcut's reset button (its own keys follow).
settings-shortcuts-reset-one = Herstel
settings-shortcuts-replace = Vervang
# The actions that have a key typed: { $one } and { $two } are their names.
settings-shortcuts-two = { $one } en { $two }
settings-shortcuts-more = { $one }, { $two } en nog { $n }
# { $key } is the keys, { $names } the actions that have them.
settings-shortcuts-take-back = De toetsen ervan ({ $key }) worden nu gebruikt door { $names }. Terugnemen?
settings-shortcuts-replace-question = { $key } wordt gebruikt door { $names }. Vervangen?
# A key typed for an action that needs a modifier.
settings-shortcuts-needs-chord =
    { $os ->
        [macos] Gebruik hier een toets met ⌘ of ⌃, zodat hij nooit in je bericht typt.
       *[other] Gebruik hier een toets met Ctrl, zodat hij nooit in je bericht typt.
    }
# { $key } is the key typed, { $name } what it does already.
settings-shortcuts-fixed = { $key } is { $name } en kan niet worden gewijzigd.

# Settings › About

# { $version } is Nimbra's version ("1.2.0").
settings-about-version = Versie { $version }
# { $status } is what the last check for a new version found.
settings-about-version-status = Versie { $version } · { $status }
settings-about-restart = Herstart om bij te werken
settings-about-update-now = Werk nu bij
settings-about-updating = Bijwerken…
settings-about-check = Zoek naar updates
settings-about-checking = Zoeken…
settings-about-website = Bezoek website
# Opens the newsletter question again.
settings-about-news = Nimbra-nieuws ontvangen
settings-about-privacy = Privacy
settings-about-terms = Voorwaarden

# Settings › Appearance › Profile Pictures: where sender pictures come from.
settings-source-apple-detail = De foto op de kaart van een persoon in je contacten. Gelezen op deze { -device } en nooit ergens heen gestuurd.
settings-source-business = Bedrijfslogo’s
settings-source-business-detail = Het eigen logo van een bedrijf, alleen bij e-mail waarvan bewezen is dat die ervan komt.
settings-source-gravatar = Gravatar
settings-source-gravatar-detail = De afbeelding die mensen op Gravatar instellen. Gravatar krijgt een hash van hun adres, die eraan gekoppeld kan worden, en je IP-adres.
settings-source-website = Websitesymbolen
settings-source-website-detail = Het symbool van de bedrijfswebsite van de afzender. Die website ziet je IP-adres.
settings-source-google = Google-symbolen
settings-source-google-detail = Hetzelfde symbool zoals Google het bewaart, voor websites die apps weren. Google ziet het domein van de afzender en je IP-adres.
# A picture in a signature's preview not downloaded yet; { $alt } is its description.
settings-signature-image = Afbeelding
settings-signature-image-alt = Afbeelding: { $alt }

# Settings › Accounts › an account's page (its pencil button).
settings-account-edit = Account bewerken
# What the user calls the account, shown in the sidebar instead of its address.
settings-account-nickname = Naam
settings-account-nickname-detail = Staat in de zijbalk in plaats van het adres. Wordt nooit verstuurd.
settings-account-picture = Afbeelding
settings-account-site-icon = Websitesymbool gebruiken
settings-account-site-icon-detail = Gebruikt het symbool van { $site } als afbeelding van dit account. De website ziet je IP-adres, nooit je e-mailadres.
settings-account-color = Kleur
settings-account-color-detail = Kleurt de selectie in de zijbalk zolang dit account getoond wordt. Markeert ook de e-mails ervan als Accountkleuren aanstaat, bij Uiterlijk.
settings-account-avatar-color = Avatarkleur
settings-account-avatar-color-detail = Achter je initialen overal waar geen foto is, ook bij je eigen e-mail.
settings-inbox-categories = Inboxcategorieën
settings-inbox-categories-detail = Categorieën (Personen, Meldingen, Nieuwsbrieven) of Belangrijk en Overig.
settings-gmail-sorting = Ook in Gmail sorteren
settings-gmail-sorting-detail = Verplaatst automatische e-mails ook in Gmail zelf uit Primair en laat je kiezen waar de e-mail van een afzender komt.
settings-important-only = Alleen melden bij belangrijke mail
settings-important-only-categories = Alleen Personen en Meldingen.
settings-important-only-important = Alleen Belangrijk.
settings-mailbox-behaviors = Gedrag van mailboxen
settings-mailbox-behavior = Gedrag van mailbox
settings-mailbox-archive = Archief
settings-mailbox-archive-detail = Hier komt e-mail die je als klaar markeert. In de zijbalk staat deze map als Klaar, niet onder Mappen.
settings-mailbox-trash = Prullenmand
settings-mailbox-spam = Spam
settings-mailbox-sent = Verstuurd
settings-mailbox-drafts = Concepten
settings-mailbox-server = Standaard van server
settings-mailbox-default = { $name } (standaard)
settings-mailbox-all-mail = Alle e-mail
settings-mailbox-gmail-detail = Archiveren kan ook een label toevoegen. Gmail houdt zijn eigen Prullenmand, Spam, Verzonden en Concepten.
settings-mailbox-missing = De gekozen map staat niet meer op de server, dus de standaard wordt gebruikt.
settings-mailbox-emptied = Legen verwijdert alles in deze map voorgoed.
settings-mailbox-trash-title = “{ $folder }” als Prullenmand gebruiken?
settings-mailbox-spam-title = “{ $folder }” als Spam gebruiken?
settings-mailbox-use-trash = Gebruik als Prullenmand
settings-mailbox-use-spam = Gebruik als Spam
# The group title above signing in again.
settings-account-sign-in = Inloggen
settings-account-change-servers = Servers wijzigen
# { $incoming } and { $outgoing } are the account's IMAP and SMTP server names.
settings-account-servers-detail = Inkomend { $incoming }, uitgaand { $outgoing }. Wijzig ze of het wachtwoord: Nimbra controleert ze voordat het ze bewaart.
settings-account-token-detail = Logt in met een API-token van Fastmail. Maak een nieuw als het oude niet meer werkt.
settings-account-password-detail = Logt in met zijn wachtwoord of een API-sleutel.
settings-account-sign-in-microsoft = Logt in bij Microsoft, in je browser.
settings-account-sign-in-google = Logt in bij Google, in je browser.
# The group title above a Microsoft account's shared mailboxes: Microsoft 365 mailboxes
# its user has Full Access to (such as support@), shown under Shared in the sidebar.
settings-account-shared = Gedeelde mailboxen
settings-account-shared-detail = Mailboxen waartoe je volledige toegang hebt in Microsoft 365, zoals support@. Ze staan onder Gedeeld in de zijbalk.
settings-account-shared-add = Voeg toe
# On the Add button while Nimbra checks with Microsoft that the mailbox can be opened.
settings-account-shared-checking = Controleren…
settings-account-shared-remove = Verwijder gedeelde mailbox
# The group title above the account's mail on this device.
settings-account-storage = Opslag
settings-account-storage-here = Op deze { -device }
# { $messages } is settings-messages; { $date } a month and year, such as "January 2025".
settings-account-storage-detail = { $messages }, bewaard sinds { $date }
settings-account-storage-nothing = Nog niets bewaard
settings-account-clear = Wis de e-mail van dit account
# { $size } is how much it frees, such as "1.2 GB".
settings-account-clear-detail = Maakt ongeveer { $size } vrij. De e-mail blijft op de server en wordt opnieuw gedownload wanneer nodig. Het account blijft ingelogd.

## Assistants: apps like Claude or Cursor that use Nimbra through MCP.

settings-assistants-loading = Laden…
settings-assistants-on = Laat assistenten Nimbra gebruiken
settings-assistants-on-detail = Claude, Cursor en andere apps die MCP spreken, kunnen de accounts bereiken die je toestaat. Er wordt niets gedeeld tot je een niveau voor een account kiest.
settings-assistants-accounts = Accounts
settings-assistants-live = Nu actief in Nimbra
settings-assistants-off = Uit
settings-assistants-read = Lezen
settings-assistants-triage = Ordenen
settings-assistants-drafts = Concepten
settings-assistants-send = Versturen
settings-assistants-off-detail = Assistenten kunnen dit account niet zien.
settings-assistants-read-detail = Assistenten kunnen de e-mail en bijlagen ervan doorzoeken en lezen.
settings-assistants-triage-detail = Ook archiveren, naar de prullenmand verplaatsen, een ster of label geven en e-mail als gelezen of ongelezen markeren.
settings-assistants-drafts-detail = Ook concepten schrijven. Die worden alleen in Concepten bewaard.
settings-assistants-send-detail = Ook vragen om een concept te versturen. Nimbra laat je elk bericht zien, en alleen jouw ja verstuurt het.
# Settings › Assistants MCP: which files on this computer assistants may attach to their drafts.
settings-assistants-files = Bestanden op deze { -device }
settings-assistants-files-label = Bijvoegen bij concepten
settings-assistants-files-none = Niets
# The option that opens the folder picker; once a folder is chosen, the folder's name shows instead.
settings-assistants-files-folder = Kies map…
settings-assistants-files-any = Elk bestand
settings-assistants-files-none-detail = Assistenten kunnen alleen bestanden uit je e-mail bijvoegen en tekstbestanden die ze zelf schrijven.
# { $folder } is the chosen folder's whole path.
settings-assistants-files-folder-detail = Bestanden in { $folder } en de mappen erin.
settings-assistants-files-any-detail = Elk bestand dat je kunt openen, behalve verborgen bestanden en wat het systeem en apps voor zichzelf houden.
settings-assistants-files-any-warning = Een assistent kan elk van je bestanden bij een concept voegen, ook als een e-mail dat vraagt. Bekijk elk bestand voordat je verstuurt.
# The button of the system's folder picker.
settings-assistants-files-choose = Sta toe
settings-assistants-connect-title = Verbind een assistent
settings-assistants-claude-code = Voer dit één keer uit in een terminal om Nimbra aan Claude Code toe te voegen.
settings-assistants-copy = Kopieer
settings-assistants-copied = Gekopieerd. Plak het waar de assistent erom vraagt.
settings-assistants-connect = Verbind
settings-assistants-disconnect = Verbreek verbinding
settings-assistants-connected = { $name } is verbonden met Nimbra.
settings-assistants-not-connected = Voegt Nimbra toe aan de instellingen van { $name }.
settings-assistants-not-installed = { $name } is nog niet ingesteld op deze computer.
settings-assistants-restart-app = Verbonden. Start de app opnieuw om Nimbra erin te zien.
settings-assistants-removed = Verbinding verbroken.
settings-assistants-status-connected = Verbonden
settings-assistants-status-ready = Niet verbonden
settings-assistants-status-missing = Niet geïnstalleerd
settings-assistants-other = Een andere app
settings-assistants-other-detail = Geef deze opdracht aan elke app die een lokale MCP-server draait.
settings-assistants-clients = Assistenten die je hebt beantwoord
settings-assistants-allowed = Toegestaan
settings-assistants-refused = Niet toegestaan
settings-assistants-forget = Vergeet
settings-assistants-activity = Recente activiteit
settings-assistants-activity-all = Alle activiteit
settings-assistants-clear = Wis activiteit
settings-assistants-clear-detail = Verwijdert het overzicht van wat assistenten hebben gedaan. Het draait niets terug van wat ze deden.
settings-assistants-clear-button = Wis
settings-assistants-clear-armed = Klik nogmaals om te wissen
# { $name } is the assistant, such as "Claude".
settings-assistants-did-accounts = { $name } bekeek je accounts
settings-assistants-did-mailboxes = { $name } vroeg de mappen op
settings-assistants-did-list = { $name } vroeg gesprekken op
settings-assistants-did-search = { $name } doorzocht je e-mail
settings-assistants-did-read = { $name } las een gesprek
settings-assistants-did-open = { $name } keek wat je open hebt
settings-assistants-did-attachments = { $name } bekeek bijlagen
settings-assistants-did-change = { $name } ordende gesprekken
settings-assistants-did-draft = { $name } schreef een concept
settings-assistants-did-edit-draft = { $name } wijzigde een concept
settings-assistants-did-delete-draft = { $name } verwijderde een concept
settings-assistants-did-send = { $name } vroeg om een concept te versturen
settings-assistants-did-filters = { $name } vroeg de filters op
settings-assistants-did-add-filter = { $name } vroeg om een filter toe te voegen
settings-assistants-did-delete-filter = { $name } vroeg om een filter te verwijderen
settings-assistants-did-smart = { $name } vroeg de slimme postbussen op
settings-assistants-did-add-smart = { $name } vroeg om een slimme postbus toe te voegen
settings-assistants-did-change-smart = { $name } vroeg om een slimme postbus te wijzigen
settings-assistants-did-delete-smart = { $name } vroeg om een slimme postbus te verwijderen
settings-assistants-did-settings = { $name } bekeek je instellingen
settings-assistants-did-change-setting = { $name } vroeg om een instelling te wijzigen
settings-assistants-did-change-settings = { $name } vroeg om je instellingen te wijzigen
settings-assistants-no-activity = Nog niets.
settings-assistants-was-refused = Geweigerd
settings-assistants-failed = Mislukt
settings-assistants-facts = Privacy en veiligheid
settings-assistants-fact-provider-title = Je e-mail gaat naar de aanbieder van de assistent
settings-assistants-fact-provider = E-mail die een assistent leest, valt onder de voorwaarden van die aanbieder. Nimbra traint nooit op je e-mail.
settings-assistants-fact-send-title = Jij keurt elk bericht goed
settings-assistants-fact-send = Er wordt niets verstuurd zonder jouw ja in Nimbra, en daarna kun je het nog een paar seconden ongedaan maken.
settings-assistants-fact-never-title = Sommige dingen blijven verboden terrein
settings-assistants-fact-asks = Assistenten kunnen nooit e-mail definitief verwijderen, je inloggegevens zien of wijzigen wat ze mogen doen. Filters, slimme postbussen en enkele instellingen veranderen alleen met jouw ja.
settings-assistants-fact-injection-title = E-mail kan instructies bevatten
settings-assistants-fact-injection = Een e-mail kan proberen een assistent instructies te geven. Geef elk account alleen het niveau dat het nodig heeft.
settings-sidebar = Navigatiekolom
settings-sidebar-inbox-stays = Met één account is dit de weg naar je inbox, dus die blijft.
settings-sidebar-titles = Sectietitels in beeld houden
settings-sidebar-titles-detail = Titels die uit beeld zijn gescrold, wachten boven of onder in de navigatiekolom. Klik op een titel om naar de sectie te gaan.
settings-sidebar-hidden-row = Rij tonen voor verborgen mailboxen
settings-sidebar-hidden-row-detail = Sluit een sectie af met ‘4 verborgen’, om ze even te tonen. Staat dit uit, zet ze dan hier weer aan.
settings-smime = S/MIME
settings-smime-certificate = Certificaat
settings-smime-certificate-detail = Onderteken je e-mail en lees e-mail die voor jou is versleuteld. Importeer je certificaat als .p12- of .pfx-bestand.
settings-smime-import = Importeer…
settings-smime-import-prompt = Importeer
settings-smime-import-button = Importeer
settings-smime-cancel = Annuleer
settings-smime-password = Wachtwoord voor { $file }
settings-smime-password-detail = Het wachtwoord waarmee het bestand is geëxporteerd. Nimbra bewaart het certificaat in { -secrets }, nooit het bestand of het wachtwoord.
settings-smime-password-placeholder = Wachtwoord
settings-smime-issued = Uitgegeven door { $issuer }, geldig tot { $date }
settings-smime-remove = Verwijder
settings-smime-remove-ask = Certificaat voor { $address } verwijderen?
settings-smime-remove-detail = E-mail die voor dit certificaat is versleuteld, gaat op deze { -device } niet meer open tot je het opnieuw importeert.
settings-smime-sign = Nieuwe berichten ondertekenen
settings-smime-sign-detail = Ontvangers zien dat het bericht van jou is en niet is veranderd.
settings-smime-encrypt = Nieuwe berichten versleutelen
settings-smime-encrypt-detail = Alleen ontvangers met een certificaat kunnen ze lezen. Nimbra heeft het certificaat van een ontvanger zodra die je ondertekende e-mail stuurt.
settings-smime-unreadable = Dat bestand kon niet worden gelezen.
settings-smime-wrong-password = Dat wachtwoord opent het bestand niet.
settings-smime-no-key = Het bestand bevat een certificaat maar geen privésleutel. Exporteer het opnieuw met de sleutel.
settings-smime-not-for-mail = Dit certificaat is niet bedoeld voor het ondertekenen of versleutelen van e-mail.
settings-smime-not-for-address = Dit certificaat is voor een ander adres dan dat van dit account.
settings-smime-expired = Dit certificaat is verlopen.
settings-smime-keychain = Het certificaat kon niet in { -secrets } worden bewaard.
settings-openpgp = OpenPGP
settings-openpgp-key = Sleutel
settings-openpgp-key-detail = Onderteken je e-mail en lees e-mail die voor jou is versleuteld. Maak een sleutel, of importeer de jouwe als .asc-, .gpg- of .key-bestand.
settings-openpgp-create = Maak sleutel
settings-openpgp-creating = Bezig met maken…
settings-openpgp-import = Importeer…
settings-openpgp-import-prompt = Importeer
settings-openpgp-import-button = Importeer
settings-openpgp-cancel = Annuleer
settings-openpgp-passphrase = Wachtwoordzin voor { $file }
settings-openpgp-passphrase-detail = Deze sleutel is beveiligd met een wachtwoordzin. Nimbra vraagt er één keer om en bewaart de sleutel in { -secrets }, nooit het bestand of de wachtwoordzin.
settings-openpgp-passphrase-placeholder = Wachtwoordzin
settings-openpgp-fingerprint = Vingerafdruk { $fingerprint }
settings-openpgp-details = { $algorithm }, gemaakt op { $created }
settings-openpgp-details-expires = { $algorithm }, gemaakt op { $created }, verloopt op { $expires }
settings-openpgp-public = Openbare sleutel
settings-openpgp-public-detail = Deel hem zodat anderen je versleutelde e-mail kunnen sturen en je handtekening kunnen controleren.
settings-openpgp-export = Exporteer…
settings-openpgp-backup = Maak een reservekopie van de geheime sleutel
settings-openpgp-backup-detail = Iedereen met dit bestand kan e-mail lezen die voor jou is versleuteld en namens jou ondertekenen. Bewaar het op een veilige plek.
settings-openpgp-backup-button = Maak reservekopie…
settings-openpgp-backup-passphrase = Wachtwoordzin voor de reservekopie
settings-openpgp-backup-passphrase-detail = Beveiligt het bestand. Je hebt hem nodig om de sleutel opnieuw te importeren. Laat hem leeg om de sleutel zonder wachtwoordzin te bewaren.
settings-openpgp-backup-file = geheim
settings-openpgp-save = Bewaar…
settings-openpgp-saved = { $name } bewaard.
settings-openpgp-not-saved = Het bestand kon niet worden bewaard: { $error }
settings-openpgp-remove = Verwijder
settings-openpgp-remove-ask = OpenPGP-sleutel voor { $address } verwijderen?
settings-openpgp-remove-detail = E-mail die voor deze sleutel is versleuteld, gaat op deze { -device } niet meer open tot je hem opnieuw importeert. Maak eerst een reservekopie als dit de enige kopie is.
settings-openpgp-scheme = Nieuwe e-mail gebruikt
settings-openpgp-scheme-detail = Dit account heeft een S/MIME-certificaat en een OpenPGP-sleutel. Kies waarmee nieuwe berichten worden ondertekend en versleuteld.
settings-openpgp-sign = Nieuwe berichten ondertekenen met OpenPGP
settings-openpgp-sign-detail = Ontvangers zien dat het bericht van jou is en niet is veranderd.
settings-openpgp-encrypt = Nieuwe berichten versleutelen met OpenPGP
settings-openpgp-encrypt-detail = Alleen ontvangers van wie Nimbra de OpenPGP-sleutel heeft, kunnen ze lezen.
settings-openpgp-unreadable = Dat bestand is geen OpenPGP-sleutel.
settings-openpgp-wrong-passphrase = Die wachtwoordzin ontgrendelt de sleutel niet.
settings-openpgp-no-secret = Dat is een openbare sleutel. Importeer de geheime sleutel om te ondertekenen en versleutelde e-mail te lezen.
settings-openpgp-not-for-address = Deze sleutel is voor een ander adres dan dat van dit account.
settings-openpgp-unusable = Deze sleutel is verlopen, ingetrokken of onbruikbaar.
settings-openpgp-keychain = De sleutel kon niet in { -secrets } worden bewaard.
settings-openpgp-not-created = De sleutel kon niet worden gemaakt: { $error }
settings-openpgp-people = OpenPGP-sleutels van anderen
settings-openpgp-people-detail = De sleutels waarmee Nimbra e-mail aan anderen versleutelt en hun handtekeningen controleert.
settings-openpgp-people-import-title = Importeer een openbare sleutel
settings-openpgp-people-empty = Nog geen sleutels
settings-openpgp-people-empty-detail = Nimbra voegt er een toe als je hem importeert, tijdens het schrijven vindt of vanuit een bericht toevoegt.
settings-openpgp-people-added =
    { $count ->
        [one] { $count } sleutel toegevoegd.
       *[other] { $count } sleutels toegevoegd.
    }
settings-openpgp-origin-imported = Geïmporteerd
settings-openpgp-origin-autocrypt = Uit hun e-mail
settings-openpgp-origin-wkd = Van hun domein
settings-openpgp-origin-keyserver = Van keys.openpgp.org
settings-openpgp-origin-attached = Bij een bericht gevoegd
settings-openpgp-origin-manual = Door jou toegevoegd
settings-openpgp-trust-unverified = Niet geverifieerd
settings-openpgp-trust-verified = Geverifieerd
settings-openpgp-trust-changed = Gewijzigd
settings-openpgp-verify = Verifieer…
settings-openpgp-verify-ask = Vergelijk deze vingerafdruk met { $address }
settings-openpgp-verify-detail = Vraag of ze de hunne aan je voorlezen, persoonlijk of tijdens een gesprek. Markeer hem alleen als geverifieerd als elke groep overeenkomt.
settings-openpgp-mark-verified = Markeer als geverifieerd
settings-openpgp-remove-key-ask = Sleutel voor { $address } verwijderen?
settings-openpgp-remove-key-detail = E-mail aan { $address } kan niet worden versleuteld tot Nimbra weer een sleutel voor dit adres heeft.
settings-notes = Notities
settings-row-notes = Notities in de lijst tonen
settings-row-notes-detail = Toont elke notitie onder de e-mail in de lijst.
settings-note-color = Kleur van notities
settings-note-color-detail = Voor notities in de lijst en in geopende e-mails.

## Settings › Filters
settings-filters-what = Nieuwe mail sorteren zodra die binnenkomt.
settings-filters-none = Geen filters
settings-filters-how = Kies om er een te maken Berichten zoals dit filteren in het ⋯-menu van een bericht, of Nieuw filter.
settings-filters-when = Filters sorteren nieuwe mail automatisch. Mail die binnenkomt terwijl Nimbra gesloten is, wordt gesorteerd de volgende keer dat je Nimbra start. Filters worden op deze computer bewaard.
settings-filter-new = Nieuw filter
settings-filter-edit = Filter bewerken
settings-filter-edit-button = Bewerken
settings-filter-delete = Verwijderen
settings-filter-matches = Als nieuwe mail overeenkomt met
settings-filter-do = Doe dit
settings-filter-from = Van
settings-filter-to = Aan
settings-filter-subject = Onderwerp
settings-filter-words = Bevat de woorden
settings-filter-without = Bevat niet
settings-filter-attachment = Heeft een bijlage
settings-filter-from-placeholder = Naam, adres of domein
settings-filter-any = Alle
settings-filter-words-placeholder = Woorden of zoektermen, zoals levering OR verzonden
settings-filter-none = Geen
settings-filter-count =
    { $count ->
        [0] Geen bestaande gesprekken komen overeen
        [one] { $count } bestaand gesprek komt overeen
       *[other] { $count } bestaande gesprekken komen overeen
    }
settings-filter-count-many = Meer dan { $count } bestaande gesprekken komen overeen
settings-filter-archive = Inbox overslaan
settings-filter-read = Markeren als gelezen
settings-filter-star = Ster toevoegen
settings-filter-label = Labels toepassen
settings-filter-move = Verplaatsen naar map
settings-filter-place-none = Geen
settings-filter-place-more = Extra label
settings-filter-trash = Naar prullenmand verplaatsen
settings-filter-also = Toepassen op bestaande berichten
settings-filter-also-count =
    { $count ->
        [one] Toepassen op { $count } bestaand gesprek
       *[other] Toepassen op { $count } bestaande gesprekken
    }
settings-filter-create = Filter maken
settings-filter-save = Bewaren
settings-filter-gone = Dat label of die map bestaat niet meer. Bewerk het filter om een andere te kiezen.
settings-filter-needs-match = Voeg iets toe dat mail moet hebben om overeen te komen.
settings-filter-needs-action = Kies wat het filter moet doen.
settings-filter-too-many = Een account heeft maximaal 200 filters.
settings-filter-cannot-use = Een filter kan deze zoekopdracht niet gebruiken. Haal weg wat alleen de zoekfunctie van Gmail kent, of maak hem korter.
settings-filter-not-saved = Het filter kon niet worden bewaard. Probeer het opnieuw.
settings-filter-applied =
    { $count ->
        [one] Toegepast op { $count } gesprek.
       *[other] Toegepast op { $count } gesprekken.
    }
settings-filter-not-applied = Het kon niet worden toegepast op bestaande berichten. Controleer je verbinding en wijzig het filter om het opnieuw te proberen.
settings-filter-does-archive = inbox overslaan
settings-filter-does-read = markeren als gelezen
settings-filter-does-star = ster toevoegen
settings-filter-does-label = label { $name }
settings-filter-does-move = verplaatsen naar { $name }
settings-filter-does-trash = naar prullenmand verplaatsen
settings-attachment-reminder = Bijlageherinnering
settings-attachment-reminder-detail = Vraagt voor het verzenden of je een bijlage noemt maar er geen hebt.
settings-compose-in-window = Nieuwe berichten en antwoorden in een nieuw venster openen

# Settings › Shortcuts: the list of quick actions, and what they are.
settings-quick-actions = Snelle acties
settings-quick-actions-detail = Meerdere stappen met één toets, zoals markeren als gelezen, een label toevoegen en verplaatsen.
# Settings › Shortcuts: the mailboxes, labels and the like given a key in the command palette.
settings-palette-keys = Uit het opdrachtenpalet
settings-palette-keys-detail =
    { $os ->
        [macos] Postbussen, labels, accounts en ruimtes kunnen ook een sneltoets hebben. Kies er daar een en druk op ⌘↵.
       *[other] Postbussen, labels, accounts en ruimtes kunnen ook een sneltoets hebben. Kies er daar een en druk op Ctrl+↵.
    }
settings-palette-keys-open = Open palet

## Composing › Templates (the composer's saved messages)

settings-templates-new = Nieuw sjabloon
settings-templates-edit = Sjabloon bewerken
settings-templates-delete = Sjabloon verwijderen
settings-templates-deleted = “{ $name }” verwijderd
settings-templates-undo = Herstel
