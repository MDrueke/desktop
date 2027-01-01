# Settings › General › Backup

settings-backup = Backup
settings-backup-title = Fazer backup dos ajustes
# Shown under the buttons until one is used.
settings-backup-detail = Preferências, contas, assinaturas, modelos, filtros, endereços, notas, cores dos marcadores, regras de cor, caixas de correio inteligentes, atalhos, ações rápidas e ações de deslizar, em um só arquivo. As regras de cor e as caixas de correio inteligentes contêm os endereços e as palavras que você informou. Senhas, logins e e-mails ficam de fora. O arquivo não é criptografado.
settings-backup-export = Exportar…

# The settings as a file someone edits by hand.
settings-file-title = Arquivo de ajustes
settings-file-detail = Suas preferências e atalhos em JSON, para editar ou guardar com seus outros arquivos de configuração. O que você muda nele passa a valer quando você volta ao Nimbra. As contas ficam de fora.
settings-file-open = Abrir arquivo
settings-file-not-an-object = ele não contém ajustes
settings-file-not-read = Não foi possível ler o arquivo de ajustes, e nada foi alterado: { $error }
settings-file-not-made = Não foi possível criar o arquivo de ajustes: { $error }
settings-file-not-saved = Não foi possível salvar o arquivo de ajustes, então o que você mudou em Ajustes não está nele: { $error }
settings-backup-import = Importar…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importar
# { $error } is the system's reason, in English.
settings-backup-not-made = Não foi possível fazer o backup: { $error }
# { $name } is the file's name.
settings-backup-saved = Salvo como “{ $name }”. Guarde-o em um lugar seguro.
settings-backup-saved-without-filters = Não foi possível ler os filtros de { $accounts }, então eles não estão no arquivo.
settings-backup-not-saved = Não foi possível salvar “{ $name }”: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Não foi possível abri-lo: { $error }
settings-backup-not-read = Não foi possível lê-lo: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Importado de “{ $name }”.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Entre em { $accounts } pela barra lateral.
settings-backup-imported-templates-skipped =
    { $n ->
        [one] Não foi possível adicionar { $n } modelo.
       *[other] Não foi possível adicionar { $n } modelos.
    }
settings-backup-imported-filters-skipped =
    { $n ->
        [one] Não foi possível adicionar { $n } filtro.
       *[other] Não foi possível adicionar { $n } filtros.
    }
settings-backup-imported-filters-failed = Não foi possível adicionar os filtros de { $accounts }.
# { $accounts } lists the addresses not on this computer ("a, b and c"); { $n } is how many.
settings-backup-imported-missing =
    { $n ->
        [one] Importado de “{ $name }”. Adicione { $accounts } e importe de novo para recuperar suas assinaturas.
       *[other] Importado de “{ $name }”. Adicione { $accounts } e importe de novo para recuperar as assinaturas delas.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by ", ".
settings-backup-list = { $rest } e { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Substituir seus ajustes?
settings-backup-replace = Substituir
# { $name } is the file's name.
settings-backup-replace-detail = Suas preferências, regras de cor, caixas de correio inteligentes, atalhos, ações rápidas e ações de deslizar passam a ser os de “{ $name }”.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = Suas preferências, regras de cor, caixas de correio inteligentes, atalhos, ações rápidas e ações de deslizar passam a ser os de “{ $name }”, assim como as assinaturas, os endereços e as cores dos marcadores de { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } não está neste { -device }: adicione a conta e importe de novo para recuperar suas assinaturas.
       *[other] { $accounts } não estão neste { -device }: adicione as contas e importe de novo para recuperar as assinaturas delas.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Também adiciona { $accounts }, sem login: entre quando terminar.
settings-backup-replace-spaces =
    { $n ->
        [one] O { $n } espaço dele substitui os seus.
       *[other] Os { $n } espaços dele substituem os seus.
    }
settings-backup-replace-templates =
    { $n ->
        [one] Ele adiciona { $n } modelo aos seus.
       *[other] Ele adiciona { $n } modelos aos seus.
    }
settings-backup-replace-filters =
    { $n ->
        [one] Ele adiciona { $n } filtro aos seus.
       *[other] Ele adiciona { $n } filtros aos seus.
    }
settings-backup-replace-filters-trash =
    { $n ->
        [one] { $n } deles move e-mails para a lixeira.
       *[other] { $n } deles movem e-mails para a lixeira.
    }
