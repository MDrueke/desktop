# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = Olet offline-tilassa. Nimbra jatkaa, kun yhteys palaa.
errors-no-answer = { $host } ei vastannut ajoissa. Yritä hetken päästä uudelleen.
errors-signed-out = Kirjautumisesi on vanhentunut
errors-rate-limited = Gmail on juuri nyt kiireinen (liian monta pyyntöä). Yritä uudelleen hetken päästä.
errors-busy = Sähköpostipalvelin on kiireinen. Yritä hetken päästä uudelleen.
errors-other-mailbox = Viestejä ei voi vielä siirtää yhteisen postilaatikon ja toisen postilaatikon välillä.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Viestillä ei ole Message-ID-tunnistetta, joten sitä ei voi laittaa toiselle tilille.
errors-not-kept = Palvelin otti viestin vastaan, mutta sitä ei ole kyseisessä kansiossa.
errors-all-mail-hidden = Gmail ei voi siirtää viestejä pois postilaatikosta, kun Kaikki viestit on piilotettu IMAPista. Ota Gmailin asetuksissa Tunnisteet-kohdassa käyttöön Näytä IMAPissa Kaikille viesteille.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft ei antanut sinun avata osoitetta { $address }. Tarkista, että sinulla on siihen täydet käyttöoikeudet ja että IMAP on sille käytössä (järjestelmänvalvojasi voi tarkistaa molemmat). Uusi käyttöoikeus voi alkaa toimia vasta tunnin kuluttua.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Se ei ole sähköpostiosoite.
errors-shared-mailbox-own-address = Se on tämän tilin oma osoite. Lisää postilaatikko, joka on jaettu sen kanssa.
errors-shared-mailbox-already-there = Tämä yhteinen postilaatikko on jo listalla.
errors-shared-mailbox-not-microsoft = Vain Microsoft-tili voi avata yhteisen postilaatikon tällä tavalla.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Tili voi avata enintään { $most } yhteistä postilaatikkoa.
errors-shared-mailbox-no-id = Nimbra ei voinut lisätä sitä. Yritä uudelleen.
errors-may-have-arrived = Gmailin vastaus ei tullut perille. Tarkista yhteys.
errors-too-large = Tämä keskustelu on liian suuri avattavaksi Nimbrassa.
errors-draft-gone = Luonnosta ei ole enää Gmailissa.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud vaatii tässä sovelluskohtaisen salasanan, ei Apple-tilisi salasanaa.
       *[other] Palvelu { $name } vaatii tässä sovellussalasanan, ei tilin omaa salasanaa.
    }
errors-auth-failed = Palvelin ei hyväksynyt käyttäjänimeä tai salasanaa.
errors-smtp-turned-off = Kirjaudu Microsoftiin uudelleen, jotta tilin postia voidaan lähettää: sen organisaatio on poistanut lähettämisen SMTP:n kautta käytöstä.
errors-needs-full-access = Pysyvä poistaminen vaatii Googlelta vielä yhden luvan.
errors-needs-consent = Kirjaudu Microsoftiin uudelleen, jotta tilin kuva voidaan näyttää.
errors-alias-not-an-address = Se ei ole sähköpostiosoite.
errors-alias-own-address = Se on tilin oma osoite.
errors-alias-already-there = Osoite on jo listalla.
# A background request stopped because what started it was paused.
errors-held = taustapyyntö väistyi
