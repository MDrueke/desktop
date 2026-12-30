# Writing help: the user's own model (on this computer, their API key, or their installed
# Claude Code or Codex) summarizing, translating and editing mail. Settings › AI, the
# reader's card, and what went wrong.

## Where requests go

ai-provider-local = En este { -device }
ai-provider-anthropic = API de Anthropic
ai-provider-openai = API de OpenAI
ai-provider-gemini = API de Gemini
ai-provider-custom = Otro servicio
ai-provider-claude-code = Claude Code
ai-provider-codex = Codex
ai-provider-antigravity = Antigravity
# The card's line naming where it ran, before the model: "On this Mac · qwen3.5:9b".
ai-source-local = En este { -device }

## Settings › AI

settings-tab-ai = IA
settings-ai-on = Ayuda para escribir
settings-ai-on-detail = Resúmenes, traducciones y ediciones de un modelo que eliges tú. Nimbra no tiene servidor propio: las solicitudes van solo adonde elijas.
settings-ai-missing-model = Elige un modelo abajo. Hasta entonces, la Ayuda para escribir no aparece en tu correo.
settings-ai-missing-key = Añade tu clave de API abajo. Hasta entonces, la Ayuda para escribir no aparece en tu correo.
settings-ai-missing-program = El programa no está instalado donde Nimbra lo busca. Instálalo e inicia sesión, o elige otro proveedor. Hasta entonces, la Ayuda para escribir no aparece en tu correo.
settings-ai-missing-address = Esta dirección no se puede usar: necesita https, o http simple a localhost. Hasta que se corrija, la Ayuda para escribir no aparece en tu correo.
settings-ai-provider = Adónde van las solicitudes
settings-ai-provider-label = Proveedor
settings-ai-stays-local = Se queda en este { -device }: tu correo no se envía a ninguna parte.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-sends-to = Envía el correo sobre el que preguntas, y los correos que Nimbra encuentra para responder a tus preguntas, a { $provider }, según sus condiciones.
settings-ai-voice = Escribir como yo
settings-ai-voice-detail-local = Muestra al modelo hasta 10 correos que has enviado, para que lo que escribe suene como tú. Se quedan en este { -device }.
# { $provider }: a company ("Anthropic") or a service's address.
settings-ai-voice-detail = Muestra al modelo hasta 10 correos que has enviado, para que lo que escribe suene como tú. Se envían a { $provider } con tu petición.
settings-ai-address = Dirección
settings-ai-address-local-detail = Donde escucha Ollama, LM Studio, llama.cpp o Jan en este { -device }.
settings-ai-address-detail = La dirección compatible con OpenAI del servicio, que empieza por https://.
settings-ai-address-invalid = Usa una dirección https://, o una http:// en este { -device }.
settings-ai-detecting = Buscando Ollama y LM Studio…
# { $runtimes }: the names of what answered, "Ollama, LM Studio".
settings-ai-detected = En ejecución: { $runtimes }
settings-ai-detected-none = No hay nada en ejecución en las direcciones habituales.
settings-ai-install-hint = Instala Ollama o LM Studio y luego descarga un modelo como qwen3.5:9b o gemma4:12b.
settings-ai-key = Clave de API
settings-ai-key-placeholder = Pega tu clave de API
settings-ai-key-detail = Se guarda en { -secrets } y no se vuelve a mostrar.
settings-ai-key-optional = Solo si el servicio la pide. Se guarda en { -secrets }.
settings-ai-key-saved = Guardada en { -secrets }.
settings-ai-key-elsewhere = La clave guardada es para { $address } y no se envía a este servicio. Pega la de este si la pide.
settings-ai-key-save = Guardar
settings-ai-key-forget = Olvidar
settings-ai-model = Modelo
settings-ai-model-default = Predeterminado
settings-ai-model-detail = Los modelos que te ofrece este proveedor.
settings-ai-models-loading = Cargando modelos…
settings-ai-models-unavailable = Sin modelos
settings-ai-models-none = No ofrece ningún modelo.
settings-ai-models-none-local = Aún no hay modelos. Descarga uno y luego pulsa Actualizar.
settings-ai-models-no-runtime = No hay nada en ejecución. Abre Ollama o LM Studio y luego pulsa Actualizar.
settings-ai-models-no-key = Primero guarda tu clave de API.
settings-ai-models-refused = Se rechazó la clave.
settings-ai-refresh = Actualizar
settings-ai-limit = Límite de longitud de respuesta
settings-ai-limit-detail = Lo máximo que un modelo puede escribir en una respuesta, en tokens, incluido su razonamiento. Súbelo si las respuestas se cortan antes de terminar.
settings-ai-cli-program = Programa
settings-ai-cli-missing = No se encuentra. Instálalo e inicia sesión, luego vuelve a abrir esto.
settings-ai-cli-model-detail = Predeterminado es el modelo que elige Claude Code. Los demás son siempre su versión más reciente de ese tipo.
settings-ai-codex-model-detail = El modelo que Codex elige por ti.
settings-ai-claude-code-note = Funciona con tu propio Claude Code, con tu plan de Claude y según las condiciones de Anthropic. Nimbra nunca lee tu inicio de sesión y no le da ninguna herramienta.
settings-ai-codex-note = Funciona con tu propio Codex, con tu plan de ChatGPT o tu clave y según las condiciones de OpenAI. Nimbra nunca lee tu inicio de sesión y lo detiene si intenta usar una herramienta.
settings-ai-gemini-note = Consigue una clave en Google AI Studio, de un proyecto de Cloud con la facturación activada. En el nivel gratuito de Google, lo que envíes puede usarse para mejorar sus productos y pueden leerlo sus revisores.
settings-ai-antigravity-model-detail = Los modelos que ofrece tu Antigravity. Predeterminado es el que elige él.
settings-ai-antigravity-note = Funciona con tu propio Antigravity, con tu cuenta de Google o tu clave y según las condiciones de Google. Nimbra nunca lee tu inicio de sesión y lo detiene si intenta usar una herramienta. Necesita la versión 1.5.1 o posterior.
settings-ai-try = Probar
settings-ai-try-detail = Corrige una frase corta para comprobar que responde.
settings-ai-try-button = Probar
settings-ai-try-running = Preguntando…
# { $answer }: the model's answer.
settings-ai-try-worked = Funciona: «{ $answer }»
settings-ai-facts = Cómo funciona
settings-ai-fact-server = Nimbra no tiene servicio de IA ni servidor intermedio: habla directamente con el proveedor que elijas, con tu propia clave o inicio de sesión.
settings-ai-fact-review = Ningún modelo envía, mueve ni cambia nada. Ves cada respuesta antes y eliges qué conservar.
settings-ai-fact-tools = Los modelos reciben el texto sobre el que preguntas, o los correos que Nimbra encuentra para responder a tu pregunta, y nada más: ni herramientas ni archivos.

## The reader's card

ai-card-summary = Resumen
# { $language }: the language's own name, "Deutsch".
ai-card-translation = Traducción · { $language }
ai-card-thinking = Pensando…
# After the model's name, on an answer written like the user's own emails ("Haiku · like 8 of your emails").
ai-card-voice = { $count ->
    [one] como { $count } de tus correos
   *[other] como { $count } de tus correos
}
ai-card-copy = Copiar
ai-card-again = Reintentar
ai-card-close = Cerrar
ai-card-open-settings = Abrir Ajustes
# { $provider }: a company ("Anthropic") or a service's address.
ai-card-notice = Esto envía la conversación a { $provider }, según sus condiciones. Solo se te preguntará una vez.
ai-card-continue = Continuar
ai-card-cancel = Cancelar
ai-menu-summarize = Resumir
ai-menu-translate = Traducir mensaje
ai-menu-translate-to = Traducir a…
ai-language-search = Buscar idiomas
# The last row of the list of languages while the search names none of them:
# { $language } is what was typed, used as the language.
ai-menu-translate-typed = Traducir a «{ $language }»
ai-review-go = Generar

## The composer's writing help: ⌘J's menu and the card above the message

ai-compose-tip = Ayuda para escribir
ai-menu-write = Escribir…
ai-menu-tone = Cambiar el tono…
ai-menu-ask = Cambiar…
ai-menu-back = Atrás
ai-action-write = Escribir
ai-action-reply = Responder
ai-action-improve = Mejorar
ai-action-fix-grammar = Corregir gramática
ai-action-shorten = Acortar
ai-action-expand = Ampliar
ai-action-ask = Cambiar
ai-tone-friendlier = Más cercano
ai-tone-more-formal = Más formal
ai-tone-more-direct = Más directo
ai-tone-more-confident = Más seguro
ai-card-title = Ayuda para escribir
ai-ask-write = ¿Qué debería decir?
ai-ask-ask = ¿Qué debería cambiar?
# { $provider }: a company ("Anthropic") or a service's address.
ai-review-notice = Esto envía lo que escribiste, y la conversación a la que respondes, a { $provider }, según sus condiciones. Solo se te preguntará una vez.
# The same, with Settings › AI › Write like me on.
ai-review-notice-voice = Esto envía lo que escribiste, la conversación a la que respondes y hasta 10 correos que ya enviaste, como ejemplos de cómo escribes, a { $provider }, según sus condiciones. Solo se te preguntará una vez.
ai-review-nothing = Escribe algo primero, o selecciona el texto que quieras cambiar.
ai-review-replace = Reemplazar
ai-review-insert = Insertar
ai-review-apply-tip = Ponerlo en el mensaje
ai-review-stop = Detener
ai-review-discard = Descartar

## Fix grammar, in the message itself: the bar over it, and each correction's own box

ai-fix-word = Una corrección
ai-fix-working = Corrigiendo…
ai-fix-previous = Corrección anterior
ai-fix-next = Corrección siguiente
ai-fix-original = Original
ai-fix-reject = Rechazar
ai-fix-accept = Aceptar
ai-fix-accepted = Correcciones aceptadas
ai-fix-rejected = Tu texto ha vuelto
ai-fix-none = No se encontraron errores
ai-fix-put-back = Restablecer
ai-fix-correct = Corregir
ai-fix-count = { $count ->
    [one] { $count } corrección
    *[other] { $count } correcciones
}

# The same, once writing help changed the message any other way (shorter, as asked, translated)
ai-edit-word = Un cambio
ai-edit-previous = Cambio anterior
ai-edit-next = Cambio siguiente
ai-edit-accepted = Cambios aceptados
ai-edit-none = Nada que cambiar
ai-edit-count = { $count ->
    [one] { $count } cambio
    *[other] { $count } cambios
}

## What went wrong (`AiError`)

ai-error-not-set-up = La ayuda para escribir aún no está configurada: elige un proveedor y un modelo en Ajustes › IA.
ai-error-bad-endpoint = No se puede usar esa dirección. Usa https://, o http:// solo en este { -device }.
ai-error-unreachable = Nadie respondió. ¿Está en ejecución el modelo y tienes conexión?
ai-error-unauthorized = Se rechazó la clave o el inicio de sesión.
ai-error-rate-limited = El proveedor está ocupado o se alcanzó el límite de tu plan. Vuelve a intentarlo más tarde.
ai-error-no-such-model = Ese modelo no está disponible. Elige otro en Ajustes › IA.
ai-error-too-long = Es demasiado largo para este modelo.
ai-error-provider = El proveedor no pudo responder esta vez.
ai-error-bad-answer = No se pudo leer la respuesta.
ai-error-cli-missing = El programa no está instalado donde Nimbra lo busca.
ai-error-cli-signed-out = No ha iniciado sesión. Ábrelo en una terminal e inicia sesión primero.
ai-error-tool-refused = Intentó usar una herramienta, así que Nimbra lo detuvo.
ai-error-cli-outdated = Esta versión es demasiado antigua para Nimbra. Actualízala y vuelve a intentarlo.
ai-error-cli-extras = Tiene hooks o servidores MCP configurados, que podrían ejecutarse antes de que Nimbra pueda detenerlos. Quítalos o elige otro proveedor.
ai-error-timed-out = No hubo respuesta a tiempo.
ai-error-cancelled = Detenido.

## An answer stopped at the limit (Settings › AI) before it was finished

# { $limit }: the limit in tokens, its thousands grouped ("10,000"); always a round number of thousands.
ai-limit-reached = La respuesta llegó al límite de { $limit } tokens y se detuvo antes de terminar.
ai-limit-change = Cambiar límite

## The panel beside the mail (ask_panel.rs)

ask-title = Preguntar
ask-placeholder = Un correo que encontrar, una pregunta…
# The field once something was asked: a correction ("no, the whole year") or another question.
ask-placeholder-next = Precisa, o pregunta otra cosa…
# Over questions about the email that is open. { $subject }: its subject.
ask-about-open = Sobre «{ $subject }»
# Over questions about every email.
ask-about-all = En todo tu correo
ask-new = Nueva conversación
ask-send = Preguntar
ask-stopped = Detenido.
ask-suggest-find = Encuentra las facturas del mes pasado
ask-suggest-week = ¿Qué ha llegado importante esta semana?
ask-suggest-todo = ¿Qué tengo que hacer?
ask-suggest-reply = Prepara una respuesta
ask-needs-model = Elige en Ajustes › IA el modelo que responde.
# { $provider }: a company ("Anthropic") or a service's address.
ask-notice = Tus preguntas se enviarán a { $provider }, según sus condiciones. Si hay que leer correos para responder, también se enviarán allí. Solo se te preguntará una vez.
ask-replying = La respuesta está abierta. El texto propuesto se escribe en ella: léelo antes de enviarlo.
ask-reply-busy = Termina o cierra primero el mensaje que estás escribiendo.
# The model's answer could not be used.
ask-unclear = El modelo no lo ha entendido. Inténtalo de nuevo o dilo de otra forma.
ask-looking = Buscando…
ask-found = { $n ->
    [one] { $count } correo encontrado. Está en la lista.
   *[other] { $count } correos encontrados. Están en la lista.
}
ask-found-about = Unos { $count } correos encontrados. Están en la lista.
ask-found-none = Ningún correo encontrado.
ask-wider-dates = Buscar en cualquier fecha
ask-wider-words = Buscar sin las palabras
ask-read = { $count ->
    [0] La IA no ha leído ningún correo
    [one] { $count } correo leído por la IA
   *[other] { $count } correos leídos por la IA
}
# When not all that was found was read. { $found }: how many were found.
ask-read-of = Correos leídos por la IA: { $count } de { $found } encontrados
# { $found }: how many were counted, and there are more.
ask-read-of-more = Correos leídos por la IA: { $count } de más de { $found } encontrados
# A button: has the AI read { $count } more of the emails found, and answer again.
ask-read-more = Leer { $count } más
# A button: opens a reply to { $name }, who wrote the email the answer comes from.
ask-reply-to = Responder a { $name }
# { $provider }: the company whose model was asked, such as Anthropic.
ask-sealed = { $count ->
    [one] Un correo encontrado está cifrado: no se ha enviado a { $provider }. La respuesta puede estar incompleta.
   *[other] { $count } correos encontrados están cifrados: no se han enviado a { $provider }. La respuesta puede estar incompleta.
}
# { $what }: what was looked for, as the ask-with- messages say it: "from Orange, “invoice”".
ask-step-searched = Búsqueda: { $what }
ask-step-read = Leyendo «{ $subject }»
ask-with-word = «{ $word }»
ask-with-from = de { $who }
ask-with-to = para { $who }
ask-with-person = con { $who }
ask-with-subject = asunto «{ $word }»
ask-with-attachment = con un archivo adjunto
ask-with-since = desde el { $day }
ask-with-before = antes del { $day }
ask-with-not = no { $what }
ask-with-or = o
