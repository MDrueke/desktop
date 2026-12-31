# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Näytä
app-cancel = Peruuta
app-settings-window = Asetukset

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra ei voinut lukea kirjautumistasi { -secrets }. Mitään ei poistettu, ja olet yhä kirjautuneena. Yritä uudelleen ja salli pääsy, jos { $os ->
        [linux] työpöytäsi
       *[other] { -os }
    } kysyy.
app-keychain-waiting = { $os ->
        [linux] Työpöytäsi
       *[other] { -os }
    } saattaa kysyä salasanaasi tai lupaa, ehkä toisen ikkunan takana. Nimbra jatkaa heti, kun se saa vastauksen.
app-store-unavailable = Nimbra ei voinut avata tietoja, joita se säilyttää tässä { -device }. Mitään ei poistettu. Salli pääsy { $os ->
        [macos] Avainnippuun
        [windows] Tunnistetietojen hallintaan
       *[linux] avainnippuun
    } ja avaa Nimbra uudelleen.
app-keyring-unavailable = Nimbra ei voi tallentaa eikä lukea kirjautumistasi: avainnippu ei käynnistynyt. Asenna tai käynnistä sellainen, joka tarjoaa Secret Servicen, kuten GNOME Keyring, KWallet tai KeePassXC, ja yritä uudelleen.

## Mailbox names, as titles.

app-view-all-inboxes = Kaikki saapuneet
app-view-inbox = Saapuneet
app-view-primary = Ihmiset
app-view-updates = Ilmoitukset
app-view-promotions = Uutiskirjeet
app-view-social = Sosiaalinen
app-view-other = Muut
app-view-starred = Tähdelliset
app-view-snoozed = Torkutetut
app-view-reminders = Muistutukset
app-view-screener = Gatekeeper
app-view-scheduled = Ajastetut
app-view-files = Tiedostot
app-view-drafts = Luonnokset
app-view-sent = Lähetetyt
app-view-done = Valmiit
app-view-all-mail = Kaikki viestit
app-view-archive = Arkisto
app-view-important = Tärkeät
app-view-spam = Roskaposti
app-view-trash = Roskakori
# Settings › Appearance › Mailbox names: what Apple Mail (junk) and Outlook (the others) call
# Spam, Sent and Trash. Use the words those apps have in your language.
app-view-junk = Roskaposti
app-view-junk-email = Roskaposti
app-view-sent-items = Lähetetyt
app-view-deleted-items = Poistetut
app-view-search = Haku
# A label whose name is not known yet.
app-view-label = Tunniste
app-view-blocked = Estetyt

## Search fields.

app-search-placeholder = Hae viesteistä
app-finder-placeholder = Hae viesteistä, henkilöistä ja aiheista
app-palette-placeholder = Kirjoita komento, postilaatikko tai hakusanoja
app-label-name = Tunnisteen nimi

## Notices.

app-list-changed = Lista muuttui sillä välin, joten mitään ei tehty.
# { $whose } is the account’s address.
app-other-sign-in-expired = Tilin { $whose } kirjautuminen vanheni. Vaihda siihen, niin voit yhdistää uudelleen.
app-another-sign-in-expired = Toisen tilin kirjautuminen vanheni. Vaihda siihen, niin voit yhdistää uudelleen.
app-portable-unguarded = Nimbra ei voinut rajata tämän aseman kansioitaan vain sinun käyttöösi. Muut tämän tietokoneen käyttäjät voivat avata ja muuttaa niitä.
app-microsoft-expired = Microsoft-kirjautumisesi vanheni. Kirjaudu uudelleen jatkaaksesi.
app-password-refused = Palvelin ei enää hyväksy tämän tilin salasanaa. Kirjaudu uudelleen jatkaaksesi.
app-token-refused = Palvelin ei enää hyväksy tämän tilin API-tunnusta. Kirjaudu uudelleen jatkaaksesi.
app-google-expired = Google-kirjautumisesi vanheni. Yhdistä uudelleen jatkaaksesi.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Poistetaanko pysyvästi?
       *[other] Poistetaanko { $n } pysyvästi?
    }
app-delete-forever-body = Ne poistetaan palvelimelta lopullisesti. Tätä ei voi kumota.
app-delete-forever = Poista pysyvästi
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Sallitaanko { $name }?
app-allow-assistant-body = { $name } haluaa käyttää Nimbran avustajatyökaluja. Se pääsee vain tileille, jotka otat käyttöön kohdassa Asetukset › MCP-avustajat, ja Nimbra kysyy sinulta ennen kuin mitään lähetetään. Sen lukemat viestit menevät avustajan palveluntarjoajalle.
app-allow-assistant = Salli
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Lähetetäänkö { $name } -avustajan viesti?
app-assistant-send-body = { $name } kirjoitti tämän viestin osoitteesta { $account }. Lähetä se sellaisenaan tai muokkaa sitä ensin. Voit vielä kumota muutaman sekunnin ajan lähettämisen jälkeen.
app-assistant-send = Lähetä
app-assistant-edit = Muokkaa
app-assistant-send-new = uusi
app-assistant-send-from = Lähettäjä
app-assistant-send-to = Vastaanottaja
app-assistant-send-cc = Kopio
app-assistant-send-bcc = Piilokopio
app-assistant-send-subject = Aihe
app-assistant-send-files = Tiedostot
app-assistant-delete-title = Poistetaanko tämä luonnos?
app-assistant-send-unknown = Et ole koskaan kirjoittanut osoitteeseen { $people }.
app-assistant-send-in = Lähetetään { $n } s kuluttua
app-assistant-sending = Lähetetään { $name } -avustajan viestiä…
app-assistant-unsent = Ei lähetetty. Luonnos on yhä Luonnoksissa.
# Edit was pressed on an assistant's message while another one is being written in Nimbra.
app-assistant-edit-busy = Viimeistele tai sulje ensin se, mikä Nimbrassa on auki, ja muokkaa sitten tätä viestiä.
# Edit was pressed on it, but its draft had been changed meanwhile: the composer shows that one.
app-assistant-edit-changed = Tätä luonnosta on sillä välin muutettu. Tässä se on nykyisellään, ilman keskustelussa tekemiäsi muutoksia.
# In the command palette, while an assistant's question waits in its own window: goes to it.
app-assistant-answer = Vastaa avustajan kysymykseen
# How many people a message goes to, over a list too long to show whole. { $n } is 4 or more.
app-assistant-send-people = { $n } vastaanottajaa
app-assistant-filter-title = Saako { $name } lisätä suodattimen?
app-assistant-filter-body = { $name } haluaa lisätä tämän suodattimen tilille { $account }. Se lajittelee siellä uudet viestit tästä lähtien. Voit muuttaa sitä kohdassa Asetukset › Suodattimet.
app-assistant-filter-delete-title = Saako { $name } poistaa suodattimen?
app-assistant-filter-delete-body = { $name } haluaa poistaa tämän suodattimen tililtä { $account }. Jo lajitellut viestit pysyvät paikoillaan.
# An assistant asks to set up a smart mailbox or change a setting, which is shown below.
# { $name } is the assistant.
app-assistant-smart-title = Saako { $name } lisätä älykkään postilaatikon?
app-assistant-smart-body = { $name } haluaa lisätä tämän älykkään postilaatikon sivupalkkiin. Se vain luettelee viestejä eikä siirrä mitään.
app-assistant-smart-add = Lisää älykäs postilaatikko
app-assistant-smart-change-title = Saako { $name } muuttaa älykästä postilaatikkoa?
# { $mailbox } is the name it has now.
app-assistant-smart-change-body = { $name } haluaa muuttaa postilaatikon ”{ $mailbox }” tällaiseksi.
app-assistant-smart-delete-title = Saako { $name } poistaa älykkään postilaatikon?
app-assistant-smart-delete-body = { $name } haluaa poistaa tämän älykkään postilaatikon. Sen luettelemat viestit pysyvät paikoillaan.
# Before what else a smart mailbox lists: "Include messages from Trash".
app-assistant-smart-also = Lisäksi
app-assistant-change = Muuta
app-assistant-setting-title = Saako { $name } muuttaa asetusta?
app-assistant-setting-body = { $name } haluaa muuttaa tätä asetusta. Voit muuttaa sen takaisin asetuksissa.
app-assistant-setting = Asetus
app-assistant-setting-now = Nyt
# Before the value the setting would have.
app-assistant-setting-then = Uusi arvo
app-assistant-setting-on = Päällä
app-assistant-setting-off = Pois
app-assistant-suggest-title = Saako { $name } ehdottaa muutoksia tähän luonnokseen?
app-assistant-suggest-body = { $name } haluaa ehdottaa muutoksia viestiin ”{ $subject }” tilillä { $account }. Hyväksyt tai hylkäät ne viestissä. Kunnes lopetat Nimbran, se voi lukea, mitä kirjoitat tähän luonnokseen, ja ehdottaa uudelleen.
app-assistant-settings-title = { $n ->
        [1] Saako { $name } muuttaa asetusta?
       *[other] Saako { $name } muuttaa { $n } asetusta?
    }
app-assistant-settings-body = { $n ->
        [1] { $name } haluaa muuttaa tätä asetusta. Voit muuttaa sen takaisin asetuksissa.
       *[other] { $name } haluaa muuttaa nämä asetukset, kaikki yhdellä kertaa. Voit muuttaa ne takaisin asetuksissa.
    }
# A setting's value now, then the one an assistant would give it: "Off → On".
app-assistant-settings-change = { $from } → { $to }
# In place of a value: there is none, such as an action with no keys.
app-assistant-settings-none = Ei mitään
# A keyboard shortcut an assistant would change. $action is what it does ("Archive").
app-assistant-settings-shortcut = Pikanäppäin: { $action }
app-assistant-settings-hide-sidebar = Piilota sivupalkki
app-assistant-settings-hidden-mailboxes = Piilotetut postilaatikot
app-full-access-title = Vielä yksi lupa
app-full-access-body = Pysyvä poistaminen vaatii Googlen täyden pääsyn sähköpostiin, jota Nimbra ei pyydä ennen kuin sitä tarvitaan. Google avautuu selaimessa luvan antamista varten. Mitään ei poisteta ennen kuin annat sen.
app-full-access-continue = Jatka selaimessa
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Tyhjennetäänkö roskaposti?
       *[trash] Tyhjennetäänkö roskakori?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Kaikki roskapostin viestit poistetaan palvelimelta lopullisesti. Tätä ei voi kumota.
           *[other] Kaikki roskapostin viestit poistetaan palvelimelta lopullisesti kaikilta { $n } tililtä. Tätä ei voi kumota.
        }
       *[trash] { $n ->
            [one] Kaikki roskakorin viestit poistetaan palvelimelta lopullisesti. Tätä ei voi kumota.
           *[other] Kaikki roskakorin viestit poistetaan palvelimelta lopullisesti kaikilta { $n } tililtä. Tätä ei voi kumota.
        }
    }
app-empty-bin = { $bin ->
        [spam] Tyhjennä roskaposti
       *[trash] Tyhjennä roskakori
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Poistetaanko ”{ $name }”?
app-delete-folder-body = Se on kansio tämän tilin palvelimella: se poistetaan sisältämineen viesteineen.
app-delete-label-body = Tunniste poistetaan Gmailista. Viestit, joissa se oli, pysyvät paikallaan.
# A label of a JMAP account (Fastmail): its server, not Gmail. “Done” is app-view-done.
app-delete-jmap-label-body = Tunniste poistetaan sähköpostipalvelimeltasi. Viestit, jotka ovat vain siinä, siirtyvät kohtaan Valmiit; muut pysyvät paikallaan.
app-delete-proton-label-body = Tunniste poistetaan Proton Mailista. Viestit, joissa se oli, pysyvät paikallaan.
app-delete-proton-folder-body = Kansio poistetaan Proton Mailista. Sen viestit jäävät kansioon ”Kaikki viestit”.
# A tag of an IMAP account (a keyword on its messages).
app-delete-tag-body = Avainsana poistetaan viesteistä sähköpostipalvelimellasi. Viestit pysyvät paikallaan.
app-delete-folder = Poista kansio
app-delete-label = Poista tunniste
app-delete-tag = Poista avainsana
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Se poistetaan tältä tililtä:
       *[other] Se on { $n } tilillä. Valitse, miltä tileiltä se poistetaan:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Kirjaudu uudelleen
app-status-sign-in = Kirjaudu sisään
app-status-microsoft-ended = Microsoft päätti tämän tilin kirjautumisen. Nimbra avaa Microsoftin selaimessa, jotta voit kirjautua uudelleen.
app-status-waiting-microsoft = Odotetaan Microsoftia
app-status-waiting-google = Odotetaan Googlea
app-status-finish-in-browser = Viimeistele kirjautuminen selaimessa ja palaa sitten tänne.
app-status-google-app-password = Google ei enää hyväksy tämän tilin sovellussalasanaa. Kirjaudu uudelleen uudella salasanalla.
app-status-jmap-password = Palvelin ei enää hyväksy tämän tilin salasanaa. Kirjaudu uudelleen tai käytä sovellussalasanaa tai API-avainta, jos palvelin tarjoaa niitä.
app-status-jmap-token = Palvelin ei enää hyväksy tämän tilin API-tunnusta. Kirjaudu uudelleen uudella tunnuksella.
app-status-own-servers = Sähköpostipalvelin ei enää hyväksy tämän tilin salasanaa. Kirjaudu uudelleen tai käytä sovellussalasanaa, jos tilillä on kaksivaiheinen kirjautuminen.
app-status-connect = Yhdistä postilaatikkosi
app-status-first-gmail = Lisää Gmail Google-tilisi sovellussalasanalla tai mikä tahansa muu osoite. Sähköpostisi pysyy salattuna tässä { -device }.
app-status-add-gmail = Lisää Gmail
app-status-google = Nimbra avaa Googlen selaimessa kirjautumista varten. Se voi lukea ja arkistoida viestejäsi ja lähettää kirjoittamasi viestit. Ennen kuin viestejä poistetaan pysyvästi, Googlelta pyydetään lupaasi.
app-status-connect-gmail = Yhdistä Gmail
app-status-failed = Jokin meni vikaan
app-status-try-again = Yritä uudelleen
app-status-waiting-secrets = { $os ->
        [macos] Odotetaan Avainnippua
        [windows] Odotetaan Tunnistetietojen hallintaa
       *[linux] Odotetaan avainnippua
    }
app-status-fetching = Haetaan saapuneita viestejä
app-status-few-seconds = Tämä kestää muutaman sekunnin.
app-welcome-private = Nimbra kirjautuu palveluntarjoajasi kautta. Sähköpostisi pysyy salattuna tässä { -device }.
app-status-other-address = Käytä toista osoitetta
app-google-before = Kirjauduitko aiemmin Googlella?
app-use-google-sign-in = Käytä Google-kirjautumista
app-google-stuck = Jumissa Googlen sivulla?
app-use-app-password = Käytä sovellussalasanaa

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Ilmoitukset toimivat.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] { $n } uusi viesti lisää
       *[other] { $n } uutta viestiä lisää
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Ei vielä vastausta
app-mailbox-back-from-snooze = Palasi torkusta
# An account whose server has stopped answering, or several ("Work, Home +1"); { $time }
# is when it last answered: "9:41 PM", with the date when not today.
app-mailbox-last-updated = { $account }: päivitetty viimeksi { $time }
# The same, when it has not answered since Nimbra started.
app-mailbox-not-checked = { $account }: uusia viestejä ei voitu tarkistaa
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Luonnosta ei poistettu: { $error }
app-mailbox-account-offline = Tili on offline-tilassa. Muutos tehdään, kun se palaa.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Lisää tili, jolta viesti lähetetään, tai kopioi raportti.
app-diagnostics-composing = Viimeistele tai sulje kirjoittamasi viesti ja yritä sitten uudelleen.
app-diagnostics-not-opened = Viestiä ei voitu avata. Kopioi raportti.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Mitä tapahtui, ja mitä olit tekemässä?{"\u000A"}{"\u000A"}{"\u000A"}Diagnostiikkaraportti on liitteenä. Siinä ei ole viestejä, osoitteita eikä salasanoja.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Ehdottaa osoitteita, löytää henkilöitä haussa ja näyttää heidän kuvansa tämän Macin yhteystiedoista. Mitään ei lähetetä minnekään.
app-contacts-restricted = Applen Yhteystiedot ei ole käytettävissä tässä Macissa.
app-contacts-denied = Nimbralla ei ole lupaa lukea yhteystietojasi. Voit sallia sen Järjestelmäasetuksissa.
app-contacts-not-asked = Nimbra tarvitsee luvan lukea yhteystietojasi.
app-contacts-waiting = Odotetaan, että macOS kysyy sinulta lupaa.
app-contacts-not-read = Yhteystietojasi ei voitu lukea.
app-contacts-reading = Luetaan yhteystietojasi.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Tässä Macissa ei ole yhteystietoja, joilla on sähköpostiosoite.
        [one] { $count } yhteystieto, jolla on sähköpostiosoite.
       *[other] { $count } yhteystietoa, joilla on sähköpostiosoite.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Tallessa alkaen: { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Lasketaan postia: { $count } keskustelu tähän mennessä
       *[other] Lasketaan postia: { $count } keskustelua tähän mennessä
    }
# With conversations off, after the conversations: their messages one by one, listed
# before they download. { $n } is the count, for the plural; { $count } is the same
# count as shown ("12,350").
app-kept-listing-messages = { $n ->
        [one] Luetteloidaan viestejä: { $count } viesti tähän mennessä
       *[other] Luetteloidaan viestejä: { $count } viestiä tähän mennessä
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Ladataan postia: { $count } keskustelu jäljellä
       *[other] Ladataan postia: { $count } keskustelua jäljellä
    }
app-kept-paused-offline = Ei yhteyttä
app-kept-paused-signed-out = Kirjauduttu ulos. Jatka kirjautumalla uudelleen
app-kept-paused-slow-down = Palvelin pyysi hidastamaan
app-kept-paused-no-answer = Palvelin ei vastaa
app-kept-paused-daily-limit = Päivittäinen latausraja täynnä
app-kept-paused-retry = { $why }. Uusi yritys klo { $time }
app-kept-paused-retry-day = { $why }. Uusi yritys { $when }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Lataukset

## The loading screen, while the first load waits for the server.

app-loading-slow = Sähköpostipalvelimen vastaus kestää: suuren postilaatikon lataus voi viedä ensimmäisellä kerralla muutaman minuutin. Nimbra yrittää itse uudelleen, sinun ei tarvitse tehdä mitään.
app-loading-rate-limited = Sähköpostipalvelu pyysi Nimbraa hidastamaan hetkeksi. Se yrittää itse uudelleen, sinun ei tarvitse tehdä mitään.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit), under app-cooldown-title. { $account } is its
# address.
app-cooldown-card = Sähköpostipalvelun raja täyttyi: { $account }
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Yritetään uudelleen { $time } kuluttua
# The same, once the wait is over and it is being checked.
app-cooldown-now = Yritetään uudelleen…
# The card's title, and the notification when that starts.
app-cooldown-title = Synkronointi keskeytetty
app-cooldown-body = { $account } saavutti sähköpostipalvelunsa rajan. Nimbra yrittää itse uudelleen { $time } kuluttua.

## For screen readers: the main window's panes.

# The list of conversations beside the sidebar.
app-list-a11y = Keskustelut
app-file-window-failed = Tiedostoikkunaa ei voitu avata: { $error }
