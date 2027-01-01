# Settings › General › Backup

settings-backup = Copia de seguridad
settings-backup-title = Copia de seguridad de los ajustes
# Shown under the buttons until one is used.
settings-backup-detail = Preferencias, cuentas, firmas, plantillas, filtros, direcciones, notas, colores de etiquetas, reglas de color, buzones inteligentes, atajos, acciones rápidas y acciones de deslizamiento, en un solo archivo. Las reglas de color y los buzones inteligentes contienen las direcciones y las palabras que les diste. Las contraseñas, los inicios de sesión y el correo quedan fuera. El archivo no está cifrado.
settings-backup-export = Exportar…

# The settings as a file someone edits by hand.
settings-file-title = Archivo de ajustes
settings-file-detail = Tus preferencias y atajos en JSON, para editarlos o guardarlos con tus otros archivos de configuración. Lo que cambies en él se aplica al volver a Nimbra. Las cuentas quedan fuera.
settings-file-open = Abrir archivo
settings-file-not-an-object = no contiene ajustes
settings-file-not-read = No se pudo leer el archivo de ajustes y no se cambió nada: { $error }
settings-file-not-made = No se pudo crear el archivo de ajustes: { $error }
settings-file-not-saved = No se pudo guardar el archivo de ajustes, así que no contiene lo que cambiaste en Ajustes: { $error }
settings-backup-import = Importar…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importar
# { $error } is the system's reason, in English.
settings-backup-not-made = No se pudo hacer la copia de seguridad: { $error }
# { $name } is the file's name.
settings-backup-saved = Guardado como «{ $name }». Guárdalo en un lugar seguro.
settings-backup-saved-without-filters = No se han podido leer los filtros de { $accounts }, así que no están incluidos.
settings-backup-not-saved = No se pudo guardar «{ $name }»: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = No se pudo abrir: { $error }
settings-backup-not-read = No se pudo leer: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Importado desde «{ $name }».
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Inicia sesión en { $accounts } desde la barra lateral.
settings-backup-imported-templates-skipped =
    { $n ->
        [one] No se ha podido añadir { $n } plantilla.
       *[other] No se han podido añadir { $n } plantillas.
    }
settings-backup-imported-filters-skipped =
    { $n ->
        [one] No se ha podido añadir { $n } filtro.
       *[other] No se han podido añadir { $n } filtros.
    }
settings-backup-imported-filters-failed = No se han podido añadir los filtros de { $accounts }.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] Importado desde «{ $name }». Añade { $accounts } y vuelve a importar para recuperar sus firmas.
       *[other] Importado desde «{ $name }». Añade { $accounts } y vuelve a importar para recuperar sus firmas.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by ", ".
settings-backup-list = { $rest } y { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = ¿Reemplazar tus ajustes?
settings-backup-replace = Reemplazar
# { $name } is the file's name.
settings-backup-replace-detail = Tus preferencias, reglas de color, buzones inteligentes, atajos, acciones rápidas y acciones de deslizamiento pasan a ser los de «{ $name }».
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Tus preferencias, reglas de color, buzones inteligentes, atajos, acciones rápidas y acciones de deslizamiento pasan a ser los de «{ $name }», y también las firmas, direcciones y colores de etiquetas de { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } no está en este { -device }: añádela y vuelve a importar para recuperar sus firmas.
       *[other] { $accounts } no están en este { -device }: añádelas y vuelve a importar para recuperar sus firmas.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = También añade { $accounts }, sin sesión iniciada: inicia sesión al terminar.
settings-backup-replace-spaces =
    { $n ->
        [one] Su { $n } espacio sustituye a los tuyos.
       *[other] Sus { $n } espacios sustituyen a los tuyos.
    }
settings-backup-replace-templates =
    { $n ->
        [one] Añade { $n } plantilla a las tuyas.
       *[other] Añade { $n } plantillas a las tuyas.
    }
settings-backup-replace-filters =
    { $n ->
        [one] Añade { $n } filtro a los tuyos.
       *[other] Añade { $n } filtros a los tuyos.
    }
settings-backup-replace-filters-trash =
    { $n ->
        [one] { $n } de ellos mueve correo a la papelera.
       *[other] { $n } de ellos mueven correo a la papelera.
    }
