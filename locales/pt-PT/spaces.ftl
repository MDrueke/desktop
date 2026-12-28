# Spaces: groups of accounts (Work, Personal…), switched at the bottom of the sidebar.

## The switcher at the bottom of the sidebar

spaces-new = Novo espaço
# Before there are Spaces: the switcher's one item, standing for every account (its tooltip,
# then what screen readers say), and the one row of its right-click menu.
spaces-home = Início
spaces-home-a11y = Início, todas as contas
spaces-hide-switcher = Ocultar o seletor de espaços
# The name of the Space the other accounts are in when the first Space is made.
spaces-first-name = Pessoal
# A new Space's name until it is renamed (made from Settings). { $n } is its place in the list.
spaces-new-name = Espaço { $n }
# Under Settings at the bottom of the sidebar: the Space shown and how many accounts it has.
sidebar-space-accounts =
    { $space } · { $n ->
        [0] Sem contas
        [one] { $n } conta
       *[other] { $n } contas
    }
# The sample mail's Spaces (screenshots).
spaces-sample-work = Trabalho
spaces-sample-side = Projeto paralelo
palette-deliver-sample = Entregar e-mail de exemplo

## New Space and Edit Space

spaces-new-title = Novo espaço
spaces-edit-title = Editar espaço
spaces-name-placeholder = Nome
spaces-icon = Ícone
spaces-color = Cor
spaces-accounts = Contas
spaces-accounts-note = As contas assinaladas passam do seu espaço para este.
spaces-create = Criar
spaces-save = Guardar

## An empty Space (no account in it yet)

# { $name } is the Space's name.
spaces-empty-title = Torne { $name } seu.
spaces-empty-list = Ainda sem contas neste espaço.
spaces-empty-sidebar = Ainda sem contas
spaces-empty-line = Um espaço tem a sua própria caixa de entrada, pesquisa e menu De, separados dos seus outros espaços. Adicione uma conta ou traga uma para aqui.
spaces-empty-add = Adicionar uma conta
spaces-empty-move-heading = Ou traga uma para aqui
spaces-empty-move = Mover para aqui
spaces-empty-move-a11y = Mover { $address } para { $space }
spaces-empty-show-all = Mostrar todas as { $n }
spaces-empty-keys = Mude de espaço com { $first } a { $last }

## A Space's right-click menu

spaces-menu-rename = Mudar o nome…
spaces-menu-icon = Ícone
spaces-menu-color = Cor
spaces-menu-mute = Silenciar notificações
spaces-menu-unmute = Reativar notificações
spaces-menu-badge-hide = Ocultar do indicador
spaces-menu-badge-show = Mostrar no indicador
spaces-menu-delete = Eliminar espaço…

## Names for screen readers

# A Space in the switcher with unread mail. { $name } is its name.
spaces-item-unread =
    { $n ->
        [one] { $name }, { $n } não lida
       *[other] { $name }, { $n } não lidas
    }
# A muted Space in the switcher with unread mail (its dot is grey). { $name } is its name.
spaces-item-unread-muted =
    { $n ->
        [one] { $name }, { $n } não lida, silenciado
       *[other] { $name }, { $n } não lidas, silenciado
    }
# The handle a row is dragged by.
spaces-reorder = Reordenar
spaces-color-none = Sem cor
spaces-color-red = Vermelho
spaces-color-orange = Laranja
spaces-color-yellow = Amarelo
spaces-color-green = Verde
spaces-color-mint = Menta
spaces-color-teal = Azul-petróleo
spaces-color-blue = Azul
spaces-color-purple = Roxo
spaces-color-pink = Rosa
spaces-color-gray = Cinzento
# The icon choice that shows the first letter of the Space's name.
spaces-icon-letter = Letra
spaces-icon-house = Casa
spaces-icon-briefcase = Pasta
spaces-icon-user = Pessoa
spaces-icon-users = Pessoas
spaces-icon-heart = Coração
spaces-icon-star = Estrela
spaces-icon-rocket = Foguetão
spaces-icon-code = Código
spaces-icon-book-open = Livro
spaces-icon-sparkles = Brilhos
spaces-icon-layers = Camadas
spaces-icon-zap = Relâmpago
spaces-icon-mail = E-mail
spaces-icon-palette = Paleta

## Deleting a Space

# { $name } is the Space's name.
spaces-delete-title = Eliminar “{ $name }”?
# { $first } is the name of the Space its accounts move to.
spaces-delete-detail = As contas passam para { $first }. Nenhum e-mail é eliminado.
spaces-delete-confirm = Eliminar espaço

## The command palette and the keys

# { $name } is the Space's name.
palette-go-to-space = Ir para o espaço { $name }
shortcuts-action-next-space = Espaço seguinte
shortcuts-action-prev-space = Espaço anterior
shortcuts-fixed-go-space = Ir para um espaço

## Settings › Spaces

settings-tab-spaces = Espaços
# Before there are Spaces: what they are, under the page's title.
settings-spaces-lede = Separe o trabalho da vida pessoal: um espaço agrupa as suas contas, e a barra lateral mostra um de cada vez.
settings-spaces-point-inbox = Caixa de entrada própria
settings-spaces-point-inbox-detail = A barra lateral, Todas as caixas de entrada, a pesquisa e o menu De mostram apenas as contas do espaço.
settings-spaces-point-switch = Mude num instante
# { $first } and { $last } are the keys of the first and the ninth Space (⌃1 and ⌃9 on a Mac).
settings-spaces-point-switch-detail = A partir da parte inferior da barra lateral, com { $first } a { $last } ou deslizando dois dedos.
settings-spaces-point-mute = Tranquilo quando silenciado
settings-spaces-point-mute-detail = Um espaço silenciado não envia notificações nem mostra indicador, apenas um ponto cinzento.
# Beside New Space.
settings-spaces-new-note = Escolha as contas ao criá-lo. As restantes ficam como estão.
# With Spaces: beside the switcher at the top of the page. { $first } and { $last } as above.
settings-spaces-intro-short = Cada espaço tem a sua própria caixa de entrada, pesquisa e menu De. Mude a partir da parte inferior da barra lateral, com { $first } a { $last } ou deslizando dois dedos.
settings-spaces-switcher = Mostrar o seletor de espaços
settings-spaces-switcher-detail = Aparece na parte inferior da barra lateral, mesmo antes de criar um espaço.
# The same setting while there are Spaces: then the switcher always shows.
settings-spaces-switcher-detail-on = Com um ou mais espaços aparece sempre. Desativado, fica oculto enquanto não houver nenhum.
settings-spaces-count =
    { $n ->
        [0] Sem contas
        [one] { $n } conta
       *[other] { $n } contas
    }
settings-spaces-muted = Silenciado
settings-spaces-off-badge = Fora do indicador
settings-spaces-empty = Arraste contas para aqui.

## An account's page in Settings › Accounts

settings-account-space = Espaço
settings-account-space-detail = O e-mail desta conta só aparece enquanto este espaço está aberto.
