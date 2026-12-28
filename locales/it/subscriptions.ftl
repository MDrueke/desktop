# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Iscrizioni
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Gestisci iscrizioni
subscriptions-reading = Controllo della tua posta…
subscriptions-none = Nessuna newsletter nella posta conservata su questo computer.
subscriptions-counted-since = Conta ciò che apri in Nimbra su questo computer dal { $date }. Un’email segnata come letta senza essere aperta non conta.

## The page's parts

subscriptions-by-hand = Da completare a mano
subscriptions-waiting = In corso
subscriptions-left = Iscrizioni annullate
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } di { $n }
subscriptions-still = Ancora iscritto
subscriptions-left-before = Annullate in precedenza
subscriptions-senders =
    { $n ->
        [one] { $n } mittente
       *[other] { $n } mittenti
    }

## The senders, to tick

subscriptions-pick = Seleziona quelli che vuoi lasciare.
subscriptions-picked =
    { $n ->
        [one] { $n } selezionato
       *[other] { $n } selezionati
    }
subscriptions-pick-none = Deseleziona tutto
# A button: ticks every sender with no email opened in Nimbra on this computer.
subscriptions-pick-unopened =
    { $n ->
        [one] Seleziona { $n } non aperto qui
       *[other] Seleziona i { $n } non aperti qui
    }
# Under a sender's name: how many emails, and the account they come to.
subscriptions-row = { $n } email · { $account }
# How many of a sender's emails were opened, under a bar.
subscriptions-never = Mai aperto
subscriptions-some = { $opened } di { $n }
subscriptions-not-counted = Non ancora contato
subscriptions-keep = Mantieni
subscriptions-kept = Mantenuto

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } mittente selezionato
       *[other] { $n } mittenti selezionati
    }
subscriptions-ask =
    { $n ->
        [one] Annullare l’iscrizione a { $n } mittente?
       *[other] Annullare l’iscrizione a { $n } mittenti?
    }
subscriptions-ask-now =
    { $n ->
        [one] { $n } richiesta parte subito.
       *[other] { $n } richieste partono subito.
    }
# Those that only take it on their website or by email.
subscriptions-ask-hand =
    { $n ->
        [one] { $n } è da completare a mano.
       *[other] { $n } sono da completare a mano.
    }
subscriptions-archive =
    { $n ->
        [one] Archivia anche { $n } sua conversazione nella posta in arrivo
       *[other] Archivia anche le loro { $n } conversazioni nella posta in arrivo
    }
# How many senders have answered, of all those asked.
subscriptions-answers =
    { $n ->
        [one] { $n } risposta di { $all }
       *[other] { $n } risposte di { $all }
    }

## What came of it, beside a sender

subscriptions-sent = Richiesta inviata
subscriptions-accepted = Richiesta accettata
subscriptions-done-by-hand = Fatto a mano
subscriptions-watch = Un mittente che ti scrive ancora dopo tre giorni torna in cima.

## To finish by hand: why, and the buttons

subscriptions-why-page = Accetta solo dal suo sito web
subscriptions-why-email = Accetta solo via email
subscriptions-why-refused = Ha rifiutato la richiesta automatica
subscriptions-why-unreached = Nimbra non è riuscito a contattarlo
subscriptions-why-unsure = Nimbra si è chiuso prima della risposta
subscriptions-why-still-writes = Ti scrive ancora dopo l’annullamento
subscriptions-opened-page = Hai aperto la sua pagina. È fatto?
subscriptions-opened-email = Hai preparato l’email. È inviata?
subscriptions-open-page = Apri la sua pagina
subscriptions-reopen-page = Apri di nuovo
subscriptions-prepare-email = Prepara l’email
subscriptions-again = Riprova
subscriptions-done = Fatto
subscriptions-stay = Resta iscritto a { $name }

## Once all have answered, when the page is closed

subscriptions-left-many =
    { $n ->
        [one] { $n } mittente ha accettato la tua richiesta.
       *[other] { $n } mittenti hanno accettato la tua richiesta.
    }
subscriptions-not-left-many =
    { $n ->
        [one] Resta { $n } mittente da completare a mano, in Iscrizioni.
       *[other] Restano { $n } mittenti da completare a mano, in Iscrizioni.
    }
