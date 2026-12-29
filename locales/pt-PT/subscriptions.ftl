# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Subscrições
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Gerir subscrições
subscriptions-reading = A percorrer o seu correio…
subscriptions-none = Nenhuma newsletter no correio guardado neste computador.
subscriptions-counted-since = Conta o que abre no Nimbra neste computador desde { $date }. Um e-mail marcado como lido sem ser aberto não conta.

## The page's parts

subscriptions-by-hand = Para concluir à mão
subscriptions-waiting = Em curso
subscriptions-left = Subscrições canceladas
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } de { $n }
subscriptions-still = Ainda subscrito
subscriptions-left-before = Canceladas antes
subscriptions-senders =
    { $n ->
        [one] { $n } remetente
       *[other] { $n } remetentes
    }

## The senders, to tick

subscriptions-pick = Assinale os que quer deixar.
subscriptions-picked =
    { $n ->
        [one] { $n } selecionado
       *[other] { $n } selecionados
    }
subscriptions-pick-none = Desmarcar tudo
# A button: ticks every sender with no email opened in Nimbra on this computer.
subscriptions-pick-unopened =
    { $n ->
        [one] Assinalar o { $n } não aberto aqui
       *[other] Assinalar os { $n } não abertos aqui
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
        [one] Cancelar a subscrição de { $n } remetente?
       *[other] Cancelar a subscrição de { $n } remetentes?
    }
subscriptions-ask-now =
    { $n ->
        [one] { $n } pedido segue de imediato.
       *[other] { $n } pedidos seguem de imediato.
    }
# Those that only take it on their website or by email.
subscriptions-ask-hand =
    { $n ->
        [one] { $n } fica para concluir à mão.
       *[other] { $n } ficam para concluir à mão.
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

subscriptions-sent = Pedido enviado
subscriptions-accepted = Pedido aceite
subscriptions-done-by-hand = Feito à mão
subscriptions-watch = Um remetente que ainda lhe escreva após três dias volta ao topo.

## To finish by hand: why, and the buttons

subscriptions-why-page = Só aceita no seu site
subscriptions-why-email = Só aceita por e-mail
subscriptions-why-refused = Recusou o pedido automático
subscriptions-why-unreached = O Nimbra não conseguiu contactá-lo
subscriptions-why-unsure = O Nimbra foi fechado antes da resposta
subscriptions-why-still-writes = Ainda lhe escreve após o cancelamento
subscriptions-opened-page = Abriu a página. Está feito?
subscriptions-opened-email = Preparou o e-mail. Já foi enviado?
subscriptions-open-page = Abrir a página
subscriptions-reopen-page = Abrir de novo
subscriptions-prepare-email = Preparar o e-mail
subscriptions-again = Tentar novamente
subscriptions-done = Está feito
subscriptions-stay = Manter a subscrição de { $name }

## Once all have answered, when the page is closed

subscriptions-left-many =
    { $n ->
        [one] { $n } remetente aceitou o seu cancelamento.
       *[other] { $n } remetentes aceitaram o seu cancelamento.
    }
subscriptions-not-left-many =
    { $n ->
        [one] Falta { $n } remetente para concluir à mão, em Subscrições.
       *[other] Faltam { $n } remetentes para concluir à mão, em Subscrições.
    }
