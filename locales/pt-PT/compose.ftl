# The composer: writing a new message, a reply or a draft.

# The composer's window title, and the pill before its buttons.
compose-new-message = Nova mensagem
compose-reply = Responder
compose-pill-draft = Rascunho

# Fields
compose-from = De
compose-from-tip = Enviar de outro endereço
compose-add-account = Adicionar conta
compose-to = Para
compose-cc = Cc
compose-bcc = Bcc
compose-subject = Assunto
compose-body-placeholder = Escreva a mensagem…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Cc Bcc
compose-add-cc-bcc = Adicionar Cc e Bcc
compose-hide-cc-bcc = Ocultar Cc e Bcc
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = Mostrar campos de endereço
compose-hide-addresses = Ocultar campos de endereço
compose-moving-attachments = A mover os anexos…

# The formatting toolbar (tooltips).
compose-format-bold = Negrito
compose-format-italic = Itálico
compose-format-underline = Sublinhado
compose-format-link = Ligação
compose-format-bullets = Lista com marcas
compose-format-numbers = Lista numerada
compose-format-quote = Citação
compose-format-clear = Limpar formatação

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Destacar
compose-dock = Por baixo da conversa
compose-open-window = Abrir numa janela própria
compose-close = Fechar
compose-back-into-window = Voltar à janela

# Attachments
compose-attach = Anexar
compose-attach-files = Anexar ficheiros
compose-preview-file = Pré-visualizar
compose-remove-file = Remover
compose-files-fold = Mostrar uma linha
compose-files-unfold = Mostrar todos os anexos
compose-no-folders = Não é possível anexar pastas. Comprima-as primeiro.
compose-too-large = Os anexos podem ter 25 MB no total.
compose-paste-picture-failed = Não foi possível colar a imagem.
compose-paste-file-failed = Não foi possível ler um ficheiro copiado.

# The bottom row: what is happening, and its buttons.
compose-status-sending = A enviar…
compose-status-saving = A guardar…
compose-status-saved = Guardado em Rascunhos
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = Guardado localmente
compose-status-sample = Modo de exemplo: nada é enviado.
# The account it would be sent from is signed out.
compose-status-signed-out = Inicie sessão novamente para enviar.
compose-status-drop = Largue ficheiros aqui para os anexar.
compose-discard-draft = Descartar rascunho
compose-send-later = Enviar mais tarde
compose-send-later-tip = Enviada a partir deste { -device } enquanto o Nimbra estiver aberto
compose-send = Enviar

# Asked when a composer with something written is closed.
compose-save-title = Guardar este rascunho?
compose-save-detail = Guarde-o em Rascunhos para terminar mais tarde, ou descarte o que escreveu.
compose-discard = Descartar
compose-cancel = Cancelar
compose-save-draft = Guardar rascunho

# Notices and errors
compose-draft-discarded = Rascunho descartado
compose-draft-saved = Rascunho guardado
compose-desk-busy = Termine primeiro a mensagem nessa janela e depois volte a colocar esta.
compose-not-connected = Essa conta ainda não está ligada. Tente novamente daqui a pouco.
compose-sample-mode-drafts = Modo de exemplo: os rascunhos não são guardados.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = O rascunho não foi guardado: { $error }
compose-not-deleted = O rascunho não foi eliminado: { $error }
compose-from-not-changed = O remetente não foi alterado: não foi possível ler os anexos ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = “{ $subject }” precisa de atenção: { $error }
compose-still-saving = Esse rascunho ainda está a ser guardado. Tente novamente daqui a pouco.
compose-draft-deleted-elsewhere = Este rascunho foi eliminado noutro dispositivo. Continue a escrever para o guardar como novo rascunho.
compose-draft-gone-on-send = Não enviada: este rascunho foi enviado ou eliminado noutro dispositivo. Envie novamente para o enviar como nova mensagem.
compose-sent-elsewhere = Esta mensagem já foi enviada noutro dispositivo. Continue a escrever para guardar as alterações como novo rascunho.
compose-forwarded-gone = A mensagem reencaminhada já não está no servidor, por isso os respetivos anexos foram removidos. Envie a sua mensagem sem eles ou reencaminhe novamente a mensagem a partir do local onde está agora.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Cole ou escreva o HTML da assinatura
compose-editor-signature-tip = Escolher uma assinatura
compose-editor-quote-remove = Remover citação
compose-editor-signature-add = Adicionar assinatura
compose-editor-signature-edited = Editada
compose-editor-quote-tip = Mostrar a mensagem citada
compose-editor-label = Mensagem
compose-editor-link-placeholder = Cole ou escreva uma ligação e prima Return
compose-smime-sign = Assinar com o seu certificado
compose-smime-signed = Assinado com o seu certificado
compose-smime-encrypt = Encriptar
compose-smime-encrypted = Encriptado para os destinatários
compose-smime-no-certificate = Esta mensagem pede para ser assinada ou encriptada, mas esta conta não tem certificado neste { -device }. Desative as duas opções ou importe o certificado nas Definições.
compose-smime-missing =
    { $count ->
        [one] Não é possível encriptar para { $addresses }: ainda não existe certificado para este endereço. Uma mensagem assinada enviada desse endereço traz um.
       *[other] Não é possível encriptar para { $addresses }: ainda não existem certificados para estes endereços. Uma mensagem assinada enviada de cada um traz um.
    }
compose-openpgp-sign = Assinar com a sua chave OpenPGP
compose-openpgp-signed = Assinado com a sua chave OpenPGP
compose-openpgp-attach-key = Anexar a minha chave pública
compose-openpgp-key-attached = A sua chave pública está anexada
compose-openpgp-key-not-attached = Não foi possível anexar a sua chave pública.
compose-openpgp-no-key = Esta mensagem pede para ser assinada ou encriptada, mas esta conta não tem chave OpenPGP neste { -device }. Desative as duas opções ou adicione uma chave nas Definições.
compose-openpgp-missing =
    { $count ->
        [one] Não é possível encriptar para { $addresses }: ainda não existe chave OpenPGP para este endereço.
       *[other] Não é possível encriptar para { $addresses }: ainda não existem chaves OpenPGP para estes endereços.
    }
compose-openpgp-find =
    { $count ->
        [one] Procurar chave
       *[other] Procurar chaves
    }
compose-openpgp-finding =
    { $count ->
        [one] A procurar a chave…
       *[other] A procurar as chaves…
    }
compose-openpgp-none-on-domain =
    { $count ->
        [one] O próprio domínio deste endereço não publica uma chave. Pode pesquisar em keys.openpgp.org, que fica então a saber de quem procurou a chave.
       *[other] Os próprios domínios destes endereços não publicam chaves. Pode pesquisar em keys.openpgp.org, que fica então a saber de quem procurou as chaves.
    }
compose-openpgp-none-on-server =
    { $count ->
        [one] keys.openpgp.org também não tem chave para este endereço. Peça à pessoa que lhe envie a chave, ou desative Encriptar.
       *[other] keys.openpgp.org também não tem chaves para estes endereços. Peça às pessoas que lhe enviem as chaves, ou desative Encriptar.
    }
compose-openpgp-search-server = Pesquisar em keys.openpgp.org
compose-openpgp-search-failed = A pesquisa não funcionou: { $error }
compose-openpgp-found = Chaves encontradas. Já pode enviar a mensagem encriptada.
compose-format-undo = Anular
compose-format-redo = Refazer
compose-format-font = Tipo de letra
compose-format-size = Tamanho
compose-format-strikethrough = Rasurado
compose-format-color = Cor do texto
compose-format-align = Alinhar
compose-format-outdent = Diminuir avanço
compose-format-indent = Aumentar avanço
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Largura fixa
compose-font-wide = Largo
compose-font-narrow = Estreito
compose-size-small = Pequeno
compose-size-normal = Normal
compose-size-large = Grande
compose-size-huge = Enorme
compose-color-background = Cor de fundo
compose-color-text = Cor do texto
compose-color-default = Cor predefinida
compose-align-left = Alinhar à esquerda
compose-align-center = Centrar
compose-align-right = Alinhar à direita
compose-editor-link-go = Ir para a ligação:
compose-editor-link-change = Alterar
compose-editor-link-remove = Remover
compose-image-small = Pequena
compose-image-fit = Melhor ajuste
compose-image-original = Tamanho original
compose-image-full = Largura total
compose-image-beside = Ao lado do texto
compose-image-inline = No texto
compose-image-alt = Texto alternativo
compose-image-alt-edit = Editar texto alternativo
compose-image-alt-placeholder = Descreva a imagem para quem não a consegue ver
compose-image-remove = Remover
compose-forgot-attachment = Escreveu “{ $word }”, mas nada está anexado. Queria anexar ficheiros?
compose-forgot-subject = Esta mensagem não tem assunto.
compose-add-subject = Adicionar um assunto
compose-send-anyway = Enviar mesmo assim
compose-attachment-words = anexo, anexos, anexado, anexada, em anexo, segue em anexo
compose-answer-reply = Responder
compose-answer-reply-all = Responder a todos
compose-answer-forward = Reencaminhar
compose-answer-tip = Responder, responder a todos ou reencaminhar

# Said only to screen readers: the message's text field, the formatting toolbar, the
# button that takes a recipient off ({ $address } is their address), the list of attached
# files, the list of address suggestions, and the signature's and the quoted message's
# parts of the editor.
compose-body-a11y = Mensagem
compose-toolbar-a11y = Formatação
compose-remove-recipient-a11y = Remover { $address }
compose-attachments-a11y = Anexos
compose-suggestions-a11y = Sugestões
compose-signature-a11y = Assinatura
compose-quoted-a11y = Mensagem citada
# Said to a screen reader as the address suggestions' highlighted one changes: the person's
# name and address (or the address alone), and its place in the list.
compose-suggestion-a11y = { $name }, { $address }, { $position } de { $count }
compose-suggestion-address-a11y = { $address }, { $position } de { $count }

compose-editor-quote-failed = Pré-visualização indisponível. A citação será enviada.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Modelos
compose-templates-search = Pesquisar modelos
compose-templates-none = Nenhum modelo guardado
compose-templates-none-yet = Ainda não há modelos. Crie um com “Novo modelo” em Definições › Escrita ou com “Guardar como modelo” ao escrever uma mensagem.
compose-templates-save = Guardar como modelo…
compose-templates-manage = Gerir modelos…
compose-templates-save-title = Guardar como modelo
compose-templates-save-detail = Guarda o assunto e a mensagem. Os destinatários, anexos, a sua assinatura e o texto citado não são incluídos.
compose-templates-name = Nome do modelo
# The name a template gets when none is typed.
compose-templates-untitled = Sem título
compose-templates-replace = Substituir
compose-templates-do-save = Guardar
compose-templates-replaces = Já existe um modelo com este nome. Substituir?
# Under the name field until a name already used is typed.
compose-templates-replace-how = Para substituir um modelo existente, introduza o nome dele.
compose-templates-saved = Guardado como modelo “{ $name }”
compose-templates-empty = Escreva algo na mensagem para a guardar como modelo.
compose-templates-too-large = Demasiado grande para um modelo. Retire uma imagem e tente novamente.
compose-templates-full = Pode ter até { $n } modelos. Elimine um em Definições › Escrita.
compose-templates-no-room = Não há mais espaço para modelos. Elimine um em Definições › Escrita.
compose-templates-taken = Outro modelo já tem este nome.
scam-reply-note = Esta mensagem foi enviada por { $name } <{ $address }>, mas as respostas vão para { $reply }, um endereço para o qual nunca escreveu.
scam-reply-warned = O e-mail a que está a responder pode ser uma burla. A sua resposta iria para { $reply }, um endereço para o qual nunca escreveu, não para { $address }.
scam-reply-instead = Responder antes a { $address }
