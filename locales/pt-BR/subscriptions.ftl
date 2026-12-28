# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Inscrições
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Gerenciar inscrições
subscriptions-reading = Examinando seus e-mails…
subscriptions-none = Nenhuma newsletter nos e-mails guardados neste computador.
subscriptions-counted-since = Conta o que você abre no Nimbra neste computador desde { $date }. Um e-mail marcado como lido sem ser aberto não conta.

## The page's parts

subscriptions-by-hand = Para concluir manualmente
subscriptions-waiting = Em andamento
subscriptions-left = Inscrições canceladas
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } de { $n }
subscriptions-still = Ainda inscrito
subscriptions-left-before = Canceladas antes
subscriptions-senders =
    { $n ->
        [one] { $n } remetente
       *[other] { $n } remetentes
    }

## The senders, to tick

subscriptions-pick = Marque os que você quer deixar.
subscriptions-picked =
    { $n ->
        [one] { $n } selecionado
       *[other] { $n } selecionados
    }
subscriptions-pick-none = Desmarcar tudo
# A button: ticks every sender with no email opened in Nimbra on this computer.
subscriptions-pick-unopened =
    { $n ->
        [one] Marcar o { $n } não aberto aqui
       *[other] Marcar os { $n } não abertos aqui
    }
# Under a sender's name: how many emails, and the account they come to.
subscriptions-row =
    { $n ->
        [one] { $n } e-mail · { $account }
       *[other] { $n } e-mails · { $account }
    }
# How many of a sender's emails were opened, under a bar.
subscriptions-never = Nunca aberto
subscriptions-some = { $opened } de { $n }
subscriptions-not-counted = Ainda não contado
subscriptions-keep = Manter
subscriptions-kept = Mantido

## The bar at the bottom

subscriptions-picked-senders =
    { $n ->
        [one] { $n } remetente selecionado
       *[other] { $n } remetentes selecionados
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
