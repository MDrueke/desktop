# Reading an email: the thread view, its toolbar and headers, attachments, the message
# window and printing.

## The reading toolbar (tooltips and button words)

reading-done = Concluir
reading-delete = Excluir
reading-mark-done = Concluir
reading-snooze = Adiar
reading-star = Marcar com estrela
# Words on the toolbar's buttons (Settings › Appearance): as short as they can be.
reading-word-read = Lida
reading-word-unread = Não lida
reading-word-move = Mover
reading-remove-star = Remover estrela
reading-labels = Marcadores
reading-tags = Etiquetas
reading-move-to = Mover para
reading-move-to-trash = Mover para a Lixeira
# In Drafts, the trash button deletes the draft.
reading-discard-draft = Descartar rascunho
reading-more-actions = Mais ações
reading-back-to-list = Voltar à lista
reading-toggle-list = Mostrar ou ocultar a lista de mensagens
reading-edit-draft = Editar rascunho
reading-edit-draft-tip = Abrir este rascunho no editor
reading-previous-thread = Conversa anterior
reading-next-thread = Próxima conversa

# The bar that finds words in the open conversation.
reading-find-placeholder = Buscar nesta conversa
# Which of the ones found is lit, and how many there are.
reading-find-count = { $at } de { $total }
# The same, when there are more than are counted.
reading-find-count-more = { $at } de { $total }+
reading-find-none = Nenhuma correspondência
reading-find-previous = Correspondência anterior
reading-find-next = Próxima correspondência
reading-find-close = Fechar
# A button: folded messages or hidden quoted text have the words too, and it opens them.
reading-find-unfold = Mostrar correspondências no texto recolhido

## A message's header

reading-reply-to-message = Responder a esta mensagem
reading-reply-all-to-message = Responder a todos nesta mensagem
reading-forward-message = Encaminhar esta mensagem
reading-text-size = Tamanho do texto
reading-message-actions = Mais ações para esta mensagem
# A snoozed thread's chip; { $when } is a date and time.
reading-snoozed-until = Até { $when }
# Who a message went to, under the sender. { $names } is a list of names, joined by commas.
reading-to = para { $names }
# Four or more recipients: the first two by name, and how many more.
reading-to-more = para { $first }, { $second } e mais { $n }
reading-to-you = para você
reading-to-undisclosed = para destinatários ocultos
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
reading-you = Você
reading-copied = Copiado
reading-copy-all = Copiar tudo
reading-copy-address = Copiar endereço
reading-copy-date = Copiar data
reading-code = Código de verificação
reading-copy-code = Copiar código

## Attachments

reading-quick-look = Visualização Rápida
reading-show-in-folder = Mostrar na pasta
reading-add-to-calendar = Adicionar ao calendário
reading-event-all-day = Dia inteiro
reading-event-range = { $start } – { $end }
reading-event-cancelled = Cancelado
reading-event-join = Participar
reading-event-copy-phone = Copiar número
reading-saved = Salvo
reading-save-ask = Salvar…
# { $folder } is a folder's name, such as Downloads.
reading-saved-to = Salvo em { $folder }
reading-save-to = Salvar em { $folder }
reading-save-all = Salvar todos
reading-save-picked = Salvar { $n }
reading-files-dragged = { $n ->
    [one] 1 arquivo
   *[other] { $n } arquivos
}
reading-save-all-to = Salvar todos em { $folder }
reading-drag-not-ready = { $name } ainda está sendo baixado. Arraste-o de novo daqui a pouco.
# An attachment's kind when its name has no extension.
reading-attachment-kind-file = ARQUIVO
reading-attachments-need-account = Os anexos precisam de uma conta conectada.
reading-preview-failed = Não foi possível pré-visualizar o arquivo: { $error }
reading-save-failed = Não foi possível salvar o anexo: { $error }
reading-ask-save-failed = Não foi possível perguntar onde salvar: { $error }
reading-download-failed = Não foi possível obter o anexo: { $error }
reading-image-failed = Não foi possível obter a imagem: { $error }
reading-open-not-what-it-says = Este anexo não é o que o nome diz, por isso não foi aberto.
# { $folder } is the folder chosen in Settings, which is missing.
reading-saved-to-downloads = { $folder } não existe, então foi salvo em Downloads.

## The thread

reading-remove-label = Remover marcador
reading-remove-tag = Remover etiqueta
reading-in-trash-own-server = Na Lixeira. Seu servidor de e-mail pode excluí-la depois de um tempo.
reading-in-trash-gmail = Na Lixeira. O Gmail a exclui para sempre após 30 dias.
reading-restore = Restaurar
reading-in-spam = Esta mensagem está no Spam. Cuidado com os links e anexos.
reading-not-spam = Não é spam
reading-unsubscribe = Cancelar inscrição
# Unsubscribe's tooltip; { $host } is the website it opens.
reading-unsubscribe-opens = Abre { $host } no seu navegador para cancelar a inscrição
reading-unsubscribe-opens-page = Abre a página da lista no seu navegador para cancelar a inscrição
reading-unsubscribe-prepares = Prepara um e-mail de cancelamento para você enviar
reading-unsubscribe-invalid = O endereço de cancelamento desta lista não é válido.
reading-unsubscribe-busy = Termine ou feche o que está escrevendo e clique em Cancelar inscrição de novo.
reading-unsubscribe-asks = Pede a { $host } que cancele sua inscrição, sem abrir a página
reading-unsubscribed = Inscrição cancelada
reading-unsubscribe-sent = O cancelamento da inscrição foi pedido a { $host }.
reading-unsubscribe-refused = { $host } não aceitou o pedido. Clique em Cancelar inscrição de novo para abrir a página.
reading-expand-all = Expandir tudo
reading-collapse-all = Recolher tudo
# The button on a reply's quoted history.
reading-quoted-show = Mostrar conteúdo oculto
reading-quoted-hide = Ocultar conteúdo expandido
# Messages of a thread set aside where it is listed, with a Show button.
reading-aside-not-in-trash =
    { $n ->
        [one] { $n } mensagem fora da Lixeira
       *[other] { $n } mensagens fora da Lixeira
    }
reading-aside-not-in-spam =
    { $n ->
        [one] { $n } mensagem fora do Spam
       *[other] { $n } mensagens fora do Spam
    }
reading-aside-deleted =
    { $n ->
        [one] { $n } mensagem excluída
       *[other] { $n } mensagens excluídas
    }
reading-aside-in-spam =
    { $n ->
        [one] { $n } mensagem no Spam
       *[other] { $n } mensagens no Spam
    }
reading-aside-in-trash-or-spam =
    { $n ->
        [one] { $n } mensagem na Lixeira ou no Spam
       *[other] { $n } mensagens na Lixeira ou no Spam
    }
reading-aside-show = Mostrar
reading-message-deleted = Excluída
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

reading-long-message = Esta mensagem é longa, então o restante não é mostrado.
reading-show-whole-message = Mostrar a mensagem inteira
reading-images-hidden = As imagens remotas estão ocultas para proteger sua privacidade.
reading-load-images = Carregar imagens
reading-images-off = As imagens estão ocultas no modo leitura.
reading-show-images = Mostrar imagens
reading-images-shown = As imagens estão visíveis no modo leitura.
reading-hide-images = Ocultar imagens
reading-images-always-from = Sempre de { $sender }
reading-images-unverified = O Nimbra não conseguiu verificar este remetente.
reading-images-failed = Este e-mail não passou na verificação do remetente, então as imagens não serão carregadas automaticamente.
# An image that is not shown, with its description.
reading-image-alt = Imagem: { $alt }
reading-no-content = Sem conteúdo
reading-load-failed = Não foi possível carregar esta mensagem.
reading-message-gone = Esta mensagem não está mais no servidor.
reading-show-failed = Não foi possível mostrar esta mensagem.
reading-try-again = Tentar de novo
# The AI summary over a thread, and how many messages it sums up.
reading-brief = Resumo
reading-brief-from =
    { $n ->
        [one] de { $n } mensagem
       *[other] de { $n } mensagens
    }

## Notices

reading-no-html = Esta mensagem não tem versão em HTML para mostrar.
reading-original-unavailable = A visualização original não está disponível neste sistema.
reading-still-loading = A mensagem ainda está carregando. Tente de novo em um instante.

## Printing

# At the foot of a printed page; { $date } is today's date.
reading-printed-on = Impresso pelo Nimbra em { $date }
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
reading-print-opened-pdf = Esta área de trabalho não tem diálogo de impressão, então abriu como PDF. Imprima a partir dele.
reading-print-failed = Não foi possível preparar as páginas para impressão. Tente de novo em um instante.

## The email's own view (Show original)

# Shown in place of an email too large for the system's web view (Windows).
reading-too-large = Esta mensagem é grande demais para ser mostrada aqui.

## File sizes (attachments, printing): { $size } is the number.

reading-size-bytes = { $size } B
reading-size-kb = { $size } KB
reading-size-mb = { $size } MB
reading-size-gb = { $size } GB
reading-size-tb = { $size } TB
reading-smime-signed = Assinado
reading-smime-signed-encrypted = Assinado e criptografado
reading-smime-unverified = Assinatura não verificada
reading-smime-mismatch = Signatário não confere
reading-smime-invalid = Assinatura inválida
reading-smime-encrypted = Criptografado
reading-smime-locked = Não é possível descriptografar
reading-smime-trusted-detail = A assinatura é válida e o certificado dela é confiável. A mensagem não mudou desde que foi assinada.
reading-smime-unverified-detail = A assinatura é válida, mas o certificado dela vem de uma autoridade em que este { -device } não confia.
reading-smime-mismatch-detail = A assinatura é válida, mas o certificado dela é de um endereço que não é o do remetente.
reading-smime-invalid-detail = A mensagem mudou depois de ser assinada, ou a assinatura está danificada.
reading-smime-encrypted-detail = Esta mensagem foi criptografada para você e descriptografada neste { -device }.
reading-smime-locked-detail = Esta mensagem está criptografada para um certificado que não está neste { -device }. Importe-o em Ajustes para lê-la.
reading-openpgp-unverified = Assinado, chave não verificada
reading-openpgp-trusted-detail = A assinatura é válida e você verificou esta chave OpenPGP. A mensagem não mudou desde que foi assinada.
reading-openpgp-unverified-detail = A assinatura é válida. Para ter certeza de que a chave é do remetente, compare a impressão digital dela com ele e depois marque-a como verificada em Ajustes.
reading-openpgp-mismatch-detail = A assinatura é válida, mas a chave OpenPGP dela é de um endereço que não é o do remetente.
reading-openpgp-locked-detail = Esta mensagem está criptografada com OpenPGP. Adicione sua chave OpenPGP em Ajustes para lê-la.
reading-openpgp-changed = A chave OpenPGP de { $address } mudou. Antes de confiar nela, confirme com a pessoa que a nova impressão digital é dela.
reading-openpgp-changed-before = Antes: { $fingerprint }
reading-openpgp-changed-now = Agora: { $fingerprint }
reading-openpgp-attached-key = Esta mensagem tem uma chave OpenPGP anexada. Adicione-a para escrever ao dono dela com criptografia.
reading-openpgp-add-key = Adicionar chave
reading-openpgp-key-added = Chave OpenPGP de { $address } adicionada.
reading-openpgp-key-not-added = Não foi possível adicionar essa chave.

reading-view-eml = Ver código-fonte
reading-source-title = Código-fonte da mensagem
reading-source-tab-full = Mensagem completa
reading-source-tab-headers = Cabeçalhos
reading-source-copy-eml = Copiar código-fonte
reading-source-copy-headers = Copiar cabeçalhos
reading-source-save-eml = Salvar código-fonte
reading-source-loading = Carregando código-fonte…
reading-source-unavailable = O código-fonte não está disponível para esta mensagem.
reading-source-failed = Não foi possível carregar o código-fonte: { $error }
reading-source-truncated = Mostrando os primeiros 256 KB para manter a visualização rápida. Use Copiar código-fonte ou Salvar código-fonte para a mensagem completa.
reading-source-too-large = Esta mensagem tem mais de 10 MB, então não foi copiada para a área de transferência. Use Salvar código-fonte.
reading-source-copied = Código-fonte copiado
reading-source-saved = Salvo: { $name }
notes-add = Adicionar nota
notes-edit = Editar nota
notes-placeholder = Escreva uma nota para você…
notes-save = Salvar nota
notes-delete = Excluir nota
notes-deleted = Nota excluída


## Reply later (`reply_later_run.rs`): a pile of conversations to answer, one after another.
# The pile's name in the sidebar, and what puts a conversation on it.
reply-later-title = Responder depois
reply-later-remove = Remover de Responder depois
reply-later-added = { $n ->
    [one] Adicionada a Responder depois
   *[other] { $n } adicionadas a Responder depois
}
reply-later-removed = { $n ->
    [one] Removida de Responder depois
   *[other] { $n } removidas de Responder depois
}
# Over the pile's list.
reply-later-count = { $n ->
    [one] 1 para responder
   *[other] { $n } para responder
}
# Opens a reply to each in turn: sending one opens the next.
reply-later-start = Responder em sequência
reply-later-skip = Pular
reply-later-stop = Parar
reply-later-all-answered = Tudo respondido
reply-later-empty-title = Nada para responder
reply-later-empty-line = As conversas que você colocar em Responder depois ficam esperando aqui.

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
reading-labels-a11y = Marcadores

reading-also-in = Também em { $accounts }

screener-ask = { $name } está escrevendo para você pela primeira vez. Aceitar os e-mails?
screener-yes = Aceitar
screener-no = Bloquear
screener-yes-tip = Aceitar: os e-mails vão para a sua Caixa de Entrada a partir de agora
screener-no-tip = Bloquear: os e-mails vão para Bloqueados a partir de agora
screener-let-in = { $name } já pode escrever para você
screener-offline = Você está offline. Bloquear um remetente exige conexão.
screener-not-saved = Não foi possível alterar este ajuste.
scam-careful = Cuidado com este e-mail.
scam-title = Esta mensagem pode ser um golpe
scam-title-company = Isto pode não ser de { $company }
scam-look-alike = A mensagem veio de { $domain }, que se parece com { $like }, mas é outro site.
scam-name-in-domain = A mensagem veio de { $domain }, que usa o nome de { $like }, mas é outro site.
scam-other-ending = A mensagem veio de { $domain }, não de { $like }.
scam-claims-company = O nome do remetente é “{ $name }”, mas a mensagem veio de { $domain }.
scam-personal-mailbox = O nome do remetente é “{ $name }”, mas a mensagem veio de uma caixa de correio pessoal, { $address }.
scam-unreadable-sender = O nome do remetente é “{ $name }”, mas o endereço não pode ser lido.
scam-hosted-page = Um link leva a { $opens }, um serviço em que qualquer pessoa pode criar uma página.
scam-link-mismatch = Um link mostra { $shown }, mas abre { $opens }.
scam-link-look-alike = Um link mostra { $shown }, mas abre { $opens }, que só parece ser o mesmo site.
scam-opens-look-alike = Um link abre { $opens }, feito para se parecer com { $like }.
scam-number-link = Um link abre um endereço só de números, { $opens }.
scam-known-name = { $name } costuma escrever de { $usual }, não de { $address }.
scam-failed-checks = A mensagem diz ser de { $domain }, mas não passou nas verificações que provariam isso.
scam-address-in-name = O nome do remetente mostra um endereço de e-mail que não é dele: { $name }.
scam-risky-file = O arquivo { $name } pode danificar seu computador.
scam-replies-elsewhere = As respostas vão para outro endereço, { $address }.
scam-first-from-domain = Você não costuma receber e-mails de { $domain }.
scam-nameless = A mensagem veio de { $domain }, mas os links levam a { $opens }, e o texto não menciona nenhum dos dois.
scam-hidden-text = A mensagem esconde muito texto, um truque para passar pelos filtros de spam.
scam-impossible-address = O endereço do remetente, { $address }, não pode ser real.
scam-odd-letters = Há letras invisíveis ou parecidas com outras escondidas em “{ $text }”.
scam-your-name = O nome do remetente mostra { $name }, que é o seu, mas a mensagem veio de outro lugar.
scam-mailbox-notice = A mensagem é sobre sua caixa de correio, mas nada mostra que seu provedor de e-mail a enviou.
scam-greets-by-address = A mensagem chama você pelo endereço de e-mail, não pelo nome.
scam-only-picture = A mensagem é só uma imagem, e nada prova quem a enviou.
scam-to-spam = Mover para o Spam
scam-trust = Confiar neste remetente
scam-link-title = Este link leva a outro lugar
scam-link-detail = O texto diz { $shown }, mas o link abre { $opens }.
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
reading-person-show-in = Sempre mostrar em
# The latest message's text, after who wrote it: a first name, or "You".
reading-person-said = { $name }: { $text }
