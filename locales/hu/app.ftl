# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Megtekintés
app-cancel = Mégsem
app-settings-window = Beállítások

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = A Nimbra nem tudta beolvasni a bejelentkezési adatait { -secrets }. Semmi sem törlődött, és továbbra is be van jelentkezve. Próbálja újra, és engedélyezze a hozzáférést, ha { $os ->
        [linux] az asztali környezet
       *[other] a { -os }
    } kéri.
app-keychain-waiting = { $os ->
        [linux] Az asztali környezet
       *[other] A { -os }
    } talán a jelszavát vagy engedélyét kéri, esetleg egy másik ablak mögött. A Nimbra folytatja, amint választ kap.
app-store-unavailable = A Nimbra nem tudta megnyitni az ezen a { -device } tárolt adatait. Semmi sem törlődött. Engedélyezze a hozzáférést { $os ->
        [macos] a kulcskarikához
        [windows] a Hitelesítőadat-kezelőhöz
       *[linux] a kulcstartóhoz
    }, és nyissa meg újra a Nimbrát.
app-keyring-unavailable = A Nimbra nem tudja menteni vagy olvasni a bejelentkezését: a kulcstartó nem indult el. Telepítsen vagy indítson el egyet, amely Secret Service-t kínál, például a GNOME Keyringet, a KWalletet vagy a KeePassXC-t, majd próbálja újra.

## Mailbox names, as titles.

app-view-all-inboxes = Összes bejövő
app-view-inbox = Bejövő
app-view-primary = Személyek
app-view-updates = Értesítések
app-view-promotions = Hírlevelek
app-view-social = Közösségi
app-view-other = Egyéb
app-view-starred = Csillagozott
app-view-snoozed = Elhalasztott
app-view-reminders = Emlékeztetők
app-view-screener = Gatekeeper
app-view-scheduled = Ütemezett
app-view-files = Fájlok
app-view-drafts = Piszkozatok
app-view-sent = Elküldött
app-view-done = Kész
app-view-all-mail = Összes levél
app-view-archive = Archívum
app-view-important = Fontos
app-view-spam = Spam
app-view-trash = Kuka
# Settings › Appearance › Mailbox names: what Apple Mail (junk) and Outlook (the others) call
# Spam, Sent and Trash. Use the words those apps have in your language.
app-view-junk = Levélszemét
app-view-junk-email = Levélszemét
app-view-sent-items = Elküldött elemek
app-view-deleted-items = Törölt elemek
app-view-search = Keresés
# A label whose name is not known yet.
app-view-label = Címke
app-view-blocked = Letiltott

## Search fields.

app-search-placeholder = Keresés a levelekben
app-finder-placeholder = Levelek, személyek és tárgyak keresése
app-palette-placeholder = Írjon be egy parancsot, postafiókot vagy keresett szavakat
app-label-name = Címke neve

## Notices.

app-list-changed = A lista közben megváltozott, ezért nem történt semmi.
# { $whose } is the account’s address.
app-other-sign-in-expired = Lejárt a bejelentkezés ehhez: { $whose }. Váltson rá az újracsatlakozáshoz.
app-another-sign-in-expired = Egy másik fiók bejelentkezése lejárt. Váltson rá az újracsatlakozáshoz.
app-portable-unguarded = A Nimbra nem tudta ezen a meghajtón csak az Ön számára elérhetővé tenni a mappáit. A gép többi felhasználója megnyithatja és módosíthatja őket.
app-microsoft-expired = Lejárt a Microsoft-bejelentkezése. A folytatáshoz jelentkezzen be újra.
app-password-refused = A szerver már nem fogadja el a fiók jelszavát. A folytatáshoz jelentkezzen be újra.
app-token-refused = A szerver már nem fogadja el a fiók API-tokenjét. A folytatáshoz jelentkezzen be újra.
app-google-expired = Lejárt a Google-bejelentkezése. A folytatáshoz csatlakozzon újra.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Végleges törlés?
       *[other] { $n } beszélgetés végleges törlése?
    }
app-delete-forever-body = Véglegesen törlődnek a szerverről. Ez nem vonható vissza.
app-delete-forever = Végleges törlés
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = { $name } engedélyezése?
app-allow-assistant-body = { $name } használni szeretné a Nimbra asszisztenseszközeit. Csak azokat a fiókokat érheti el, amelyeket a Beállítások › MCP-asszisztensek részben bekapcsol, és a Nimbra minden küldés előtt megkérdezi Önt. Az általa elolvasott levelek az asszisztens szolgáltatójához kerülnek.
app-allow-assistant = Engedélyezés
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Küldés { $name } nevében?
app-assistant-send-body = { $name } írta ezt az üzenetet erről a címről: { $account }. Küldje el úgy, ahogy van, vagy előbb szerkessze. Küldés után még néhány másodpercig visszavonhatja.
app-assistant-send = Küldés
app-assistant-edit = Szerkesztés
app-assistant-send-new = új
app-assistant-send-from = Feladó
app-assistant-send-to = Címzett
app-assistant-send-cc = Másolat
app-assistant-send-bcc = Titkos másolat
app-assistant-send-subject = Tárgy
app-assistant-send-files = Fájlok
app-assistant-delete-title = Törli ezt a piszkozatot?
app-assistant-send-unknown = Erre a címre még soha nem írt: { $people }.
app-assistant-send-in = Küldés { $n } mp múlva
app-assistant-sending = Küldés { $name } nevében…
app-assistant-unsent = Nincs elküldve. A piszkozat továbbra is a Piszkozatok között van.
# Edit was pressed on an assistant's message while another one is being written in Nimbra.
app-assistant-edit-busy = Előbb fejezze be vagy zárja be, ami a Nimbrában meg van nyitva, majd szerkessze ezt az üzenetet.
# Edit was pressed on it, but its draft had been changed meanwhile: the composer shows that one.
app-assistant-edit-changed = Ez a piszkozat időközben megváltozott. Itt a jelenlegi állapotában látható, a beszélgetésben végzett módosításai nélkül.
# In the command palette, while an assistant's question waits in its own window: goes to it.
app-assistant-answer = Válasz az asszisztens kérdésére
# How many people a message goes to, over a list too long to show whole. { $n } is 4 or more.
app-assistant-send-people = { $n } címzett
app-assistant-filter-title = { $name } hozzáadhat egy szűrőt?
app-assistant-filter-body = { $name } hozzá szeretné adni ezt a szűrőt ehhez a fiókhoz: { $account }. Mostantól rendezi ott az új leveleket. A Beállítások › Szűrők részben módosíthatja.
app-assistant-filter-delete-title = { $name } törölhet egy szűrőt?
app-assistant-filter-delete-body = { $name } törölni szeretné ezt a szűrőt ebből a fiókból: { $account }. A már rendezett levelek a helyükön maradnak.
# An assistant asks to set up a smart mailbox or change a setting, which is shown below.
# { $name } is the assistant.
app-assistant-smart-title = { $name } hozzáadhat egy intelligens postafiókot?
app-assistant-smart-body = { $name } hozzá szeretné adni ezt az intelligens postafiókot az oldalsávhoz. Csak listázza a leveleket, és semmit sem helyez át.
app-assistant-smart-add = Intelligens postafiók hozzáadása
app-assistant-smart-change-title = { $name } módosíthat egy intelligens postafiókot?
# { $mailbox } is the name it has now.
app-assistant-smart-change-body = { $name } erre szeretné módosítani ezt: „{ $mailbox }”.
app-assistant-smart-delete-title = { $name } törölhet egy intelligens postafiókot?
app-assistant-smart-delete-body = { $name } törölni szeretné ezt az intelligens postafiókot. A benne listázott levelek a helyükön maradnak.
# Before what else a smart mailbox lists: "Include messages from Trash".
app-assistant-smart-also = Továbbá
app-assistant-change = Módosítás
app-assistant-setting-title = { $name } módosíthat egy beállítást?
app-assistant-setting-body = { $name } módosítani szeretné ezt a beállítást. A Beállításokban visszaállíthatja.
app-assistant-setting = Beállítás
app-assistant-setting-now = Most
# Before the value the setting would have.
app-assistant-setting-then = Új érték
app-assistant-setting-on = Be
app-assistant-setting-off = Ki
app-assistant-suggest-title = { $name } javasolhat módosításokat ehhez a piszkozathoz?
app-assistant-suggest-body = { $name } módosításokat szeretne javasolni ehhez: „{ $subject }” ({ $account }). Az üzenetben fogadhatja el vagy utasíthatja el őket. Amíg ki nem lép a Nimbrából, elolvashatja, amit ebbe a piszkozatba ír, és újabb javaslatokat tehet.
app-assistant-settings-title = { $n ->
        [1] { $name } módosíthat egy beállítást?
       *[other] { $name } módosíthat { $n } beállítást?
    }
app-assistant-settings-body = { $n ->
        [1] { $name } módosítani szeretné ezt a beállítást. A Beállításokban visszaállíthatja.
       *[other] { $name } módosítani szeretné ezeket a beállításokat, mindet egyszerre. A Beállításokban visszaállíthatja őket.
    }
# A setting's value now, then the one an assistant would give it: "Off → On".
app-assistant-settings-change = { $from } → { $to }
# In place of a value: there is none, such as an action with no keys.
app-assistant-settings-none = Semmi
# A keyboard shortcut an assistant would change. $action is what it does ("Archive").
app-assistant-settings-shortcut = Billentyűparancs: { $action }
app-assistant-settings-hide-sidebar = Oldalsáv elrejtése
app-assistant-settings-hidden-mailboxes = Rejtett postafiókok
app-full-access-title = Még egy engedély
app-full-access-body = A végleges törléshez a Google teljes levélhozzáférése kell, amit a Nimbra csak akkor kér, amikor szükség van rá. Az engedélyezéshez a Google megnyílik a böngészőben; amíg nem engedélyezi, semmi sem törlődik.
app-full-access-continue = Folytatás a böngészőben
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Üríti a Spam mappát?
       *[trash] Üríti a Kukát?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] A Spam mappa teljes tartalma véglegesen törlődik a szerverről. Ez nem vonható vissza.
           *[other] A Spam mappa teljes tartalma véglegesen törlődik a szerverről, mind a(z) { $n } fiókban. Ez nem vonható vissza.
        }
       *[trash] { $n ->
            [one] A Kuka teljes tartalma véglegesen törlődik a szerverről. Ez nem vonható vissza.
           *[other] A Kuka teljes tartalma véglegesen törlődik a szerverről, mind a(z) { $n } fiókban. Ez nem vonható vissza.
        }
    }
app-empty-bin = { $bin ->
        [spam] Spam ürítése
       *[trash] Kuka ürítése
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Törli ezt: „{ $name }”?
app-delete-folder-body = Ez egy mappa a fiók szerverén: a benne lévő levelekkel együtt törlődik.
app-delete-label-body = A címke törlődik a Gmailből. A levelek, amelyeken rajta volt, a helyükön maradnak.
# A label of a JMAP account (Fastmail): its server, not Gmail. “Done” is app-view-done.
app-delete-jmap-label-body = A címke törlődik a levelezőszerverről. A csak alatta lévő levelek a Kész mappába kerülnek; a többi a helyén marad.
app-delete-proton-label-body = A címke törlődik a Proton Mailből. A levelek, amelyeken rajta volt, a helyükön maradnak.
app-delete-proton-folder-body = A mappa törlődik a Proton Mailből. A benne lévő levelek az „Összes levél” mappában maradnak.
# A tag of an IMAP account (a keyword on its messages).
app-delete-tag-body = A kulcsszó lekerül a levelekről a levelezőszerveren. A levelek a helyükön maradnak.
app-delete-folder = Mappa törlése
app-delete-label = Címke törlése
app-delete-tag = Kulcsszó törlése
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Ebből a fiókból törlődik:
       *[other] { $n } fiókban megvan. Válassza ki, melyekből törlődjön:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Újbóli bejelentkezés
app-status-sign-in = Bejelentkezés
app-status-microsoft-ended = A Microsoft lezárta a fiók bejelentkezését. Az újbóli bejelentkezéshez a Nimbra megnyitja a Microsoftot a böngészőben.
app-status-waiting-microsoft = Várakozás a Microsoftra
app-status-waiting-google = Várakozás a Google-ra
app-status-finish-in-browser = Fejezze be a bejelentkezést a böngészőben, majd térjen vissza ide.
app-status-google-app-password = A Google már nem fogadja el a fiók alkalmazásjelszavát. Jelentkezzen be újra egy újjal.
app-status-jmap-password = A szerver már nem fogadja el a fiók jelszavát. Jelentkezzen be újra, vagy használjon alkalmazásjelszót vagy API-kulcsot, ha a szerver ad ilyet.
app-status-jmap-token = A szerver már nem fogadja el a fiók API-tokenjét. Jelentkezzen be újra egy újjal.
app-status-own-servers = A levelezőszerver már nem fogadja el a fiók jelszavát. Jelentkezzen be újra, vagy használjon alkalmazásjelszót, ha a fiókban be van kapcsolva a kétlépcsős bejelentkezés.
app-status-connect = Csatlakoztassa a postafiókját
app-status-first-gmail = Adja hozzá a Gmailt a Google-fiókjában létrehozott alkalmazásjelszóval, vagy bármilyen más címet. A levelei ezen a { -device } maradnak, titkosítva.
app-status-add-gmail = Gmail hozzáadása
app-status-google = A bejelentkezéshez a Nimbra megnyitja a Google-t a böngészőben. Olvashatja és archiválhatja a leveleit, és elküldheti, amit ír. A levelek végleges törlése előtt a Google először engedélyt kér Öntől.
app-status-connect-gmail = Gmail csatlakoztatása
app-status-failed = Valami hiba történt
app-status-try-again = Újra
app-status-waiting-secrets = { $os ->
        [macos] Várakozás a kulcskarikára
        [windows] Várakozás a Hitelesítőadat-kezelőre
       *[linux] Várakozás a kulcstartóra
    }
app-status-fetching = A postafiók betöltése
app-status-few-seconds = Ez néhány másodpercig tart.
app-welcome-private = A Nimbra a szolgáltatójával jelentkezik be. A levelei ezen a { -device } maradnak, titkosítva.
app-status-other-address = Másik cím használata
app-google-before = Korábban Google-lal jelentkezett be?
app-use-google-sign-in = Google-bejelentkezés használata
app-google-stuck = Elakadt a Google oldalán?
app-use-app-password = Alkalmazásjelszó használata

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Az értesítések működnek.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] További { $n } új üzenet
       *[other] További { $n } új üzenet
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Még nincs válasz
app-mailbox-back-from-snooze = Visszatért a halasztásból
# An account whose server has stopped answering, or several ("Work, Home +1"); { $time }
# is when it last answered: "9:41 PM", with the date when not today.
app-mailbox-last-updated = { $account }: utoljára frissítve { $time }
# The same, when it has not answered since Nimbra started.
app-mailbox-not-checked = { $account }: nem sikerült új leveleket keresni
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = A piszkozat nem lett törölve: { $error }
app-mailbox-account-offline = Ez a fiók offline. A módosítás akkor történik meg, amikor újra elérhető.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Adjon hozzá egy fiókot a küldéshez, vagy inkább másolja ki a jelentést.
app-diagnostics-composing = Fejezze be vagy zárja be az éppen írt üzenetet, majd próbálja újra.
app-diagnostics-not-opened = Az üzenetet nem sikerült megnyitni. Inkább másolja ki a jelentést.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Mi történt, és mit csinált éppen?{"\u000A"}{"\u000A"}{"\u000A"}A diagnosztikai jelentés mellékelve. Nincs benne levél, cím vagy jelszó.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Címeket javasol, személyeket talál a keresésben, és megjeleníti a fotóikat, a Macen lévő névjegyek alapján. Semmi sem kerül el sehová.
app-contacts-restricted = Az Apple Kontaktok nem érhető el ezen a Macen.
app-contacts-denied = A Nimbra nem olvashatja a névjegyeit. Ezt a Rendszerbeállításokban engedélyezheti.
app-contacts-not-asked = A Nimbrának engedély kell a névjegyei olvasásához.
app-contacts-waiting = Várakozás, hogy a macOS hozzáférést kérjen Öntől.
app-contacts-not-read = A névjegyeit nem sikerült beolvasni.
app-contacts-reading = A névjegyek beolvasása.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Ezen a Macen nincs e-mail-címmel rendelkező névjegy.
        [one] { $count } névjegy e-mail-címmel.
       *[other] { $count } névjegy e-mail-címmel.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Tárolva ettől: { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Levelek számlálása: eddig { $count } beszélgetés
       *[other] Levelek számlálása: eddig { $count } beszélgetés
    }
# With conversations off, after the conversations: their messages one by one, listed
# before they download. { $n } is the count, for the plural; { $count } is the same
# count as shown ("12,350").
app-kept-listing-messages = { $n ->
        [one] Üzenetek listázása: eddig { $count } üzenet
       *[other] Üzenetek listázása: eddig { $count } üzenet
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Levelek letöltése: { $count } beszélgetés van hátra
       *[other] Levelek letöltése: { $count } beszélgetés van hátra
    }
app-kept-paused-offline = Nincs internetkapcsolat
app-kept-paused-signed-out = Kijelentkezve. A folytatáshoz jelentkezzen be újra
app-kept-paused-slow-down = A szerver lassítást kért
app-kept-paused-no-answer = A szerver nem válaszol
app-kept-paused-daily-limit = Elérte a napi letöltési korlátot
app-kept-paused-retry = { $why }. Újrapróbálás: { $time }
app-kept-paused-retry-day = { $why }. Újrapróbálás: { $when }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Letöltések

## The loading screen, while the first load waits for the server.

app-loading-slow = A levelezőszerver lassan válaszol: egy nagy postafiók első alkalommal néhány percig is eltarthat. A Nimbra magától próbálkozik tovább; Önnek nincs teendője.
app-loading-rate-limited = A levelezőszolgáltatás arra kérte a Nimbrát, hogy lassítson egy kicsit. Magától próbálkozik tovább; Önnek nincs teendője.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit), under app-cooldown-title. { $account } is its
# address.
app-cooldown-card = Elérte a levelezőszolgáltatás korlátját: { $account }
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Újrapróbálkozás { $time } múlva
# The same, once the wait is over and it is being checked.
app-cooldown-now = Újrapróbálkozás…
# The card's title, and the notification when that starts.
app-cooldown-title = A szinkronizálás szünetel
app-cooldown-body = A(z) { $account } elérte a levelezőszolgáltatása korlátját. A Nimbra { $time } múlva magától újrapróbálkozik.

## For screen readers: the main window's panes.

# The list of conversations beside the sidebar.
app-list-a11y = Beszélgetések
app-file-window-failed = Nem sikerült megnyitni a fájlablakot: { $error }
