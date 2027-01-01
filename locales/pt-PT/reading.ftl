# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Concluído
reading-delete = Eliminar
reading-mark-done = Marcar como concluído
reading-snooze = Adiar
reading-star = Marcar com estrela
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = Lida
reading-word-unread = Não lida
reading-word-move = Mover
reading-remove-star = Remover estrela
reading-labels = Etiquetas
reading-tags = Marcadores
reading-move-to = Mover para
reading-move-to-trash = Mover para o lixo
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Descartar rascunho
reading-more-actions = Mais ações
reading-back-to-list = Voltar à lista
reading-toggle-list = Mostrar ou ocultar a lista de mensagens
reading-edit-draft = Editar rascunho
reading-edit-draft-tip = Abrir este rascunho no editor
reading-previous-thread = Conversa anterior
reading-next-thread = Conversa seguinte

# The bar that finds words in the open conversation.
reading-find-placeholder = Procurar nesta conversa
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } de { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } de { $total }+
reading-find-none = Sem correspondências
reading-find-previous = Correspondência anterior
reading-find-next = Correspondência seguinte
reading-find-close = Fechar
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = Mostrar correspondências no texto recolhido

## A message's header

reading-reply-to-message = Responder a esta mensagem
reading-reply-all-to-message = Responder a todos nesta mensagem
reading-forward-message = Reencaminhar esta mensagem
reading-text-size = Tamanho do texto
reading-message-actions = Mais ações para esta mensagem
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Até { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = para { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = para { $first }, { $second } e mais { $n }
reading-to-you = para si
reading-to-undisclosed = para destinatários não revelados
# The user, among a message's recipients ("to me, Ana").
reading-recipient-me = mim
# The sender, when it is one of the user's own addresses without a name.
reading-me = Eu

## The details card under a message's header

reading-field-from = De
reading-field-to = Para
reading-field-cc = Cc
reading-field-reply-to = Responder a
reading-field-date = Data
# The header as text, copied by "Copy all": one line each.
reading-copied-from = De: { $value }
reading-copied-to = Para: { $value }
reading-copied-cc = Cc: { $value }
reading-copied-reply-to = Responder a: { $value }
reading-copied-date = Data: { $value }
# A pill beside the user's own address.
reading-you = Eu
reading-copied = Copiado
reading-copy-all = Copiar tudo
reading-copy-address = Copiar endereço
reading-copy-date = Copiar data
reading-code = Código de verificação
reading-copy-code = Copiar código

## Attachments

reading-quick-look = Visualização rápida
reading-show-in-folder = Mostrar na pasta
reading-add-to-calendar = Adicionar ao calendário
reading-event-all-day = Todo o dia
reading-event-range = { $start } – { $end }
reading-event-cancelled = Cancelado
reading-event-join = Participar
reading-event-copy-phone = Copiar número
reading-saved = Guardado
reading-save-ask = Guardar…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Guardado em { $folder }
reading-save-to = Guardar em { $folder }
reading-save-all = Guardar todos
reading-save-picked = Guardar { $n }
reading-files-dragged = { $n ->
    [one] 1 ficheiro
   *[other] { $n } ficheiros
}
reading-save-all-to = Guardar todos em { $folder }
reading-drag-not-ready = { $name } ainda está a ser transferido. Arraste-o novamente daqui a pouco.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = FICHEIRO
reading-attachments-need-account = Os anexos precisam de uma conta ligada.
reading-preview-failed = Não foi possível pré-visualizar o ficheiro: { $error }
reading-save-failed = Não foi possível guardar o anexo: { $error }
reading-ask-save-failed = Não foi possível perguntar onde guardar: { $error }
reading-download-failed = Não foi possível obter o anexo: { $error }
reading-image-failed = Não foi possível obter a imagem: { $error }
reading-open-not-what-it-says = Este anexo não é o que o nome indica, por isso não foi aberto.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } não existe, por isso foi guardado em Transferências.

## The thread

reading-remove-label = Remover etiqueta
reading-remove-tag = Remover marcador
reading-in-trash-own-server = No lixo. O servidor de e-mail pode eliminá-la passado algum tempo.
reading-in-trash-gmail = No lixo. O Gmail elimina-a definitivamente ao fim de 30 dias.
reading-restore = Restaurar
reading-in-spam = Esta mensagem está no Spam. Cuidado com as ligações e os anexos.
reading-not-spam = Não é spam
reading-unsubscribe = Cancelar subscrição
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Abre { $host } no navegador para cancelar a subscrição
reading-unsubscribe-opens-page = Abre a página da lista no navegador para cancelar a subscrição
reading-unsubscribe-prepares = Prepara um e-mail de cancelamento para enviar
reading-unsubscribe-invalid = O endereço de cancelamento desta lista não é válido.
reading-unsubscribe-busy = Termine ou feche o que está a escrever e clique novamente em Cancelar subscrição.
reading-unsubscribe-asks = Pede a { $host } que cancele a sua subscrição, sem abrir a página
reading-unsubscribed = Subscrição cancelada
reading-unsubscribe-sent = O cancelamento da subscrição foi pedido a { $host }.
reading-unsubscribe-refused = { $host } não aceitou o pedido. Clique novamente em Cancelar subscrição para abrir a página.
reading-expand-all = Expandir tudo
reading-collapse-all = Recolher tudo
# The button on a reply's quoted history.
reading-quoted-show = Mostrar conteúdo recortado
reading-quoted-hide = Ocultar conteúdo expandido
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } mensagem fora do Lixo
       *[other] { $n } mensagens fora do Lixo
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } mensagem fora do Spam
       *[other] { $n } mensagens fora do Spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } mensagem eliminada
       *[other] { $n } mensagens eliminadas
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } mensagem no Spam
       *[other] { $n } mensagens no Spam
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } mensagem no Lixo ou no Spam
       *[other] { $n } mensagens no Lixo ou no Spam
    }
reading-aside-show = Mostrar
reading-message-deleted = Eliminada
reading-message-in-spam = No spam
reading-message-draft = Rascunho
reading-aside-hide = Ocultar
# The line standing for the folded middle of a long conversation.
reading-hidden-messages =
    { $n ->
        [one] { $n } mensagem oculta
       *[other] { $n } mensagens ocultas
    }
# { $names } is who sent the hidden messages (reading-senders-*).
reading-hidden-from = de { $names }
reading-senders-two = { $a } e { $b }
reading-senders-three = { $a }, { $b } e { $c }
# The first two senders' names, and how many others.
reading-senders-more =
    { $n ->
        [one] { $a }, { $b } e mais { $n }
       *[other] { $a }, { $b } e mais { $n }
    }

## A message's body

reading-long-message = Esta mensagem é longa, por isso o resto não é mostrado.
reading-show-whole-message = Mostrar a mensagem completa
reading-images-hidden = As imagens remotas estão ocultas para proteger a sua privacidade.
reading-load-images = Carregar imagens
reading-images-off = As imagens estão ocultas na vista de leitura.
reading-show-images = Mostrar imagens
reading-images-shown = As imagens estão visíveis na vista de leitura.
reading-hide-images = Ocultar imagens
reading-images-always-from = Sempre de { $sender }
reading-images-unverified = O Nimbra não conseguiu verificar este remetente.
reading-images-failed = Este e-mail não passou na verificação do remetente, por isso as imagens não serão carregadas automaticamente.
# An image that is not shown, with its description.
reading-image-alt = Imagem: { $alt }
reading-no-content = Sem conteúdo
reading-load-failed = Não foi possível carregar esta mensagem.
reading-message-gone = Esta mensagem já não está no servidor.
reading-show-failed = Não foi possível mostrar esta mensagem.
reading-try-again = Tentar novamente
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Resumo
reading-brief-from =
    { $n ->
        [one] de { $n } mensagem
       *[other] de { $n } mensagens
    }

## Notices

reading-no-html = Esta mensagem não tem versão HTML para mostrar.
reading-original-unavailable = A vista original não está disponível neste sistema.
reading-still-loading = A mensagem ainda está a carregar. Tente novamente daqui a pouco.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Impresso a partir do Nimbra em { $date }
# The top of a printed page: what is printed.
reading-print-conversation =
    { $n ->
        [one] Conversa · { $n } mensagem
       *[other] Conversa · { $n } mensagens
    }
# One message of a thread: its place, oldest first, of how many.
reading-print-message-of = Mensagem { $place } de { $n }
reading-print-message = Mensagem
reading-print-no-subject = (sem assunto)
# Who a printed message went to; { $names } is a list of names.
reading-print-to = para { $names }
reading-print-cc = cc { $names }
reading-print-opened-pdf = Este ambiente de trabalho não tem diálogo de impressão, por isso abriu como PDF. Imprima a partir daí.
reading-print-failed = Não foi possível preparar as páginas para impressão. Tente novamente daqui a pouco.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Esta mensagem é demasiado grande para ser mostrada aqui.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Assinado
reading-smime-signed-encrypted = Assinado e encriptado
reading-smime-unverified = Assinatura não verificada
reading-smime-mismatch = Signatário não corresponde
reading-smime-invalid = Assinatura inválida
reading-smime-encrypted = Encriptado
reading-smime-locked = Impossível desencriptar
reading-smime-trusted-detail = A assinatura é válida e o respetivo certificado é fidedigno. A mensagem não foi alterada desde que foi assinada.
reading-smime-unverified-detail = A assinatura é válida, mas o certificado provém de uma autoridade em que este { -device } não confia.
reading-smime-mismatch-detail = A assinatura é válida, mas o certificado é de um endereço que não é o do remetente.
reading-smime-invalid-detail = A mensagem foi alterada depois de ser assinada, ou a assinatura está danificada.
reading-smime-encrypted-detail = Esta mensagem foi encriptada para si e desencriptada neste { -device }.
reading-smime-locked-detail = Esta mensagem está encriptada para um certificado que não está neste { -device }. Importe-o nas Definições para a ler.
reading-openpgp-unverified = Assinado, chave não verificada
reading-openpgp-trusted-detail = A assinatura é válida e verificou esta chave OpenPGP. A mensagem não foi alterada desde que foi assinada.
reading-openpgp-unverified-detail = A assinatura é válida. Para ter a certeza de que a chave é do remetente, compare a impressão digital com ele e depois marque-a como verificada nas Definições.
reading-openpgp-mismatch-detail = A assinatura é válida, mas a chave OpenPGP é de um endereço que não é o do remetente.
reading-openpgp-locked-detail = Esta mensagem está encriptada com OpenPGP. Adicione a sua chave OpenPGP nas Definições para a ler.
reading-openpgp-changed = A chave OpenPGP de { $address } mudou. Antes de confiar nela, confirme com a pessoa que a nova impressão digital é dela.
reading-openpgp-changed-before = Antes: { $fingerprint }
reading-openpgp-changed-now = Agora: { $fingerprint }
reading-openpgp-attached-key = Esta mensagem tem uma chave OpenPGP anexada. Adicione-a para escrever ao respetivo dono de forma encriptada.
reading-openpgp-add-key = Adicionar chave
reading-openpgp-key-added = Chave OpenPGP de { $address } adicionada.
reading-openpgp-key-not-added = Não foi possível adicionar essa chave.

reading-view-eml = Ver código-fonte
reading-source-title = Código-fonte da mensagem
reading-source-tab-full = Mensagem completa
reading-source-tab-headers = Cabeçalhos
reading-source-copy-eml = Copiar código-fonte
reading-source-copy-headers = Copiar cabeçalhos
reading-source-save-eml = Guardar código-fonte
reading-source-loading = A carregar código-fonte…
reading-source-unavailable = O código-fonte não está disponível para esta mensagem.
reading-source-failed = Não foi possível carregar o código-fonte: { $error }
reading-source-truncated = A mostrar os primeiros 256 KB para manter a visualização fluida. Use Copiar código-fonte ou Guardar código-fonte para a mensagem completa.
reading-source-too-large = Esta mensagem tem mais de 10 MB, por isso não foi copiada para a área de transferência. Use Guardar código-fonte.
reading-source-copied = Código-fonte copiado
reading-source-saved = Guardado: { $name }
notes-add = Adicionar nota
notes-edit = Editar nota
notes-placeholder = Escreva uma nota para si…
notes-save = Guardar nota
notes-delete = Eliminar nota
notes-deleted = Nota eliminada


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = Responder mais tarde
reply-later-remove = Remover de Responder mais tarde
reply-later-added = { $n ->
    [one] Adicionada a Responder mais tarde
   *[other] { $n } adicionadas a Responder mais tarde
}
reply-later-removed = { $n ->
    [one] Removida de Responder mais tarde
   *[other] { $n } removidas de Responder mais tarde
}
# Over the pile's list.
reply-later-count = { $n ->
    [one] 1 por responder
   *[other] { $n } por responder
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = Responder seguidas
reply-later-skip = Saltar
reply-later-stop = Parar
reply-later-all-answered = Tudo respondido
reply-later-empty-title = Nada por responder
reply-later-empty-line = As conversas que puser em Responder mais tarde ficam à espera aqui.

## For screen readers (VoiceOver, Narrator, Orca)

reading-message-a11y = Mensagem de { $sender }, { $when }
reading-message-draft-a11y = Rascunho de { $sender }, { $when }
reading-attachments-a11y = Anexos
reading-more-files = +{ $n } mais
reading-more-files-a11y =
    { $n ->
        [one] Mostrar mais { $n } anexo
       *[other] Mostrar mais { $n } anexos
    }
reading-labels-a11y = Etiquetas

reading-also-in = Também em { $accounts }

screener-ask = { $name } está a escrever-lhe pela primeira vez. Aceitar os e-mails?
screener-yes = Aceitar
screener-no = Bloquear
screener-yes-tip = Aceitar: os e-mails vão para a sua caixa de entrada a partir de agora
screener-no-tip = Bloquear: os e-mails vão para Bloqueados a partir de agora
screener-let-in = { $name } já pode escrever-lhe
screener-offline = Está offline. Bloquear um remetente precisa de ligação.
screener-not-saved = Não foi possível alterar esta definição.
scam-careful = Cuidado com este e-mail.
scam-title = Esta mensagem pode ser uma burla
scam-title-company = Isto pode não ser de { $company }
scam-look-alike = A mensagem veio de { $domain }, que se parece com { $like }, mas é outro site.
scam-name-in-domain = A mensagem veio de { $domain }, que usa o nome de { $like }, mas é outro site.
scam-other-ending = A mensagem veio de { $domain }, não de { $like }.
scam-claims-company = O nome do remetente é “{ $name }”, mas a mensagem veio de { $domain }.
scam-personal-mailbox = O nome do remetente é “{ $name }”, mas a mensagem veio de uma caixa de correio pessoal, { $address }.
scam-unreadable-sender = O nome do remetente é “{ $name }”, mas não é possível ler o endereço.
scam-hosted-page = Uma ligação leva a { $opens }, um serviço onde qualquer pessoa pode criar uma página.
scam-link-mismatch = Uma ligação mostra { $shown }, mas abre { $opens }.
scam-link-look-alike = Uma ligação mostra { $shown }, mas abre { $opens }, que só parece ser o mesmo site.
scam-opens-look-alike = Uma ligação abre { $opens }, feito para se parecer com { $like }.
scam-number-link = Uma ligação abre um endereço só de números, { $opens }.
scam-known-name = { $name } costuma escrever de { $usual }, não de { $address }.
scam-failed-checks = A mensagem diz ser de { $domain }, mas não passou nas verificações que o provariam.
scam-address-in-name = O nome do remetente mostra um endereço de e-mail que não é o seu: { $name }.
scam-risky-file = O ficheiro { $name } pode danificar o seu computador.
scam-replies-elsewhere = As respostas vão para outro endereço, { $address }.
scam-first-from-domain = Não costuma receber e-mails de { $domain }.
scam-nameless = A mensagem veio de { $domain }, mas as ligações levam a { $opens }, e o texto não menciona nenhum dos dois.
scam-hidden-text = A mensagem esconde muito texto, um truque para passar pelos filtros de spam.
scam-impossible-address = O endereço do remetente, { $address }, não pode ser real.
scam-odd-letters = Há letras invisíveis ou parecidas com outras escondidas em “{ $text }”.
scam-your-name = O nome do remetente é igual ao da sua conta, { $name }, mas a mensagem veio de outro lugar.
scam-mailbox-notice = A mensagem é sobre a sua caixa de correio, mas nada mostra que o seu fornecedor de e-mail a enviou.
scam-greets-by-address = A mensagem trata-o pelo endereço de e-mail, não pelo nome.
scam-only-picture = A mensagem é só uma imagem, e nada prova quem a enviou.
scam-to-spam = Mover para o Spam
scam-trust = Confiar neste remetente
scam-link-title = Esta ligação leva a outro lugar
scam-link-detail = O texto diz { $shown }, mas a ligação abre { $opens }.
scam-link-stay = Não abrir
scam-link-open = Abrir mesmo assim

# A person's card, under the sender's name: the last conversations and files with them.
# Opens it, from the message's ⋯ menu or the name; $name is the person's.
reading-person-menu = Histórico com { $name }
# Beside "Conversations" and beside "Files", each listing the last three.
reading-person-show-all = Mostrar tudo
reading-person-none = Nenhuma outra conversa
reading-person-about = Sobre o remetente
reading-person-count =
    { $n ->
        [one] { $n } outra conversa
       *[other] { $n } outras conversas
    }
reading-person-count-over = Mais de { $n } outras conversas
reading-person-show-in = Mostrar sempre em
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }: { $text }
