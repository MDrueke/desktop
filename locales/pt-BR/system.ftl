# Updates: what Settings and the update's card say while checking or installing, and after.
system-update-not-here = Esta versão não se atualiza sozinha.
system-update-not-here-notice = Esta versão não se atualiza sozinha. Baixe o Nimbra em nimbra.me para receber atualizações.
system-update-checking = Buscando atualizações…
# Linux: while the system installs the newer version.
system-update-installing = Atualizando…
# $version is the new version's number, as "1.4.0".
system-update-ready = O Nimbra { $version } está pronto.
system-update-available = O Nimbra { $version } está disponível.
system-update-current = O Nimbra está atualizado.
system-update-check-failed = Não foi possível buscar atualizações.
# $error is one of the system-update-error messages below, or the system's own words.
system-update-check-failed-notice = Não foi possível buscar atualizações: { $error }.
system-update-install-failed = Não foi possível atualizar.
system-update-install-failed-notice = Não foi possível atualizar o Nimbra: { $error }.
# The update's card.
system-update-card-checking = Buscando atualizações…
system-update-card-current = Já está atualizado
system-update-card-ready = O Nimbra { $version } está pronto. Reinicie para atualizar.

# Why an update could not be checked or installed, after "Couldn’t check for updates: ".
system-update-error-bad-version = a versão da atualização não é válida
system-update-error-not-ours = a atualização não vem das versões do Nimbra
system-update-error-no-checksum = a atualização não tem um checksum válido
system-update-error-not-here = esta versão não se atualiza sozinha
system-update-error-not-bundle = não está sendo executado a partir do Nimbra.app
system-update-error-asking = ao pedir a versão mais recente
system-update-error-reading = ao ler a versão mais recente
system-update-error-no-folder = nenhuma pasta
system-update-error-folder = o Nimbra não consegue se atualizar em { $folder }
system-update-error-no-home = nenhuma pasta pessoal
system-update-error-making-folder = ao criar a pasta da atualização
system-update-error-too-large = a atualização é grande demais
system-update-error-damaged = a atualização está danificada (checksum não confere)
system-update-error-not-signed = a atualização não foi assinada pelo Nimbra
system-update-error-not-notarized = a atualização não foi notarizada
system-update-error-wrong-version = a atualização não é a versão { $version }
system-update-error-quarantine = ao tirar a atualização da quarentena
system-update-error-system-installs = este sistema instala as atualizações sozinho
system-update-error-downloading = ao baixar a atualização
system-update-error-saving = ao salvar a atualização
system-update-error-not-deb = só o Nimbra do .deb pode instalar atualizações
system-update-error-reaching-system = ao contatar o sistema
system-update-error-not-in-source = o Nimbra { $version } ainda não está na fonte de pacotes. Tente de novo em alguns minutos
system-update-error-not-installed = o sistema não instalou o Nimbra { $version }
system-update-error-no-packagekit = o PackageKit não está disponível ({ $error }). Atualize o Nimbra pelo Atualizador de Programas
system-update-error-asking-packagekit = ao consultar o PackageKit
system-update-error-listening-packagekit = ao escutar o PackageKit
system-update-error-asking-packagekit-to = ao pedir ao PackageKit para { $method }
system-update-error-reading-packagekit = ao ler o PackageKit
system-update-error-unfinished = o sistema não terminou a atualização
system-update-error-packagekit-stopped = o PackageKit parou antes de a atualização terminar
system-update-error-reaching-packagekit = ao contatar o PackageKit

# A mailto: link opened from another app.
system-mailto-invalid = Este link de e-mail não é válido.
system-mailto-busy = Termine ou feche a mensagem que você está escrevendo e abra o link de novo.
system-link-not-found = O Nimbra não encontrou esse e-mail nas suas contas.
system-link-not-understood = O Nimbra não consegue abrir esse link.
system-eml-unreadable = O Nimbra não consegue abrir { $name }: não é um e-mail que o Nimbra consiga ler.
system-eml-too-big = { $name } é grande demais para abrir como e-mail.

# The buttons of a new mail's notification, and what is said when one could not be done.
system-notification-open = Abrir
system-notification-archive = Arquivar
system-notification-mark-read = Marcar como Lida
system-notification-trash = Apagar
system-notification-mark-read-failed = Não foi possível marcar a mensagem como lida.
system-notification-archive-failed = Não foi possível arquivar a mensagem.
system-notification-trash-failed = Não foi possível apagar a mensagem.
system-notification-code-copied = Código de verificação copiado
system-notification-code-failed = Não foi possível copiar o código.

# Quitting when the unsent mail cannot be saved, because the key it is locked with cannot be read.
system-quit-would-lose =
    { $os ->
        [macos] O Nimbra não consegue guardar seus e-mails não enviados: não consegue ler a chave dele nas Chaves. Saia de novo para sair e perdê-los.
        [windows] O Nimbra não consegue guardar seus e-mails não enviados: não consegue ler a chave dele no Gerenciador de Credenciais. Saia de novo para sair e perdê-los.
       *[linux] O Nimbra não consegue guardar seus e-mails não enviados: não consegue ler a chave dele no chaveiro. Saia de novo para sair e perdê-los.
    }

# Settings › General › Open at login: why it could not be turned on or off.
system-login-item-needs-app = Abrir ao iniciar sessão funciona a partir do Nimbra.app.
system-login-item-needs-macos-13 = Abrir ao iniciar sessão exige o macOS 13 ou posterior.
system-login-item-unavailable = Abrir ao iniciar sessão não está disponível.
system-login-item-refused-macos = O macOS não permitiu que o Nimbra abrisse ao iniciar sessão. Veja em Ajustes do Sistema › Geral › Itens de Início.
system-login-item-off-failed = Não foi possível desativar a abertura ao iniciar sessão.
system-login-item-macos-only = Abrir ao iniciar sessão por enquanto só está disponível no macOS.
# Linux.
system-login-item-no-settings-folder = Não foi possível encontrar sua pasta de configurações.
system-login-item-no-program = Não foi possível encontrar o arquivo do programa do Nimbra.
system-login-item-save-failed = Não foi possível salvar o item de início de sessão.

# Linux: making Nimbra the app for email links.
system-mail-app-not-installed = O Nimbra não está instalado para este ambiente de trabalho.
system-mail-app-failed = Não foi possível tornar o Nimbra o app de e-mail padrão.

# Windows: what the taskbar button's badge says to a screen reader; macOS: the menu bar icon's tooltip, under Nimbra. $n is the unread count.
system-taskbar-unread = { $n } não lidas

# Nimbra › About Nimbra: the paragraph under the version, and the links after it.
system-about-credits = © 2026 Luan Gjokaj. O Nimbra é software livre sob a GNU General Public License v3.0 ou posterior, SEM NENHUMA GARANTIA. O código-fonte está no link abaixo. Ele é feito com o GPUI e outras bibliotecas de código aberto, cada uma sob sua própria licença.
system-about-source-code = Código-fonte
system-about-license = Licença
system-about-changelog = Novidades

# A mailbox that took more than a minute to load.
system-checking-too-slow = O servidor de e-mail demorou demais para responder. Recarregue para tentar de novo.

## The tray icon's menu (Windows, Linux) and the menu bar icon's (macOS).
tray-open = Abrir o Nimbra
tray-check = Verificar E-mails
tray-quit = Encerrar Nimbra
tray-still-running = O Nimbra continua rodando
tray-still-running-detail = Ele verifica e-mails e avisa você. Abra o Nimbra de novo para trazer a janela de volta ou pressione { -mod }Q nela para encerrar.
