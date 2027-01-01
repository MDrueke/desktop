# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Offline állapotban van. A Nimbra pótolja a lemaradást, amikor visszatér a kapcsolat.
errors-no-answer = A(z) { $host } túl sokáig nem válaszolt. Próbálja újra egy pillanat múlva.
errors-signed-out = A bejelentkezése lejárt
errors-rate-limited = A Gmail most túlterhelt (túl sok kérés). Próbálja újra egy perc múlva.
errors-busy = A levelezőszerver most túlterhelt. Próbálja újra egy pillanat múlva.
errors-other-mailbox = A leveleket még nem lehet áthelyezni egy megosztott postafiók és egy másik postafiók között.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Ennek az üzenetnek nincs Message-ID azonosítója, ezért nem tehető át másik fiókba.
errors-not-kept = A kiszolgáló átvette ezt az üzenetet, de nincs abban a mappában.
errors-all-mail-hidden = A Gmail nem tud levelet kivenni egy postafiókból, amíg az Összes levél el van rejtve az IMAP elől. A Gmail beállításaiban, a Címkék alatt kapcsolja be az Összes levélnél a Megjelenítés IMAP-ban lehetőséget.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = A Microsoft nem engedte megnyitni ezt: { $address }. Ellenőrizze, hogy teljes hozzáférése van-e hozzá, és be van-e kapcsolva hozzá az IMAP (a rendszergazdája mindkettőt ellenőrizheti). Egy új engedély akár egy óra múlva kezd működni.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Ez nem e-mail-cím.
errors-shared-mailbox-own-address = Ez a fiók saját címe. Adjon hozzá egy vele megosztott postafiókot.
errors-shared-mailbox-already-there = Ez a megosztott postafiók már szerepel.
errors-shared-mailbox-not-microsoft = Megosztott postafiókot így csak Microsoft-fiók tud megnyitni.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Egy fiók legfeljebb { $most } megosztott postafiókot nyithat meg.
errors-shared-mailbox-no-id = A Nimbra nem tudta hozzáadni. Próbálja újra.
errors-may-have-arrived = A Gmail válasza nem érkezett meg. Ellenőrizze a kapcsolatot.
errors-too-large = Ez a beszélgetés túl nagy ahhoz, hogy a Nimbra megnyissa.
errors-draft-gone = Ez a piszkozat már nincs a Gmailben.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] Az iCloudhoz itt alkalmazásspecifikus jelszó kell, nem az Apple-fiókja jelszava.
       *[other] Ehhez itt alkalmazásjelszó kell, nem a fiók saját jelszava: { $name }.
    }
errors-auth-failed = A szerver nem fogadta el a felhasználónevet vagy a jelszót.
errors-smtp-turned-off = Jelentkezzen be újra a Microsofthoz a fiók leveleinek küldéséhez: a szervezete kikapcsolta az SMTP-n keresztüli küldést.
errors-needs-full-access = A végleges törléshez még egy engedély kell a Google-tól.
errors-needs-consent = Jelentkezzen be újra a Microsofthoz a fiók fotójának megjelenítéséhez.
errors-alias-not-an-address = Ez nem e-mail-cím.
errors-alias-own-address = Ez a fiók saját címe.
errors-alias-already-there = Ez a cím már szerepel.
# A background request stopped because what started it was paused.
errors-held = egy háttérkérés átadta a helyét
