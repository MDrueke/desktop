# The sidebar: its top bar, mailboxes, labels and the footer.

## The top bar's buttons (tooltips)

sidebar-toggle = Visa eller göm sidofältet
sidebar-back = Bakåt
sidebar-forward = Framåt
sidebar-check-mail = Hämta ny post

## Offline

sidebar-offline = Offline
# The Offline pill when changes or mail wait to go out; $n is how many.
sidebar-offline-waiting =
    { $n ->
        [one] Offline · { $n } åtgärd väntar
       *[other] Offline · { $n } åtgärder väntar
    }
sidebar-offline-detail = Ändringar sparas och skickas när anslutningen är tillbaka
# The pill in place of Offline when the mail server is reached but slow; $name is the
# service (Gmail) or the server's address.
sidebar-slow = { $name } svarar långsamt
# What waits to go out, alone or after sidebar-slow; $n is how many.
sidebar-waiting =
    { $n ->
        [one] { $n } åtgärd väntar
       *[other] { $n } åtgärder väntar
    }
sidebar-waiting-detail = Ändringar sparas och skickas så snart servern svarar

## Search field

sidebar-search = Sök i e-post
sidebar-clear-search = Rensa sökning
sidebar-tree-a11y = Brevlådor

## Section titles, drawn in capitals

sidebar-section-split = INKORGSKATEGORIER
sidebar-section-accounts = KONTON
sidebar-section-mailbox = BREVLÅDA
sidebar-section-labels = ETIKETTER
# The labels section of an IMAP account, whose labels are folders.
sidebar-section-folders = MAPPAR
# The tags of an IMAP account, kept as keywords on its messages beside their folders.
sidebar-section-tags = TAGGAR
sidebar-section-shared = GEMENSAMMA

## Rows

sidebar-all-inboxes = Alla inkorgar
# A row standing for a section's hidden mailboxes; $n is how many.
sidebar-hidden = { $n } dolda
sidebar-hide-again = Göm dem igen
sidebar-new-label = Ny etikett
sidebar-new-folder = Ny mapp
sidebar-new-tag = Ny tagg
sidebar-account-folders-a11y = { $account }, mappar
sidebar-account-labels-a11y = { $account }, etiketter
sidebar-new-folder-in = Ny mapp i { $account }
sidebar-new-label-in = Ny etikett i { $account }
# Tooltips on a label's arrow, which folds the labels nested in it away or back.
sidebar-show-labels-inside = Visa etiketter i den
sidebar-show-folders-inside = Visa mappar i den
sidebar-hide-labels-inside = Göm etiketter i den
sidebar-hide-folders-inside = Göm mappar i den

## The sample mailbox's Split Inbox and labels

sidebar-demo-team = Team
sidebar-demo-calendar = Kalender
sidebar-demo-newsletters = Nyhetsbrev
sidebar-demo-other = Övrigt
sidebar-demo-product = Produkt
sidebar-demo-design = Design
sidebar-demo-finance = Ekonomi
sidebar-demo-travel = Resor
# The Settings row's second line in the sample mailbox.
sidebar-demo-accounts = Jobb · 3 konton

## Updates, above Settings

# The update card's button.
sidebar-update-restart = Starta om
sidebar-update-install = Uppdatera
# $version is the new version's number, such as 1.4.0.
sidebar-update-ready = Nimbra { $version } är klar
sidebar-update-available = Nimbra { $version } är tillgänglig
sidebar-update-restart-detail = Starta om Nimbra för att uppdatera
sidebar-update-install-detail = Installera uppdateringen
# $version is the version just installed.
sidebar-just-updated = Nimbra har uppdaterats till { $version }
sidebar-read-changelog = Läs ändringsloggen
sidebar-open-release-notes = Öppna versionsinformationen
sidebar-dismiss = Stäng

## The Settings row at the bottom

sidebar-settings = Inställningar
sidebar-add-account = Lägg till konto
# Under every account's mailboxes: how many accounts there are.
sidebar-accounts =
    { $n ->
        [one] { $n } konto
       *[other] { $n } konton
    }

## Above Settings while mail is downloaded in the background, for the device: one click
## opens the account's page in Settings › Accounts (Privacy & Security for several).

sidebar-downloading = Hämtar e-post
sidebar-counting = Räknar e-post
# { $percent } is a whole number, 0 to 100.
sidebar-downloading-percent = { $percent } %
sidebar-downloading-tip = E-posten sparas på den här datorn så att den kan öppnas och sökas i utan servern
sidebar-downloaded = E-post hämtad
