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
compose-bcc = Cco
compose-subject = Assunto
compose-body-placeholder = Escreva sua mensagem…
# The button that shows the Cc and Bcc fields.
compose-cc-bcc = Cc Cco
compose-add-cc-bcc = Adicionar Cc e Cco
compose-hide-cc-bcc = Ocultar Cc e Cco
# The arrow that opens or folds a reply's From, To, Cc and Bcc.
compose-show-addresses = Mostrar campos de endereço
compose-hide-addresses = Ocultar campos de endereço
compose-moving-attachments = Movendo os anexos…

# The formatting toolbar (tooltips).
compose-format-bold = Negrito
compose-format-italic = Itálico
compose-format-underline = Sublinhado
compose-format-link = Link
compose-format-bullets = Lista com marcadores
compose-format-numbers = Lista numerada
compose-format-quote = Citação
compose-format-clear = Limpar formatação

# The card's buttons (tooltips).
# A reply under its conversation: out from under it, or back under it.
compose-pop-out = Destacar
compose-dock = Sob a conversa
compose-open-window = Abrir em uma janela própria
compose-close = Fechar
compose-back-into-window = Voltar para a janela

# Attachments
compose-attach = Anexar
compose-attach-files = Anexar arquivos
compose-preview-file = Visualizar
compose-remove-file = Remover
compose-files-fold = Mostrar uma linha
compose-files-unfold = Mostrar todos os anexos
compose-no-folders = Não é possível anexar pastas. Compacte-as antes.
compose-too-large = Os anexos podem ter até 25 MB no total.
compose-paste-picture-failed = Não foi possível colar a imagem.
compose-paste-file-failed = Não foi possível ler um arquivo copiado.

# The bottom row: what is happening, and its buttons.
compose-status-sending = Enviando…
compose-status-saving = Salvando…
compose-status-saved = Salvo em Rascunhos
# The draft could not reach its server (offline, or no answer): kept on this computer for now.
compose-status-saved-locally = Salvo localmente
compose-status-sample = Modo de amostra: nada é enviado.
# The account it would be sent from is signed out.
compose-status-signed-out = Entre de novo para enviar.
compose-status-drop = Solte arquivos aqui para anexá-los.
compose-discard-draft = Descartar rascunho
compose-send-later = Enviar mais tarde
compose-send-later-tip = Enviado deste { -device } enquanto o Nimbra estiver aberto
compose-send = Enviar

# Asked when a composer with something written is closed.
compose-save-title = Salvar este rascunho?
compose-save-detail = Guarde-o em Rascunhos para terminar depois ou descarte o que você escreveu.
compose-discard = Descartar
compose-cancel = Cancelar
compose-save-draft = Salvar rascunho

# Notices and errors
compose-draft-discarded = Rascunho descartado
compose-draft-saved = Rascunho salvo
compose-desk-busy = Termine antes a mensagem naquela janela e depois coloque esta de volta.
compose-not-connected = Essa conta ainda não está conectada. Tente de novo daqui a pouco.
compose-sample-mode-drafts = Modo de amostra: os rascunhos não são salvos.
# { $error } is the server's or the system's own explanation, in English.
compose-not-saved = O rascunho não foi salvo: { $error }
compose-not-deleted = O rascunho não foi excluído: { $error }
compose-from-not-changed = O remetente não foi alterado: não foi possível ler os anexos ({ $error }).
# { $subject } is the message's subject, shortened; { $error } what went wrong with it.
compose-needs-attention = “{ $subject }” precisa de atenção: { $error }
compose-still-saving = Esse rascunho ainda está sendo salvo. Tente de novo daqui a pouco.
compose-draft-deleted-elsewhere = Este rascunho foi excluído em outro dispositivo. Continue escrevendo para salvá-lo como um novo rascunho.
compose-draft-gone-on-send = Não enviado: este rascunho foi enviado ou excluído em outro dispositivo. Envie de novo para mandá-lo como uma nova mensagem.
compose-sent-elsewhere = Esta mensagem já foi enviada de outro dispositivo. Continue escrevendo para salvar suas alterações como um novo rascunho.
compose-forwarded-gone = A mensagem encaminhada não está mais no servidor, então os anexos dela foram removidos. Envie sua mensagem sem eles ou encaminhe a mensagem de novo a partir de onde ela está agora.

# The editor (a web page inside the composer).
compose-editor-source-placeholder = Cole ou escreva o HTML da assinatura
compose-editor-signature-tip = Escolher uma assinatura
compose-editor-quote-remove = Remover citação
compose-editor-signature-add = Adicionar assinatura
compose-editor-signature-edited = Editada
compose-editor-quote-tip = Mostrar a mensagem citada
compose-editor-label = Mensagem
compose-editor-link-placeholder = Cole ou digite um link e pressione Return
compose-smime-sign = Assinar com seu certificado
compose-smime-signed = Assinado com seu certificado
compose-smime-encrypt = Criptografar
compose-smime-encrypted = Criptografado para os destinatários
compose-smime-no-certificate = Esta mensagem pede para ser assinada ou criptografada, mas esta conta não tem certificado neste { -device }. Desative as duas opções ou importe o certificado em Ajustes.
compose-smime-missing =
    { $count ->
        [one] Não é possível criptografar para { $addresses }: ainda não há certificado para este endereço. Uma mensagem assinada vinda dele traz um.
       *[other] Não é possível criptografar para { $addresses }: ainda não há certificados para estes endereços. Uma mensagem assinada vinda de cada um traz um.
    }
compose-openpgp-sign = Assinar com sua chave OpenPGP
compose-openpgp-signed = Assinado com sua chave OpenPGP
compose-openpgp-attach-key = Anexar minha chave pública
compose-openpgp-key-attached = Sua chave pública está anexada
compose-openpgp-key-not-attached = Não foi possível anexar sua chave pública.
compose-openpgp-no-key = Esta mensagem pede para ser assinada ou criptografada, mas esta conta não tem chave OpenPGP neste { -device }. Desative as duas opções ou adicione uma chave em Ajustes.
compose-openpgp-missing =
    { $count ->
        [one] Não é possível criptografar para { $addresses }: ainda não há chave OpenPGP para este endereço.
       *[other] Não é possível criptografar para { $addresses }: ainda não há chaves OpenPGP para estes endereços.
    }
compose-openpgp-find =
    { $count ->
        [one] Buscar chave
       *[other] Buscar chaves
    }
compose-openpgp-finding =
    { $count ->
        [one] Buscando a chave…
       *[other] Buscando as chaves…
    }
compose-openpgp-none-on-domain =
    { $count ->
        [one] O próprio domínio deste endereço não publica uma chave. Você pode buscar no keys.openpgp.org, que então fica sabendo de quem é a chave que você procurou.
       *[other] Os próprios domínios destes endereços não publicam chaves. Você pode buscar no keys.openpgp.org, que então fica sabendo de quem são as chaves que você procurou.
    }
compose-openpgp-none-on-server =
    { $count ->
        [one] O keys.openpgp.org também não tem chave para este endereço. Peça que a pessoa envie a chave dela para você, ou desative Criptografar.
       *[other] O keys.openpgp.org também não tem chaves para estes endereços. Peça que as pessoas enviem as chaves delas para você, ou desative Criptografar.
    }
compose-openpgp-search-server = Buscar no keys.openpgp.org
compose-openpgp-search-failed = A busca não funcionou: { $error }
compose-openpgp-found = Chaves encontradas. Agora você pode enviar a mensagem criptografada.
compose-format-undo = Desfazer
compose-format-redo = Refazer
compose-format-font = Fonte
compose-format-size = Tamanho
compose-format-strikethrough = Tachado
compose-format-color = Cor do texto
compose-format-align = Alinhar
compose-format-outdent = Diminuir recuo
compose-format-indent = Aumentar recuo
compose-font-sans = Sans Serif
compose-font-serif = Serif
compose-font-fixed = Largura fixa
compose-font-wide = Larga
compose-font-narrow = Estreita
compose-size-small = Pequeno
compose-size-normal = Normal
compose-size-large = Grande
compose-size-huge = Enorme
compose-color-background = Cor de fundo
compose-color-text = Cor do texto
compose-color-default = Cor padrão
compose-align-left = Alinhar à esquerda
compose-align-center = Centralizar
compose-align-right = Alinhar à direita
compose-editor-link-go = Ir para o link:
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
compose-image-alt-placeholder = Descreva a imagem para quem não pode vê-la
compose-image-remove = Remover
compose-forgot-attachment = Você escreveu “{ $word }”, mas nada está anexado. Queria anexar arquivos?
compose-forgot-subject = Esta mensagem não tem assunto.
compose-add-subject = Adicionar um assunto
compose-send-anyway = Enviar mesmo assim
compose-attachment-words = anexo, anexos, anexado, anexada, em anexo, segue anexo
compose-answer-reply = Responder
compose-answer-reply-all = Responder a todos
compose-answer-forward = Encaminhar
compose-answer-tip = Responder, responder a todos ou encaminhar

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

compose-editor-quote-failed = Prévia indisponível. A citação será enviada.

## Templates: saved messages to start from (the button beside Attach files)

compose-templates = Modelos
compose-templates-search = Buscar modelos
compose-templates-none = Nenhum modelo salvo
compose-templates-none-yet = Nenhum modelo ainda. Crie um com “Novo modelo” em Ajustes › Escrita ou com “Salvar como modelo” ao escrever uma mensagem.
compose-templates-save = Salvar como modelo…
compose-templates-manage = Gerenciar modelos…
compose-templates-save-title = Salvar como modelo
compose-templates-save-detail = Salva o assunto e a mensagem. Destinatários, anexos, sua assinatura e o texto citado não são incluídos.
compose-templates-name = Nome do modelo
# The name a template gets when none is typed.
compose-templates-untitled = Sem título
compose-templates-replace = Substituir
compose-templates-do-save = Salvar
compose-templates-replaces = Já existe um modelo com este nome. Substituir?
# Under the name field until a name already used is typed.
compose-templates-replace-how = Para substituir um modelo existente, digite o nome dele.
compose-templates-saved = Salvo como modelo “{ $name }”
compose-templates-empty = Escreva algo na mensagem para salvá-la como modelo.
compose-templates-too-large = Grande demais para um modelo. Remova uma imagem e tente de novo.
compose-templates-full = Você pode ter até { $n } modelos. Exclua um em Ajustes › Escrita.
compose-templates-no-room = Não há mais espaço para modelos. Exclua um em Ajustes › Escrita.
compose-templates-taken = Outro modelo já tem este nome.
scam-reply-note = Esta mensagem foi enviada por { $name } <{ $address }>, mas as respostas vão para { $reply }, um endereço para o qual você nunca escreveu.
scam-reply-warned = O e-mail que você está respondendo pode ser um golpe. Sua resposta iria para { $reply }, um endereço para o qual você nunca escreveu, não para { $address }.
scam-reply-instead = Responder a { $address }
