## Quick actions (Settings › Shortcuts): what running one says

# The Undo pill; { $name } is the action's own name, { $n } how many conversations it did.
quick-done =
    { $name }: { $n ->
        [one] { $n } keskustelu
       *[other] { $n } keskustelua
    }
# Everything was as the action would set it.
quick-nothing = { $name }: ei muutettavaa.
# Conversations it left alone, and why (one of the reasons below, without a full stop).
quick-left =
    { $n ->
        [one] { $n } jäi ennalleen: { $why }.
       *[other] { $n } jäi ennalleen: { $why }.
    }
# Reasons; { $accounts } names one account or more ({ $count } is how many).
quick-no-folder =
    { $count ->
        [one] tilillä { $accounts } ei ole kansiota ”{ $folder }”
       *[other] tileillä { $accounts } ei ole kansiota ”{ $folder }”
    }
quick-no-tag =
    { $count ->
        [one] tilillä { $accounts } ei ole tunnistetta ”{ $tag }”
       *[other] tileillä { $accounts } ei ole tunnistetta ”{ $tag }”
    }
quick-not-connected =
    { $count ->
        [one] tili { $accounts } ei ole yhdistettynä
       *[other] tilit { $accounts } eivät ole yhdistettyinä
    }
# Accounts not opened since they were added, so their folders were never read.
quick-not-listed =
    { $count ->
        [one] tilin { $accounts } kansioita ei vielä tunneta, avaa tili kerran
       *[other] tilien { $accounts } kansioita ei vielä tunneta, avaa jokainen kerran
    }
# Drafts, or mail in Spam or Trash, that a search found.
quick-put-away = luonnoksissa, roskapostissa tai roskakorissa
# Reminders are kept with the mail on this computer.
quick-no-reminders = tässä { -device } säilytettäviä viestejä ei voi avata, joten mikään ei toisi niitä takaisin
# Several account names.
quick-two = { $one } ja { $two }
quick-more = { $one }, { $two } ja { $n } muuta

## Quick actions: their list in Settings › Shortcuts, and the page one is made on

quick-new = Uusi
quick-edit = Muokkaa
quick-delete = Poista
quick-delete-question = Poistetaanko ”{ $name }”?
# The page's title.
quick-title-new = Uusi pikatoiminto
quick-title-edit = Muokkaa pikatoimintoa
quick-name = Nimi
# An example of a name.
quick-name-placeholder = Uutiskirjeet
quick-key = Näppäin
quick-key-detail = Vaikuttaa avoimeen keskusteluun tai valittuihin keskusteluihin.
quick-key-clear = Poista näppäin
# Under the key: { $names } are the shortcuts or quick actions that have it now.
quick-key-used = { $key } on nyt käytössä: { $names }. Tallennus siirtää sen tälle.
# The heading over the steps below.
quick-steps = Vaiheet
quick-step-read = Luettu tai lukematon
quick-step-star = Tähti
quick-step-add-tags = Lisää tunnisteita
quick-step-remove-tags = Poista tunnisteita
# Snoozing it: a choice of the snooze menu's times; the first is none.
quick-step-remind = Muistuta minua
quick-no-reminder = Ei muistutusta
quick-remind-detail = Keskustelu poistuu saapuneista ja palaa silloin.
# A step in the line under its name; { $when } is one of the snooze menu's times.
quick-sum-snooze = Torkuta: { $when }
# Where the conversation goes, after the other steps.
quick-step-then = Sitten
# A step's options; the first leaves the conversation as it is.
quick-as-is = Jätä ennalleen
quick-mark-read = Merkitse luetuksi
quick-mark-unread = Merkitse lukemattomaksi
quick-star-on = Lisää tähti
quick-star-off = Poista tähti
quick-choose-tag = Valitse tunniste…
quick-no-tags = Ei vielä tunnisteita
quick-all-tags = Ei muita tunnisteita
# The ✕ on a tag in the list.
quick-tag-off = Poista ”{ $tag }” luettelosta
quick-then-stay = Jätä paikalleen
quick-then-archive = Arkistoi
quick-then-move = Siirrä
quick-folder = Kansio
quick-folder-detail = Etsitään nimen perusteella kunkin keskustelun omalta tililtä.
quick-choose-folder = Valitse kansio…
# Folders or tags that were renamed or deleted, or are in no account that is on.
quick-missing = Ei nyt millään tilillä: { $names }
quick-save = Tallenna
quick-needs = Tarvitaan nimi ja vähintään yksi vaihe.
# Its steps in a line, under its name.
quick-sum-add = Lisää { $tags }
quick-sum-remove = Poista { $tags }
quick-sum-move = Siirrä kansioon { $folder }
# The ? window, after nine quick actions: the rest ("+3" stands before it).
quick-sheet-more = Lisää: Asetukset › Pikanäppäimet
# Last in the quick actions menu of the toolbar: opens Settings › Shortcuts.
quick-menu-edit = Muokkaa pikatoimintoja…

quick-step-copy = Kopioi myös kansioon
quick-copy-detail = Toinen kopio, menipä keskustelu itse minne tahansa.
quick-no-copy = Ei kopiota
quick-sum-copy = Kopioi kansioon { $folder }
quick-one-folder = tilillä { $accounts } viesti voi olla vain yhdessä kansiossa, joten kopio siirtäisi sen
quick-step-save = Tallenna liitteet kansioon
quick-save-detail = Ennen kaikkea muuta; kumoaminen jättää tiedostot sinne.
quick-save-off = Älä tallenna
quick-save-gone = Ei nyt tällä tietokoneella: { $folder }
quick-sum-save = Tallenna liitteet kansioon { $folder }
quick-saving = { $name }: tallennetaan liitteitä…
quick-saved = Tiedostoja tallennettu kansioon { $folder }: { $n }. Kumoaminen jättää ne sinne.
quick-saved-before = Liitteet ovat jo kansiossa { $folder }.
quick-no-files = Ei tallennettavia liitteitä.
quick-saved-only = Luettelo muuttui sillä välin, joten muita vaiheita ei tehty.
quick-no-save-folder = kansioon ”{ $folder }” ei saada yhteyttä
quick-not-saved = tiedostoa ”{ $file }” ei voitu tallentaa ({ $error })
quick-not-read = liitteitä ei voitu lukea ({ $error })
quick-locked = salattu, eikä sitä voi avata täällä
