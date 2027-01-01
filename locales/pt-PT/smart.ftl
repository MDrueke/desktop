# Smart mailboxes: searches kept under a name in the sidebar, and the sheet they are made in.

sidebar-section-smart = CAIXAS DE CORREIO INTELIGENTES
smart-new = Nova caixa de correio inteligente
smart-edit = Editar caixa de correio inteligente…
smart-delete = Eliminar caixa de correio inteligente

smart-title-new = Nova caixa de correio inteligente
smart-title-edit = Editar caixa de correio inteligente
smart-name = Nome
smart-name-hint = Nome da caixa de correio inteligente
# Before and after the choice between any and all.
smart-match-before = Contém mensagens que cumprem
smart-match-after = seguintes condições:
smart-match = Quantas condições têm de ser cumpridas
smart-any = qualquer uma das
smart-all = todas as
smart-field = O que a condição verifica
smart-how = Como deve corresponder
smart-value = Valor
smart-value-hint = Valor
smart-choose = Escolher…
# After a number of days.
smart-days = dias
smart-condition-a11y = Condição { $n }
smart-remove = Remover condição { $n }
smart-add = Adicionar condição
smart-include-trash = Incluir mensagens do Lixo
smart-include-sent = Incluir mensagens de Enviados
smart-save = Guardar
smart-too-long = É demasiado para pesquisar de uma só vez. Remova uma condição ou encurte uma delas.

## Settings › Smart mailboxes

settings-tab-smart = Caixas de correio inteligentes
settings-smart-what = Mostra as mensagens que cumprem as suas condições, onde quer que estejam. Nada é movido.
settings-smart-none = Nenhuma caixa de correio inteligente
settings-smart-how = Para criar uma, escolha Nova caixa de correio inteligente ou prima + na barra lateral.
# The conditions of a smart mailbox under its name, when it has several: "From contains dana · Subject begins with [build]".
settings-smart-any = Qualquer uma de: { $conditions }
settings-smart-all = Todas: { $conditions }
settings-smart-delete-detail = As mensagens que mostra ficam onde estão.

## Settings › Smart mailboxes: bringing over Apple Mail's

smart-import = Importar do Apple Mail
smart-import-what = Traz as caixas de correio inteligentes que tem no Mail neste Mac.
smart-import-choose = Importar…
# The button of the window a file is chosen in.
smart-import-prompt = Importar
smart-imported = { $n ->
    [one] Uma caixa de correio inteligente importada do Apple Mail.
   *[other] { $n } caixas de correio inteligentes importadas do Apple Mail.
}
smart-import-none = O Apple Mail não tem nenhuma caixa de correio inteligente que não esteja já aqui.
# After either of the above. $names: some mailboxes' names, one after the other.
smart-import-left-out = Deixadas de fora por uma condição que o Nimbra não tem: { $names }.
smart-import-unreadable = Esse ficheiro não contém as caixas de correio inteligentes do Apple Mail. Escolha SyncedSmartMailboxes.plist.
# While the window a file is chosen in is open.
smart-import-which = Escolha SyncedSmartMailboxes.plist em ~/Library/Mail/V10/MailData. A pasta Library está oculta: prima ⇧⌘G e escreva o caminho.
# After what an import did, when it read iCloud's copy; the button next to it is smart-import-file.
smart-import-copy = Esta é a cópia que o iCloud guarda, que pode estar um pouco atrasada. Escolha o ficheiro do próprio Mail para o usar em vez dela.
smart-import-file = Escolher ficheiro…

## What a condition looks at

smart-field-message = Mensagem inteira
smart-field-from = Remetente
smart-field-recipient = Qualquer destinatário
smart-field-subject = Assunto
smart-field-received = Data de receção
smart-field-account = Conta
smart-field-flagged = Mensagem com estrela
smart-field-unflagged = Mensagem sem estrela
smart-field-read = Mensagem lida
smart-field-unread = Mensagem não lida
smart-field-in-mailbox = Mensagem está na caixa
smart-field-not-in-mailbox = Mensagem não está na caixa
smart-field-attachments = Contém anexos
smart-field-attachment-name = Nome de qualquer anexo

## How it matches

smart-how-contains = contém
smart-how-contains-not = não contém
smart-how-begins = começa por
smart-how-ends = termina em
smart-how-is = é
smart-how-is-not = não é
smart-how-today = é hoje
smart-how-within = está nos últimos
smart-how-not-within = não está nos últimos
