# Settings › General › Backup

settings-backup = Cópia de segurança
settings-backup-title = Fazer cópia das definições
# Shown under the buttons until one is used.
settings-backup-detail = Preferências, contas, assinaturas, modelos, filtros, endereços, notas, cores das etiquetas, regras de cor, caixas de correio inteligentes, atalhos, ações rápidas e ações de deslizar, num só ficheiro. As regras de cor e as caixas de correio inteligentes contêm os endereços e as palavras que lhes deu. Palavras-passe, credenciais e e-mail ficam de fora. O ficheiro não está encriptado.
settings-backup-export = Exportar…

# The settings as a file someone edits by hand.
settings-file-title = Ficheiro de definições
settings-file-detail = As suas preferências e atalhos em JSON, para editar ou guardar com os seus outros ficheiros de configuração. O que alterar nele tem efeito quando voltar ao Nimbra. As contas ficam de fora.
settings-file-open = Abrir ficheiro
settings-file-not-an-object = não contém definições
settings-file-not-read = Não foi possível ler o ficheiro de definições e nada foi alterado: { $error }
settings-file-not-made = Não foi possível criar o ficheiro de definições: { $error }
settings-file-not-saved = Não foi possível guardar o ficheiro de definições, por isso o que alterou nas Definições não está nele: { $error }
settings-backup-import = Importar…
# The button of the system's Open dialog.
settings-backup-import-prompt = Importar
# { $error } is the system's reason, in English.
settings-backup-not-made = Não foi possível criar a cópia de segurança: { $error }
# { $name } is the file's name.
settings-backup-saved = Guardado como “{ $name }”. Mantenha-o num local seguro.
settings-backup-saved-without-filters = Não foi possível ler os filtros de { $accounts }, por isso não estão no ficheiro.
settings-backup-not-saved = Não foi possível guardar “{ $name }”: { $error }
# Why a file picked to import could not be used. { $error } is the system's reason.
settings-backup-not-opened = Não foi possível abri-lo: { $error }
settings-backup-not-read = Não foi possível lê-lo: { $error }
# After importing. { $name } is the file's name.
settings-backup-imported = Importado de “{ $name }”.
# Follows the sentence after importing. { $accounts } lists the accounts the file added,
# signed out ("a, b and c").
settings-backup-imported-added = Inicie sessão em { $accounts } a partir da barra lateral.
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
        [one] Importado de “{ $name }”. Adicione { $accounts } e importe novamente para recuperar as assinaturas.
       *[other] Importado de “{ $name }”. Adicione { $accounts } e importe novamente para recuperar as assinaturas.
    }
# Addresses as a sentence lists them: { $rest } is all but the last, joined by ", ".
settings-backup-list = { $rest } e { $last }
# What joins all but the last in that list ("a, b and c"): a comma and a space in English,
# "、" in Japanese and Chinese. Quoted, to keep its space.
settings-backup-list-separator = {", "}

## The dialog before importing

settings-backup-replace-title = Substituir as definições?
settings-backup-replace = Substituir
# { $name } is the file's name.
settings-backup-replace-detail = As preferências, regras de cor, caixas de correio inteligentes, atalhos, ações rápidas e ações de deslizar passam a ser os de “{ $name }”.
# { $accounts } lists the addresses ("a, b and c").
settings-backup-replace-detail-accounts = As preferências, regras de cor, caixas de correio inteligentes, atalhos, ações rápidas e ações de deslizar passam a ser os de “{ $name }”, tal como as assinaturas, endereços e cores das etiquetas de { $accounts }.
# Follows the sentence above. { $accounts } lists the addresses; { $n } is how many.
settings-backup-replace-missing =
    { $n ->
        [one] { $accounts } não está neste { -device }: adicione a conta e importe novamente para recuperar as assinaturas.
       *[other] { $accounts } não estão neste { -device }: adicione as contas e importe novamente para recuperar as assinaturas.
    }
# Follows the sentences above. { $accounts } lists the accounts the file adds to this
# device, signed out ("a, b and c"): passwords and sign-ins are never in the file.
settings-backup-replace-added = Também adiciona { $accounts }, sem sessão iniciada: inicie sessão quando terminar.
settings-backup-replace-spaces =
    { $n ->
        [one] O { $n } espaço do ficheiro substitui os seus.
       *[other] Os { $n } espaços do ficheiro substituem os seus.
    }
settings-backup-replace-templates =
    { $n ->
        [one] Adiciona { $n } modelo aos seus.
       *[other] Adiciona { $n } modelos aos seus.
    }
settings-backup-replace-filters =
    { $n ->
        [one] Adiciona { $n } filtro aos seus.
       *[other] Adiciona { $n } filtros aos seus.
    }
settings-backup-replace-filters-trash =
    { $n ->
        [one] { $n } deles move correio para o lixo.
       *[other] { $n } deles movem correio para o lixo.
    }
