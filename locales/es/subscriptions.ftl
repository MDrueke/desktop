# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Suscripciones
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Gestionar suscripciones
subscriptions-reading = Revisando tu correo…
subscriptions-none = No hay boletines en el correo guardado en este ordenador.
subscriptions-counted-since = Cuenta lo que abres en Nimbra en este ordenador desde el { $date }. Un correo marcado como leído sin abrirlo no cuenta.

## The page's parts

subscriptions-by-hand = Por terminar a mano
subscriptions-waiting = En curso
subscriptions-left = Suscripciones canceladas
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } de { $n }
subscriptions-still = Aún suscrito
subscriptions-left-before = Canceladas antes
subscriptions-senders =
    { $n ->
        [one] { $n } remitente
       *[other] { $n } remitentes
    }

## The senders, to tick

subscriptions-pick = Marca los que quieras dejar.
subscriptions-picked =
    { $n ->
        [one] { $n } seleccionado
       *[other] { $n } seleccionados
    }
subscriptions-pick-none = Desmarcar todo
# A button: ticks every sender with no email opened in Nimbra on this computer.
subscriptions-pick-unopened =
    { $n ->
        [one] Marcar el { $n } no abierto aquí
       *[other] Marcar los { $n } no abiertos aquí
    }
# Under a sender's name: how many emails, and the account they come to.
subscriptions-row =
    { $n ->
        [one] { $n } correo · { $account }
       *[other] { $n } correos · { $account }
    }
# How many of a sender's emails were opened, under a bar.
subscriptions-never = Nunca abierto
subscriptions-some = { $opened } de { $n }
subscriptions-not-counted = Aún sin contar
subscriptions-keep = Conservar
subscriptions-kept = Conservado

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } remitente seleccionado
       *[other] { $n } remitentes seleccionados
    }
subscriptions-ask =
    { $n ->
        [one] ¿Cancelar la suscripción a { $n } remitente?
       *[other] ¿Cancelar la suscripción a { $n } remitentes?
    }
subscriptions-ask-now =
    { $n ->
        [one] { $n } solicitud sale ahora mismo.
       *[other] { $n } solicitudes salen ahora mismo.
    }
# Those that only take it on their website or by email.
subscriptions-ask-hand =
    { $n ->
        [one] { $n } tendrás que terminarla a mano.
       *[other] { $n } tendrás que terminarlas a mano.
    }
subscriptions-archive =
    { $n ->
        [one] Archivar también su { $n } conversación de tu bandeja de entrada
       *[other] Archivar también sus { $n } conversaciones de tu bandeja de entrada
    }
# How many senders have answered, of all those asked.
subscriptions-answers =
    { $n ->
        [one] { $n } respuesta de { $all }
       *[other] { $n } respuestas de { $all }
    }

## What came of it, beside a sender

subscriptions-sent = Solicitud enviada
subscriptions-accepted = Solicitud aceptada
subscriptions-done-by-hand = Hecho a mano
subscriptions-watch = Un remitente que te siga escribiendo pasados tres días vuelve arriba.

## To finish by hand: why, and the buttons

subscriptions-why-page = Solo lo acepta en su sitio web
subscriptions-why-email = Solo lo acepta por correo
subscriptions-why-refused = Ha rechazado la solicitud automática
subscriptions-why-unreached = Nimbra no ha podido contactar
subscriptions-why-unsure = Nimbra se cerró antes de recibir respuesta
subscriptions-why-still-writes = Te sigue escribiendo tras cancelar la suscripción
subscriptions-opened-page = Has abierto su página. ¿Ya está?
subscriptions-opened-email = Has preparado el correo. ¿Está enviado?
subscriptions-open-page = Abrir su página
subscriptions-reopen-page = Volver a abrir
subscriptions-prepare-email = Preparar el correo
subscriptions-again = Reintentar
subscriptions-done = Ya está
subscriptions-stay = Seguir suscrito a { $name }

## Once all have answered, when the page is closed

subscriptions-left-many =
    { $n ->
        [one] { $n } remitente ha aceptado tu baja.
       *[other] { $n } remitentes han aceptado tu baja.
    }
subscriptions-not-left-many =
    { $n ->
        [one] Queda { $n } remitente por terminar a mano, en Suscripciones.
       *[other] Quedan { $n } remitentes por terminar a mano, en Suscripciones.
    }
