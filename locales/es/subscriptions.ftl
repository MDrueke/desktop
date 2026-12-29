# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Suscripciones
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Gestionar suscripciones
subscriptions-reading = Revisando tu correo…
subscriptions-none = No hay boletines en el correo guardado en este ordenador.

## The page's parts

subscriptions-by-hand = Por terminar a mano
subscriptions-waiting = En curso
subscriptions-left = Suscripciones canceladas
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } de { $n }
subscriptions-left-before = Canceladas antes
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = Nunca abiertos
subscriptions-part-others = Los demás
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = Buzón mostrado

## The senders, to tick

subscriptions-picked =
    { $n ->
        [one] { $n } seleccionado
       *[other] { $n } seleccionados
    }
subscriptions-pick-none = Desmarcar todo
# Beside a sender: how many emails it sent, how many of them were opened, or how many were
# already read when Nimbra began to count.
subscriptions-emails =
    { $n ->
        [one] { $n } correo
       *[other] { $n } correos
    }
subscriptions-opened =
    { $opened ->
        [one] { $opened } abierto de { $n }
       *[other] { $opened } abiertos de { $n }
    }
subscriptions-marked-read =
    { $read ->
        [one] { $read } marcado como leído de { $n }
       *[other] { $read } marcados como leídos de { $n }
    }
subscriptions-keep = Conservar
subscriptions-kept = Conservado

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } remitente seleccionado
       *[other] { $n } remitentes seleccionados
    }
# Under the one above: how many of them write to a mailbox ("2 in Work"), or to how many
# mailboxes.
subscriptions-in = { $n } en { $account }
subscriptions-in-mailboxes =
    { $n ->
        [one] en { $n } buzón
       *[other] en { $n } buzones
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
