# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = No tienes conexión. Nimbra se pondrá al día cuando vuelva la conexión.
errors-no-answer = { $host } tardó demasiado en responder. Vuelve a intentarlo en un momento.
errors-signed-out = Tu inicio de sesión caducó
errors-rate-limited = Gmail está ocupado ahora mismo (demasiadas solicitudes). Vuelve a intentarlo en un minuto.
errors-busy = El servidor de correo está ocupado. Vuelve a intentarlo en un momento.
errors-other-mailbox = Todavía no se puede mover correo entre un buzón compartido y otro buzón.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = Este mensaje no tiene Message-ID, así que no se puede poner en otra cuenta.
errors-not-kept = El servidor aceptó este mensaje, pero no está en esa carpeta.
errors-all-mail-hidden = Gmail no puede sacar correo de un buzón mientras Todos los correos está oculto en IMAP. En la configuración de Gmail, en Etiquetas, activa Mostrar en IMAP para Todos los correos.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft no te ha dejado abrir { $address }. Comprueba que tienes acceso total a él y que IMAP está activado para él (tu administrador puede comprobar ambas cosas). Un permiso nuevo puede tardar hasta una hora en funcionar.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = Eso no es una dirección de correo.
errors-shared-mailbox-own-address = Esa es la dirección de esta misma cuenta. Añade un buzón compartido con ella.
errors-shared-mailbox-already-there = Ese buzón compartido ya está.
errors-shared-mailbox-not-microsoft = Solo una cuenta de Microsoft puede abrir un buzón compartido de esta forma.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = Una cuenta puede abrir como máximo { $most } buzones compartidos.
errors-shared-mailbox-no-id = Nimbra no ha podido añadirlo. Inténtalo de nuevo.
errors-may-have-arrived = No llegó la respuesta de Gmail. Revisa tu conexión.
errors-too-large = Esta conversación es demasiado grande para abrirla en Nimbra.
errors-draft-gone = Ese borrador ya no está en Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] Aquí iCloud necesita una contraseña específica de app, no la contraseña de tu Cuenta de Apple.
       *[other] Aquí { $name } necesita una contraseña de aplicación, no la contraseña de la cuenta.
    }
errors-auth-failed = El servidor no aceptó el nombre de usuario o la contraseña.
errors-smtp-turned-off = Vuelve a iniciar sesión en Microsoft para enviar el correo de esta cuenta: su organización ha desactivado el envío por SMTP.
errors-needs-full-access = Eliminar definitivamente requiere un permiso más de Google.
errors-needs-consent = Vuelve a iniciar sesión en Microsoft para mostrar la foto de la cuenta.
errors-alias-not-an-address = Eso no es una dirección de correo.
errors-alias-own-address = Esa es la dirección de la propia cuenta.
errors-alias-already-there = Esa dirección ya está.
# A background request stopped because what started it was paused.
errors-held = una solicitud en segundo plano cedió el paso
