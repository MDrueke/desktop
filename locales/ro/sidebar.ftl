# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Afișează sau ascunde bara laterală
sidebar-back = Înapoi
sidebar-forward = Înainte
sidebar-check-mail = Verifică mesajele noi

## Offline

sidebar-offline = Offline
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting = Offline · acțiuni în așteptare: { $n }
sidebar-offline-detail = Modificările sunt păstrate și trimise când revine conexiunea
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } răspunde greu
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting = Acțiuni în așteptare: { $n }
sidebar-waiting-detail = Modificările sunt păstrate și trimise imediat ce răspunde serverul

## Search field

sidebar-search = Caută în e-mailuri
sidebar-clear-search = Șterge căutarea
sidebar-tree-a11y = Căsuțe poștale

## Section titles, drawn in capitals

sidebar-section-split = CATEGORIILE CĂSUȚEI DE INTRARE
sidebar-section-accounts = CONTURI
sidebar-section-mailbox = CĂSUȚĂ POȘTALĂ
sidebar-section-labels = ETICHETE
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = DOSARE
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = MARCAJE
sidebar-section-shared = PARTAJATE

## Rows

sidebar-all-inboxes = Toate inboxurile
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = Ascunse: { $n }
sidebar-hide-again = Ascunde-le din nou
sidebar-new-label = Etichetă nouă
sidebar-new-folder = Dosar nou
sidebar-new-tag = Marcaj nou
sidebar-account-folders-a11y = { $account }, dosare
sidebar-account-labels-a11y = { $account }, etichete
sidebar-new-folder-in = Dosar nou în { $account }
sidebar-new-label-in = Etichetă nouă în { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Afișează etichetele din interior
sidebar-show-folders-inside = Afișează dosarele din interior
sidebar-hide-labels-inside = Ascunde etichetele din interior
sidebar-hide-folders-inside = Ascunde dosarele din interior

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Echipă
sidebar-demo-calendar = Calendar
sidebar-demo-newsletters = Buletine
sidebar-demo-other = Altele
sidebar-demo-product = Produs
sidebar-demo-design = Design
sidebar-demo-finance = Finanțe
sidebar-demo-travel = Călătorii
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Serviciu · 3 conturi

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Repornește
sidebar-update-install = Actualizează
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } este gata
sidebar-update-available = Nimbra { $version } este disponibilă
sidebar-update-restart-detail = Reporniți Nimbra pentru actualizare
sidebar-update-install-detail = Instalați actualizarea
# $version is the version just installed.
sidebar-just-updated = Nimbra s-a actualizat la { $version }
sidebar-read-changelog = Citiți noutățile
sidebar-open-release-notes = Deschideți notele de lansare
sidebar-dismiss = Închide

## The Settings row at the bottom

sidebar-settings = Setări
sidebar-add-account = Adaugă un cont
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } cont
        [few] { $n } conturi
       *[other] { $n } de conturi
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Se descarcă e-mailurile
sidebar-counting = Se numără e-mailurile
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent }%
sidebar-downloading-tip = E-mailurile se salvează pe acest computer, ca să poată fi deschise și căutate fără server
sidebar-downloaded = E-mailuri descărcate
