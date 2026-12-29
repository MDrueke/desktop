# The Subscriptions page: newsletters and offers by sender, how many were opened, and
# leaving them. The Unsubscribe button's own words are in reading.ftl.

subscriptions-title = Subscrições
# The button over the Newsletters category's list, which opens this page.
subscriptions-manage = Gerir subscrições
subscriptions-reading = A percorrer o seu correio…
subscriptions-none = Nenhuma newsletter no correio guardado neste computador.

## The page's parts

subscriptions-by-hand = Para concluir à mão
subscriptions-waiting = Em curso
subscriptions-left = Subscrições canceladas
# How many of those asked to stop have, beside the heading above.
subscriptions-left-count = { $left } de { $n }
subscriptions-left-before = Canceladas antes
# Those with none of their last few emails opened. The others are under the next one.
subscriptions-part-never = Nunca abertos
subscriptions-part-others = Os outros
# For a screen reader: the button that picks which mailbox the page is about.
subscriptions-mailbox-a11y = Caixa mostrada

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
