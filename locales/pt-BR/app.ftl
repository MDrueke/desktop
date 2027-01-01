# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Ver
app-cancel = Cancelar
app-settings-window = Ajustes

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = O Nimbra não conseguiu ler seu login no { -secrets }. Nada foi excluído e você continua conectado. Tente de novo e permita o acesso se { $os ->
        [linux] o seu ambiente de trabalho
       *[other] o { -os }
    } pedir.
app-keychain-waiting = { $os ->
        [linux] Seu ambiente de trabalho
       *[other] O { -os }
    } pode estar pedindo sua senha ou uma permissão, talvez atrás de outra janela. O Nimbra continua assim que tiver uma resposta.
app-store-unavailable = O Nimbra não conseguiu abrir o que guarda neste { -device }. Nada foi excluído. Permita o acesso { $os ->
        [macos] às Chaves
        [windows] ao Gerenciador de Credenciais
       *[linux] ao chaveiro
    } e abra o Nimbra de novo.
app-keyring-unavailable = O Nimbra não consegue guardar nem ler o seu login: o chaveiro não iniciou. Instale ou inicie um que ofereça o Secret Service, como GNOME Keyring, KWallet ou KeePassXC, e tente novamente.

## Mailbox names, as titles.

app-view-all-inboxes = Todas as caixas
app-view-inbox = Caixa de Entrada
app-view-primary = Pessoas
app-view-updates = Notificações
app-view-promotions = Newsletters
app-view-social = Social
app-view-other = Outros
app-view-starred = Com estrela
app-view-snoozed = Adiados
app-view-reminders = Lembretes
app-view-screener = Gatekeeper
app-view-scheduled = Programados
app-view-files = Arquivos
app-view-drafts = Rascunhos
app-view-sent = Enviados
app-view-done = Concluídos
app-view-all-mail = Todos os e-mails
app-view-archive = Arquivo
app-view-important = Importantes
app-view-spam = Spam
app-view-trash = Lixeira
# Settings › Appearance › Mailbox names: what Apple Mail (junk) and Outlook (the others) call
# Spam, Sent and Trash. Use the words those apps have in your language.
app-view-junk = Lixo Eletrônico
app-view-junk-email = Lixo Eletrônico
app-view-sent-items = Itens Enviados
app-view-deleted-items = Itens Excluídos
app-view-search = Busca
# A label whose name is not known yet.
app-view-label = Marcador
app-view-blocked = Bloqueados

## Search fields.

app-search-placeholder = Buscar e-mails
app-finder-placeholder = Buscar e-mails, pessoas e assuntos
app-palette-placeholder = Digite um comando, uma caixa ou palavras para buscar
app-label-name = Nome do marcador

## Notices.

app-list-changed = A lista mudou nesse meio-tempo, então nada foi feito.
# { $whose } is the account’s address.
app-other-sign-in-expired = O login de { $whose } expirou. Mude para essa conta para conectar de novo.
app-another-sign-in-expired = O login de outra conta expirou. Mude para ela para conectar de novo.
app-portable-unguarded = O Nimbra não conseguiu deixar as pastas dele nesta unidade só para você. Outras pessoas que usam este PC podem abri-las e alterá-las.
app-microsoft-expired = Seu login da Microsoft expirou. Entre de novo para continuar.
app-password-refused = O servidor deixou de aceitar a senha desta conta. Entre de novo para continuar.
app-token-refused = O servidor deixou de aceitar o token de API desta conta. Entre de novo para continuar.
app-google-expired = Seu login do Google expirou. Conecte de novo para continuar.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Excluir para sempre?
       *[other] Excluir { $n } para sempre?
    }
app-delete-forever-body = Elas são excluídas do servidor para sempre. Não é possível desfazer.
app-delete-forever = Excluir para sempre
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Permitir { $name }?
app-allow-assistant-body = { $name } quer usar as ferramentas de assistente do Nimbra. Ele só acessa as contas que você ativar em Ajustes › Assistentes MCP, e o Nimbra pergunta antes de enviar qualquer coisa. Os e-mails que ele lê vão para o provedor desse assistente.
app-allow-assistant = Permitir
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Enviar por { $name }?
app-assistant-send-body = { $name } escreveu esta mensagem de { $account }. Envie como está ou edite antes. Você ainda pode desfazer por alguns segundos depois de enviar.
app-assistant-send = Enviar
app-assistant-edit = Editar
app-assistant-send-new = novo
app-assistant-send-from = De
app-assistant-send-to = Para
app-assistant-send-cc = Cc
app-assistant-send-bcc = Cco
app-assistant-send-subject = Assunto
app-assistant-send-files = Arquivos
app-assistant-delete-title = Excluir este rascunho?
app-assistant-send-unknown = Você nunca escreveu para { $people }.
app-assistant-send-in = Envio em { $n } s
app-assistant-sending = Enviando por { $name }…
app-assistant-unsent = Não enviado. O rascunho continua em Rascunhos.
app-assistant-edit-busy = Termine ou feche primeiro o que está aberto no Nimbra e depois edite esta mensagem.
app-assistant-edit-changed = Este rascunho mudou nesse meio-tempo. Esta é a versão atual, sem as alterações que você fez na conversa.
app-assistant-answer = Responder à pergunta do assistente
app-assistant-send-people = { $n } destinatários
app-assistant-filter-title = Permitir que { $name } adicione um filtro?
app-assistant-filter-body = { $name } quer adicionar este filtro a { $account }. A partir de agora, ele vai organizar os novos e-mails de lá. Você pode alterá-lo em Ajustes › Filtros.
app-assistant-filter-delete-title = Permitir que { $name } exclua um filtro?
app-assistant-filter-delete-body = { $name } quer excluir este filtro de { $account }. Os e-mails já organizados ficam onde estão.
# An assistant asks to set up a smart mailbox or change a setting, which is shown below.
# { $name } is the assistant.
app-assistant-smart-title = Permitir que { $name } adicione uma caixa de correio inteligente?
app-assistant-smart-body = { $name } quer adicionar esta caixa de correio inteligente à barra lateral. Ela só lista e-mails e não move nada.
app-assistant-smart-add = Adicionar caixa de correio inteligente
app-assistant-smart-change-title = Permitir que { $name } altere uma caixa de correio inteligente?
# { $mailbox } is the name it has now.
app-assistant-smart-change-body = { $name } quer alterar “{ $mailbox }” para o seguinte.
app-assistant-smart-delete-title = Permitir que { $name } exclua uma caixa de correio inteligente?
app-assistant-smart-delete-body = { $name } quer excluir esta caixa de correio inteligente. Os e-mails que ela lista ficam onde estão.
# Before what else a smart mailbox lists: "Include messages from Trash".
app-assistant-smart-also = Também
app-assistant-change = Alterar
app-assistant-setting-title = Permitir que { $name } altere um ajuste?
app-assistant-setting-body = { $name } quer alterar este ajuste. Você pode desfazer a alteração em Ajustes.
app-assistant-setting = Ajuste
app-assistant-setting-now = Agora
# Before the value the setting would have.
app-assistant-setting-then = Muda para
app-assistant-setting-on = Ativado
app-assistant-setting-off = Desativado
app-assistant-suggest-title = Permitir que { $name } sugira alterações neste rascunho?
app-assistant-suggest-body = { $name } quer sugerir alterações em “{ $subject }”, em { $account }. Você as aceita ou rejeita na mensagem. Até você encerrar o Nimbra, ele pode ler o que você escreve neste rascunho e sugerir de novo.
app-assistant-settings-title = { $n ->
        [1] Permitir que { $name } altere um ajuste?
       *[other] Permitir que { $name } altere { $n } ajustes?
    }
app-assistant-settings-body = { $n ->
        [1] { $name } quer alterar este ajuste. Você pode desfazer a alteração em Ajustes.
       *[other] { $name } quer alterar estes ajustes, todos de uma vez. Você pode desfazer as alterações em Ajustes.
    }
# A setting's value now, then the one an assistant would give it: "Off → On".
app-assistant-settings-change = { $from } → { $to }
# In place of a value: there is none, such as an action with no keys.
app-assistant-settings-none = Nada
# A keyboard shortcut an assistant would change. $action is what it does ("Archive").
app-assistant-settings-shortcut = Atalho: { $action }
app-assistant-settings-hide-sidebar = Ocultar a barra lateral
app-assistant-settings-hidden-mailboxes = Caixas ocultas
app-full-access-title = Mais uma permissão
app-full-access-body = Excluir permanentemente exige o acesso completo do Google aos e-mails, que o Nimbra só pede quando precisa. O Google abre no seu navegador para permitir; nada é excluído até você permitir.
app-full-access-continue = Continuar no navegador
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Esvaziar o Spam?
       *[trash] Esvaziar a Lixeira?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Tudo no Spam é excluído do servidor para sempre. Não é possível desfazer.
           *[other] Tudo no Spam é excluído do servidor para sempre, nas { $n } contas. Não é possível desfazer.
        }
       *[trash] { $n ->
            [one] Tudo na Lixeira é excluído do servidor para sempre. Não é possível desfazer.
           *[other] Tudo na Lixeira é excluído do servidor para sempre, nas { $n } contas. Não é possível desfazer.
        }
    }
app-empty-bin = { $bin ->
        [spam] Esvaziar Spam
       *[trash] Esvaziar Lixeira
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Excluir “{ $name }”?
app-delete-folder-body = É uma pasta no servidor desta conta: ela é excluída com os e-mails que contém.
app-delete-label-body = O marcador é removido do Gmail. Os e-mails que o tinham ficam onde estão.
# A label of a JMAP account (Fastmail): its server, not Gmail. “Done” is app-view-done.
app-delete-jmap-label-body = O marcador é removido do seu servidor de e-mail. Os e-mails que estão só nele vão para Concluídos; os demais ficam onde estão.
app-delete-proton-label-body = O marcador é removido do Proton Mail. Os e-mails que o tinham ficam onde estão.
app-delete-proton-folder-body = A pasta é removida do Proton Mail. Os e-mails nela ficam em “Todos os e-mails”.
# A tag of an IMAP account (a keyword on its messages).
app-delete-tag-body = A etiqueta é removida dos e-mails no seu servidor de e-mail. Os e-mails ficam onde estão.
app-delete-folder = Excluir pasta
app-delete-label = Excluir marcador
app-delete-tag = Excluir etiqueta
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Ele é removido desta conta:
       *[other] { $n } contas têm este marcador. Escolha de quais removê-lo:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Entrar de novo
app-status-sign-in = Entrar
app-status-microsoft-ended = A Microsoft encerrou o login desta conta. O Nimbra abre a Microsoft no seu navegador para você entrar de novo.
app-status-waiting-microsoft = Aguardando a Microsoft
app-status-waiting-google = Aguardando o Google
app-status-finish-in-browser = Termine de entrar no seu navegador e depois volte aqui.
app-status-google-app-password = O Google deixou de aceitar a senha de app desta conta. Entre de novo com uma nova.
app-status-jmap-password = O servidor deixou de aceitar a senha desta conta. Entre de novo ou use uma senha de app ou chave de API, se o servidor oferecer.
app-status-jmap-token = O servidor deixou de aceitar o token de API desta conta. Entre de novo com um novo.
app-status-own-servers = O servidor de e-mail deixou de aceitar a senha desta conta. Entre de novo ou use uma senha de app se a conta tiver verificação em duas etapas.
app-status-connect = Conecte sua caixa de entrada
app-status-first-gmail = Adicione o Gmail com uma senha de app da sua Conta do Google, ou qualquer outro endereço. Seus e-mails ficam neste { -device }, criptografados.
app-status-add-gmail = Adicionar Gmail
app-status-google = O Nimbra abre o Google no seu navegador para você entrar. Ele pode ler e arquivar seus e-mails e enviar o que você escreve. Para excluir e-mails para sempre, ele pede sua permissão ao Google antes.
app-status-connect-gmail = Conectar Gmail
app-status-failed = Algo deu errado
app-status-try-again = Tentar de novo
app-status-waiting-secrets = { $os ->
        [macos] Aguardando as Chaves
        [windows] Aguardando o Gerenciador de Credenciais
       *[linux] Aguardando o chaveiro
    }
app-status-fetching = Buscando sua caixa de entrada
app-status-few-seconds = Isso leva alguns segundos.
app-welcome-private = O Nimbra entra pelo seu provedor. Seus e-mails ficam neste { -device }, criptografados.
app-status-other-address = Usar outro endereço
app-google-before = Já entrou com o Google antes?
app-use-google-sign-in = Usar login do Google
app-google-stuck = Travou na página do Google?
app-use-app-password = Usar uma senha de app

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = As notificações estão funcionando.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] Mais { $n } mensagem nova
       *[other] Mais { $n } mensagens novas
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Ainda sem resposta
app-mailbox-back-from-snooze = De volta do adiamento
# An account whose server has stopped answering, or several ("Work, Home +1"); { $time }
# is when it last answered: "9:41 PM", with the date when not today.
app-mailbox-last-updated = { $account }: última atualização { $time }
# The same, when it has not answered since Nimbra started.
app-mailbox-not-checked = { $account }: não foi possível verificar se há novos e-mails
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = O rascunho não foi excluído: { $error }
app-mailbox-account-offline = Essa conta está offline. A alteração é feita quando ela voltar.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Adicione uma conta para enviar o e-mail, ou copie o relatório.
app-diagnostics-composing = Termine ou feche a mensagem que está escrevendo e tente de novo.
app-diagnostics-not-opened = Não foi possível abrir a mensagem. Copie o relatório.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    O que aconteceu e o que você estava fazendo?{"\u000A"}{"\u000A"}{"\u000A"}O relatório de diagnóstico está anexado. Ele não contém e-mails, endereços nem senhas.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Sugere endereços, encontra pessoas na busca e mostra suas fotos, a partir dos contatos deste Mac. Nada é enviado para lugar nenhum.
app-contacts-restricted = O app Contatos da Apple não está disponível neste Mac.
app-contacts-denied = O Nimbra não tem permissão para ler seus contatos. Você pode permitir em Ajustes do Sistema.
app-contacts-not-asked = O Nimbra precisa da sua permissão para ler seus contatos.
app-contacts-waiting = Aguardando o macOS pedir seu acesso.
app-contacts-not-read = Não foi possível ler seus contatos.
app-contacts-reading = Lendo seus contatos.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Nenhum contato com endereço de e-mail neste Mac.
        [one] { $count } contato com endereço de e-mail.
       *[other] { $count } contatos com endereço de e-mail.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Guardados desde { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Contando e-mails: { $count } conversa até agora
       *[other] Contando e-mails: { $count } conversas até agora
    }
# With conversations off, after the conversations: their messages one by one, listed
# before they download. { $n } is the count, for the plural; { $count } is the same
# count as shown ("12,350").
app-kept-listing-messages = { $n ->
        [one] Listando mensagens: { $count } mensagem até agora
       *[other] Listando mensagens: { $count } mensagens até agora
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Baixando e-mails: falta { $count } conversa
       *[other] Baixando e-mails: faltam { $count } conversas
    }
app-kept-paused-offline = Você está offline
app-kept-paused-signed-out = Sessão encerrada. Entre novamente para continuar
app-kept-paused-slow-down = O servidor pediu para ir mais devagar
app-kept-paused-no-answer = O servidor não está respondendo
app-kept-paused-daily-limit = Limite diário de download atingido
app-kept-paused-retry = { $why }. Nova tentativa às { $time }
app-kept-paused-retry-day = { $why }. Nova tentativa { $when }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Downloads

## The loading screen, while the first load waits for the server.

app-loading-slow = O servidor de e-mail está demorando para responder: uma caixa grande pode levar alguns minutos na primeira vez. O Nimbra continua tentando sozinho; você não precisa fazer nada.
app-loading-rate-limited = O serviço de e-mail pediu ao Nimbra para ir mais devagar por um momento. Ele continua tentando sozinho; você não precisa fazer nada.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit), under app-cooldown-title. { $account } is its
# address.
app-cooldown-card = Limite do serviço de e-mail atingido: { $account }
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Tentando de novo em { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Tentando de novo…
# The card's title, and the notification when that starts.
app-cooldown-title = Sincronização pausada
app-cooldown-body = { $account } atingiu o limite do seu serviço de e-mail. O Nimbra tenta de novo sozinho em { $time }.

## For screen readers: the main window's panes.

# The list of conversations beside the sidebar.
app-list-a11y = Conversas
app-file-window-failed = Não foi possível abrir a janela de arquivos: { $error }
