# Sending a message: the undo pill, notices while offline and when it fails, and what the
# composer says when it can't be sent yet.

# The undo pill while a sent message can still be taken back.
sending-sending = Enviando…
sending-recovery-incomplete = Nimbra no pudo revisar todos los mensajes en espera. Mira Enviados y Borradores antes de volver a enviar.
sending-sent = Mensaje enviado.
# { $subject } is the message's subject, shortened.
sending-sent-waiting = Se envió «{ $subject }», que estaba en espera.
sending-copy-later = Nimbra guarda una copia y la deja en Enviados cuando el servidor lo permita.
sending-copy-unconfirmed = Nimbra no pudo comprobar que Enviados tenga una copia.
sending-copy-no-sent = Esta cuenta no tiene carpeta de Enviados, así que Nimbra guarda una copia. Elige una en Ajustes › Cuentas y Nimbra la dejará allí.
sending-choose-sent = Elegir carpeta de Enviados

# Send, while the From address is changing and the files are still being moved.
sending-moving-attachments = Los adjuntos aún se están moviendo a la cuenta que elegiste. Vuelve a intentarlo en un momento.
sending-empty = Escribe primero un asunto o un mensaje.
# Send, with an address that is not one, or with none at all.
sending-wrong-address = «{ $address }» no es una dirección de correo válida.
sending-no-recipient = Añade al menos un destinatario.
sending-too-large = Los adjuntos pueden sumar 25 MB en total.
sending-sample-mode = Modo de muestra: el mensaje no se envió a ningún sitio.
sending-not-connected = Esa cuenta no está conectada. Vuelve a intentarlo en un momento.
# { $error } is the server's or the system's own explanation, in English.
sending-not-sent-error = No se envió: { $error }

# Offline
sending-offline-queued = No tienes conexión. El mensaje se enviará cuando vuelva la conexión.
sending-offline-not-kept = No tienes conexión y el mensaje no se puede guardar en este { -device }. No salgas hasta que se haya enviado.
sending-busy-queued = El servidor de correo está ocupado. El mensaje se enviará en un momento.

# Back online after waiting. { $unsure } is "yes" when the message may already have gone
# out; { $saved } is "yes" when it was saved to Drafts.
sending-back-online = Conexión restablecida.
sending-back-online-kept =
    Conexión restablecida. «{ $subject }» { $unsure ->
        [yes] puede que ya se haya enviado: revisa Enviados
       *[no] no se pudo enviar
    }. { $saved ->
        [yes] Está en Borradores.
       *[no] Se guarda en este { -device }.
    }
sending-back-online-sent =
    { $n ->
        [one] Conexión restablecida. Se envió { $n } mensaje en espera.
       *[other] Conexión restablecida. Se enviaron { $n } mensajes en espera.
    }
# Changes (archive, read, labels…) the server refused, set aside after a few tries.
sending-set-aside =
    { $n ->
        [one] Conexión restablecida. Un cambio no se pudo hacer en el servidor.
       *[other] Conexión restablecida. { $n } cambios no se pudieron hacer en el servidor.
    }

# A message that could not be sent.
sending-maybe-sent = Puede que «{ $subject }» ya se haya enviado: revisa Enviados antes de volver a enviarlo.
sending-not-sent = «{ $subject }» no se envió.
sending-forwarded-gone = «{ $subject }» no se envió: el mensaje reenviado ya no está en el servidor, así que se quitaron sus adjuntos.
# { $why } is one of the sentences above; these say where the message is now.
sending-why-in-drafts = { $why } Está en Borradores.
sending-why-kept = { $why } Se guarda en este { -device }.
sending-why-lost = { $why } No se pudo guardar en ningún sitio, así que si sales se perderá.
# The account was signed out while a message was being written. { $why } says so.
sending-why-drafts-later = { $why } Lo que estabas escribiendo estará en Borradores cuando inicies sesión.

# Cancel on the messages waiting to be sent; { $n } is how many.
sending-called-back =
    { $n ->
        [one] El mensaje no se enviará. Pasará a Borradores cuando vuelva la conexión.
       *[other] Los mensajes no se enviarán. Pasarán a Borradores cuando vuelva la conexión.
    }

# A message found unfinished when Nimbra opens. { $what } is "A message" or the quoted subject.
sending-a-message = Un mensaje
sending-quoted-subject = «{ $subject }»
sending-quit-writing = { $what } quedó sin terminar.
sending-quit-unscheduled = { $what } no se programó antes de que Nimbra se cerrara.
# A draft written before quitting could not reach its server yet. { $why } is the sentence before.
sending-why-saved-locally = { $why } Está guardado localmente y pasará a Borradores en cuanto responda el servidor.
