# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Mostrar ou ocultar barra lateral
sidebar-back = Retroceder
sidebar-forward = Avançar
sidebar-check-mail = Verificar correio

## Offline

sidebar-offline = Sem ligação
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting =
    { $n ->
        [one] Sem ligação · { $n } ação em espera
       *[other] Sem ligação · { $n } ações em espera
    }
sidebar-offline-detail = As alterações ficam guardadas e são enviadas quando a ligação voltar
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } está a demorar a responder
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting =
    { $n ->
        [one] { $n } ação em espera
       *[other] { $n } ações em espera
    }
sidebar-waiting-detail = As alterações ficam guardadas e são enviadas assim que o servidor responder

## Search field

sidebar-search = Pesquisar correio
sidebar-clear-search = Limpar pesquisa
sidebar-tree-a11y = Caixas de correio

## Section titles, drawn in capitals

sidebar-section-split = CATEGORIAS DA CAIXA DE ENTRADA
sidebar-section-accounts = CONTAS
sidebar-section-mailbox = CAIXA DE CORREIO
sidebar-section-labels = ETIQUETAS
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = PASTAS
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = MARCADORES
sidebar-section-shared = PARTILHADAS

## Rows

sidebar-all-inboxes = Todas as caixas de entrada
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden =
    { $n ->
        [one] { $n } oculta
       *[other] { $n } ocultas
    }
sidebar-hide-again = Ocultar novamente
sidebar-new-label = Nova etiqueta
sidebar-new-folder = Nova pasta
sidebar-new-tag = Novo marcador
sidebar-account-folders-a11y = { $account }, pastas
sidebar-account-labels-a11y = { $account }, etiquetas
sidebar-new-folder-in = Nova pasta em { $account }
sidebar-new-label-in = Nova etiqueta em { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Mostrar etiquetas dentro
sidebar-show-folders-inside = Mostrar pastas dentro
sidebar-hide-labels-inside = Ocultar etiquetas dentro
sidebar-hide-folders-inside = Ocultar pastas dentro

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Equipa
sidebar-demo-calendar = Calendário
sidebar-demo-newsletters = Newsletters
sidebar-demo-other = Outros
sidebar-demo-product = Produto
sidebar-demo-design = Design
sidebar-demo-finance = Finanças
sidebar-demo-travel = Viagens
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Trabalho · 3 contas

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Reiniciar
sidebar-update-install = Atualizar
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = O Nimbra { $version } está pronto
sidebar-update-available = O Nimbra { $version } está disponível
sidebar-update-restart-detail = Reinicie o Nimbra para atualizar
sidebar-update-install-detail = Instalar a atualização
# $version is the version just installed.
sidebar-just-updated = O Nimbra foi atualizado para { $version }
sidebar-read-changelog = Ler o registo de alterações
sidebar-open-release-notes = Abrir as notas de versão
sidebar-dismiss = Ignorar

## The Settings row at the bottom

sidebar-settings = Definições
sidebar-add-account = Adicionar conta
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } conta
       *[other] { $n } contas
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = A transferir e-mail
sidebar-counting = A contar e-mail
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent }%
sidebar-downloading-tip = O e-mail é guardado neste computador para o abrir e pesquisar sem o servidor
sidebar-downloaded = E-mail transferido
