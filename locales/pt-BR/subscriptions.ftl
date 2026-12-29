# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Inscrições
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Gerenciar inscrições
subscriptions-reading = Examinando seus e-mails…
subscriptions-none = Nenhuma newsletter nos e-mails guardados neste computador.

## The page's parts

subscriptions-by-hand = Para concluir manualmente
subscriptions-waiting = Em andamento
subscriptions-left = Inscrições canceladas
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } de { $n }
subscriptions-left-before = Canceladas antes
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = Nunca abertos
subscriptions-part-others = Os outros
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = Caixa exibida

## The senders, to tick

subscriptions-picked =
    { $n ->
        [one] { $n } selecionado
       *[other] { $n } selecionados
    }
subscriptions-pick-none = Desmarcar tudo
# Beside a sender: how many emails it sent, how many of them were opened, or how many were
# already read when Nimbra began to count.
subscriptions-emails =
    { $n ->
        [one] { $n } e-mail
       *[other] { $n } e-mails
    }
subscriptions-opened =
    { $opened ->
        [one] { $opened } aberto de { $n }
       *[other] { $opened } abertos de { $n }
    }
subscriptions-marked-read =
    { $read ->
        [one] { $read } marcado como lido de { $n }
       *[other] { $read } marcados como lidos de { $n }
    }
subscriptions-keep = Manter
subscriptions-kept = Mantido

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } remetente selecionado
       *[other] { $n } remetentes selecionados
    }
# Under the one above: how many of them write to a mailbox ("2 in Work"), or to how many
# mailboxes.
subscriptions-in = { $n } em { $account }
subscriptions-in-mailboxes =
    { $n ->
        [one] em { $n } caixa
       *[other] em { $n } caixas
    }
subscriptions-ask =
    { $n ->
        [one] Cancelar a inscrição em { $n } remetente?
       *[other] Cancelar a inscrição em { $n } remetentes?
    }
subscriptions-ask-now =
    { $n ->
        [one] { $n } solicitação sai agora mesmo.
       *[other] { $n } solicitações saem agora mesmo.
    }
# Those that only take it on their website or by email.
subscriptions-ask-hand =
    { $n ->
        [one] { $n } fica para você concluir manualmente.
       *[other] { $n } ficam para você concluir manualmente.
    }
subscriptions-archive =
    { $n ->
        [one] Arquivar também { $n } conversa dele na caixa de entrada
       *[other] Arquivar também as { $n } conversas deles na caixa de entrada
    }
# How many senders have answered, of all those asked.
subscriptions-answers =
    { $n ->
        [one] { $n } resposta de { $all }
       *[other] { $n } respostas de { $all }
    }

## What came of it, beside a sender

subscriptions-sent = Solicitação enviada
subscriptions-accepted = Solicitação aceita
subscriptions-done-by-hand = Feito manualmente
subscriptions-watch = Um remetente que ainda escrever para você após três dias volta ao topo.

## To finish by hand: why, and the buttons

subscriptions-why-page = Só aceita pelo site
subscriptions-why-email = Só aceita por e-mail
subscriptions-why-refused = Recusou a solicitação automática
subscriptions-why-unreached = O Nimbra não conseguiu contatá-lo
subscriptions-why-unsure = O Nimbra foi fechado antes da resposta
subscriptions-why-still-writes = Ainda escreve para você após o cancelamento
subscriptions-opened-page = Você abriu a página. Já concluiu?
subscriptions-opened-email = Você preparou o e-mail. Já enviou?
subscriptions-open-page = Abrir a página
subscriptions-reopen-page = Abrir de novo
subscriptions-prepare-email = Preparar o e-mail
subscriptions-again = Tentar de novo
subscriptions-done = Concluído
subscriptions-stay = Continuar inscrito em { $name }

## Once all have answered, when the page is closed

subscriptions-left-many =
    { $n ->
        [one] { $n } remetente aceitou seu cancelamento.
       *[other] { $n } remetentes aceitaram seu cancelamento.
    }
subscriptions-not-left-many =
    { $n ->
        [one] Falta { $n } remetente para concluir manualmente, em Inscrições.
       *[other] Faltam { $n } remetentes para concluir manualmente, em Inscrições.
    }
