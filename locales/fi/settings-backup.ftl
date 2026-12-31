# Settings › General › Backup

settings-backup = Varmuuskopio
settings-backup-title = Varmuuskopioi asetukset
# Shown under the buttons until one is used.
settings-backup-detail = Asetukset, tilit, allekirjoitukset, mallipohjat, suodattimet, osoitteet, muistiinpanot, tunnisteiden värit, värisäännöt, älykkäät postilaatikot, pikanäppäimet, pikatoiminnot ja pyyhkäisytoiminnot yhdessä tiedostossa. Värisäännöt ja älykkäät postilaatikot sisältävät niihin antamasi osoitteet ja sanat. Salasanat, kirjautumiset ja viestit jäävät pois. Tiedostoa ei salata.
settings-backup-export = Vie…

# The settings as a file someone edits by hand.
settings-file-title = Asetustiedosto
settings-file-detail = Asetuksesi ja pikanäppäimesi JSON-muodossa muokattavaksi tai säilytettäväksi muiden määritystiedostojesi kanssa. Tiedostoon tekemäsi muutokset tulevat voimaan, kun palaat Nimbraan. Tilit jäävät pois.
settings-file-open = Avaa tiedosto
settings-file-not-an-object = siinä ei ole asetuksia
settings-file-not-read = Asetustiedostoa ei voitu lukea, eikä mitään muutettu: { $error }
settings-file-not-made = Asetustiedostoa ei voitu luoda: { $error }
settings-file-not-saved = Asetustiedostoa ei voitu tallentaa, joten Asetuksissa tekemäsi muutokset puuttuvat siitä: { $error }
settings-backup-import = Tuo…
# The button of the system's Open dialog.
settings-backup-import-prompt = Tuo
# { $error } is the system's reason, in English.
settings-backup-not-made = Varmuuskopiota ei voitu tehdä: { $error }
# { $name } is the file's name.
settings-backup-saved = Tallennettu nimellä ”{ $name }”. Säilytä se turvallisessa paikassa.
settings-backup-saved-without-filters = Tilien { $accounts } suodattimia ei voitu lukea, joten ne eivät ole mukana.
settings-backup-not-saved = Tiedostoa ”{ $name }” ei voitu tallentaa: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Sitä ei voitu avata: { $error }
settings-backup-not-read = Sitä ei voitu lukea: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Tuotu tiedostosta ”{ $name }”.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Kirjaudu sivupalkista tileille { $accounts }.
settings-backup-imported-templates-skipped = { $n } mallipohjaa ei voitu lisätä.
settings-backup-imported-filters-skipped = { $n } suodatinta ei voitu lisätä.
settings-backup-imported-filters-failed = Tilien { $accounts } suodattimia ei voitu lisätä.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] Tuotu tiedostosta ”{ $name }”. Lisää tili { $accounts } ja tuo sitten uudelleen palauttaaksesi sen allekirjoitukset.
       *[other] Tuotu tiedostosta ”{ $name }”. Lisää tilit { $accounts } ja tuo sitten uudelleen palauttaaksesi niiden allekirjoitukset.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by the
# separator below.
settings-backup-list = { $rest } ja { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Korvataanko asetuksesi?
settings-backup-replace = Korvaa
# { $name } is the file's name.
settings-backup-replace-detail = Asetuksesi, värisääntösi, älykkäät postilaatikkosi, pikanäppäimesi, pikatoimintosi ja pyyhkäisytoimintosi korvataan tiedoston ”{ $name }” vastaavilla.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Asetuksesi, värisääntösi, älykkäät postilaatikkosi, pikanäppäimesi, pikatoimintosi ja pyyhkäisytoimintosi korvataan tiedoston ”{ $name }” vastaavilla, samoin näiden tilien allekirjoitukset, osoitteet ja tunnisteiden värit: { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] Tämä tili ei ole tässä { -device }: { $accounts }. Lisää se ja tuo sitten uudelleen palauttaaksesi sen allekirjoitukset.
       *[other] Nämä tilit eivät ole tässä { -device }: { $accounts }. Lisää ne ja tuo sitten uudelleen palauttaaksesi niiden allekirjoitukset.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Se lisää myös tilit { $accounts } kirjautumatta: kirjaudu sisään, kun tuonti on valmis.
settings-backup-replace-spaces =
    { $n ->
        [one] Sen { $n } tila korvaa omasi.
       *[other] Sen { $n } tilaa korvaavat omasi.
    }
settings-backup-replace-templates =
    { $n ->
        [one] Se lisää { $n } mallipohjan omiesi rinnalle.
       *[other] Se lisää { $n } mallipohjaa omiesi rinnalle.
    }
settings-backup-replace-filters =
    { $n ->
        [one] Se lisää { $n } suodattimen omiesi rinnalle.
       *[other] Se lisää { $n } suodatinta omiesi rinnalle.
    }
settings-backup-replace-filters-trash = { $n } niistä siirtää viestejä roskakoriin.
