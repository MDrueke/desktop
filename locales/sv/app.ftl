# The main window: its mailboxes, the screens shown while signed out or loading, and the
# sheets that ask before something permanent.

# The button beside Dismiss on a Send later notice: opens Scheduled.
app-notice-view = Visa
app-cancel = Avbryt
app-settings-window = Inställningar

## Where Nimbra keeps sign-ins and mail on this computer.

app-keychain-refused = Nimbra kunde inte läsa din inloggning från { -secrets }. Inget har raderats och du är fortfarande inloggad. Försök igen och tillåt åtkomst om { $os ->
        [linux] skrivbordet
       *[other] { -os }
    } frågar.
app-keychain-waiting = { $os ->
        [linux] Skrivbordet
       *[other] { -os }
    } kanske ber om ditt lösenord eller din tillåtelse, kanske bakom ett annat fönster. Nimbra fortsätter så fort det finns ett svar.
app-store-unavailable = Nimbra kunde inte öppna det som sparas på din { -device }. Inget har raderats. Tillåt åtkomst till { $os ->
        [macos] nyckelringen
        [windows] Autentiseringshanteraren
       *[linux] nyckelringen
    } och öppna Nimbra igen.
app-keyring-unavailable = Nimbra kan inte spara eller läsa din inloggning: nyckelringen startade inte. Installera eller starta en som erbjuder Secret Service, till exempel GNOME Keyring, KWallet eller KeePassXC, och försök igen.

## Mailbox names, as titles.

app-view-all-inboxes = Alla inkorgar
app-view-inbox = Inkorg
app-view-primary = Personer
app-view-updates = Aviseringar
app-view-promotions = Nyhetsbrev
app-view-social = Socialt
app-view-other = Övrigt
app-view-starred = Stjärnmärkt
app-view-snoozed = Snoozat
app-view-reminders = Påminnelser
app-view-screener = Gatekeeper
app-view-scheduled = Schemalagt
app-view-files = Filer
app-view-drafts = Utkast
app-view-sent = Skickat
app-view-done = Klart
app-view-all-mail = All post
app-view-archive = Arkiv
app-view-important = Viktigt
app-view-spam = Skräppost
app-view-trash = Papperskorg
# Settings › Appearance › Mailbox names: what Apple Mail (junk) and Outlook (the others) call
# Spam, Sent and Trash. Use the words those apps have in your language.
app-view-junk = Skräp
app-view-junk-email = Skräppost
app-view-sent-items = Skickat
app-view-deleted-items = Borttaget
app-view-search = Sök
# A label whose name is not known yet.
app-view-label = Etikett
app-view-blocked = Blockerat

## Search fields.

app-search-placeholder = Sök i e-post
app-finder-placeholder = Sök i e-post, personer och ämnen
app-palette-placeholder = Skriv ett kommando, en brevlåda eller ord att söka efter
app-label-name = Etikettnamn

## Notices.

app-list-changed = Listan ändrades under tiden, så inget gjordes.
# { $whose } is the account’s address.
app-other-sign-in-expired = Inloggningen för { $whose } har gått ut. Byt till kontot för att ansluta igen.
app-another-sign-in-expired = Inloggningen för ett annat konto har gått ut. Byt till det för att ansluta igen.
app-portable-unguarded = Nimbra kunde inte göra sina mappar på den här enheten privata. Andra som använder den här datorn kan öppna och ändra dem.
app-microsoft-expired = Din Microsoft-inloggning har gått ut. Logga in igen för att fortsätta.
app-password-refused = Servern tar inte längre emot kontots lösenord. Logga in igen för att fortsätta.
app-token-refused = Servern tar inte längre emot kontots API-token. Logga in igen för att fortsätta.
app-google-expired = Din Google-inloggning har gått ut. Anslut igen för att fortsätta.

## Asking before deleting for good.

# { $n } is how many conversations.
app-delete-forever-title = { $n ->
        [one] Radera för alltid?
       *[other] Radera { $n } för alltid?
    }
app-delete-forever-body = De raderas från servern för gott. Det går inte att ångra.
app-delete-forever = Radera för alltid
# An assistant (Claude, Cursor…) connects to Nimbra for the first time. { $name } is the app.
app-allow-assistant-title = Tillåt { $name }?
app-allow-assistant-body = { $name } vill använda Nimbras assistentverktyg. Den når bara de konton du slår på i Inställningar › MCP-assistenter, och Nimbra frågar dig innan något skickas. E-post som den läser går till assistentens leverantör.
app-allow-assistant = Tillåt
# An assistant asks to send a draft it wrote. { $name } is the assistant, { $account } the address.
app-assistant-send-title = Skicka åt { $name }?
app-assistant-send-body = { $name } skrev det här meddelandet från { $account }. Skicka det som det är eller redigera det först. Du kan fortfarande ångra i några sekunder efter att det skickats.
app-assistant-send = Skicka
app-assistant-edit = Redigera
app-assistant-send-new = ny
app-assistant-send-from = Från
app-assistant-send-to = Till
app-assistant-send-cc = Kopia
app-assistant-send-bcc = Dold kopia
app-assistant-send-subject = Ämne
app-assistant-send-files = Filer
app-assistant-delete-title = Ta bort det här utkastet?
app-assistant-send-unknown = Du har aldrig skrivit till { $people }.
app-assistant-send-in = Skickas om { $n } s
app-assistant-sending = Skickar åt { $name }…
app-assistant-unsent = Inte skickat. Utkastet finns kvar i Utkast.
# Edit was pressed on an assistant's message while another one is being written in Nimbra.
app-assistant-edit-busy = Avsluta eller stäng först det som är öppet i Nimbra och redigera sedan det här meddelandet.
# Edit was pressed on it, but its draft had been changed meanwhile: the composer shows that one.
app-assistant-edit-changed = Det här utkastet har ändrats under tiden. Här är det som det ser ut nu, utan ändringarna du gjorde i konversationen.
# In the command palette, while an assistant's question waits in its own window: goes to it.
app-assistant-answer = Svara på assistentens fråga
# How many people a message goes to, over a list too long to show whole. { $n } is 4 or more.
app-assistant-send-people = { $n } mottagare
app-assistant-filter-title = Får { $name } lägga till ett filter?
app-assistant-filter-body = { $name } vill lägga till det här filtret i { $account }. Det sorterar ny e-post där från och med nu. Du kan ändra det i Inställningar › Filter.
app-assistant-filter-delete-title = Får { $name } radera ett filter?
app-assistant-filter-delete-body = { $name } vill radera det här filtret från { $account }. E-post som det redan har sorterat ligger kvar där den är.
# An assistant asks to set up a smart mailbox or change a setting, which is shown below.
# { $name } is the assistant.
app-assistant-smart-title = Får { $name } lägga till en smart brevlåda?
app-assistant-smart-body = { $name } vill lägga till den här smarta brevlådan i sidofältet. Den listar bara e-post och flyttar ingenting.
app-assistant-smart-add = Lägg till smart brevlåda
app-assistant-smart-change-title = Får { $name } ändra en smart brevlåda?
# { $mailbox } is the name it has now.
app-assistant-smart-change-body = { $name } vill ändra ”{ $mailbox }” till det här.
app-assistant-smart-delete-title = Får { $name } radera en smart brevlåda?
app-assistant-smart-delete-body = { $name } vill radera den här smarta brevlådan. E-posten som den listar ligger kvar där den är.
# Before what else a smart mailbox lists: "Include messages from Trash".
app-assistant-smart-also = Även
app-assistant-change = Ändra
app-assistant-setting-title = Får { $name } ändra en inställning?
app-assistant-setting-body = { $name } vill ändra den här inställningen. Du kan ändra tillbaka i Inställningar.
app-assistant-setting = Inställning
app-assistant-setting-now = Nu
# Before the value the setting would have.
app-assistant-setting-then = Ändras till
app-assistant-setting-on = På
app-assistant-setting-off = Av
app-assistant-suggest-title = Får { $name } föreslå ändringar i det här utkastet?
app-assistant-suggest-body = { $name } vill föreslå ändringar i ”{ $subject }” i { $account }. Du godkänner eller avvisar dem i meddelandet. Tills du avslutar Nimbra kan den läsa det du skriver i det här utkastet och föreslå igen.
app-assistant-settings-title = { $n ->
        [1] Får { $name } ändra en inställning?
       *[other] Får { $name } ändra { $n } inställningar?
    }
app-assistant-settings-body = { $n ->
        [1] { $name } vill ändra den här inställningen. Du kan ändra tillbaka i Inställningar.
       *[other] { $name } vill ändra de här inställningarna, alla på en gång. Du kan ändra tillbaka dem i Inställningar.
    }
# A setting's value now, then the one an assistant would give it: "Off → On".
app-assistant-settings-change = { $from } → { $to }
# In place of a value: there is none, such as an action with no keys.
app-assistant-settings-none = Inget
# A keyboard shortcut an assistant would change. $action is what it does ("Archive").
app-assistant-settings-shortcut = Kortkommando: { $action }
app-assistant-settings-hide-sidebar = Göm sidofältet
app-assistant-settings-hidden-mailboxes = Dolda brevlådor
app-full-access-title = En behörighet till
app-full-access-body = Att radera permanent kräver full åtkomst till din e-post hos Google, något Nimbra inte ber om förrän det behövs. Google öppnas i webbläsaren så att du kan tillåta det; inget raderas förrän du gör det.
app-full-access-continue = Fortsätt i webbläsaren
# { $bin } is "spam" or "trash".
app-empty-bin-title = { $bin ->
        [spam] Töm Skräppost?
       *[trash] Töm Papperskorgen?
    }
# { $n } is how many accounts it is emptied in.
app-empty-bin-body = { $bin ->
        [spam] { $n ->
            [one] Allt i Skräppost raderas från servern för gott. Det går inte att ångra.
           *[other] Allt i Skräppost raderas från servern för gott, i alla { $n } konton. Det går inte att ångra.
        }
       *[trash] { $n ->
            [one] Allt i Papperskorgen raderas från servern för gott. Det går inte att ångra.
           *[other] Allt i Papperskorgen raderas från servern för gott, i alla { $n } konton. Det går inte att ångra.
        }
    }
app-empty-bin = { $bin ->
        [spam] Töm Skräppost
       *[trash] Töm Papperskorgen
    }
# { $name } is the label’s or folder’s name.
app-delete-label-title = Radera ”{ $name }”?
app-delete-folder-body = Det är en mapp på kontots server: den raderas tillsammans med e-posten i den.
app-delete-label-body = Etiketten tas bort från Gmail. E-posten som hade den ligger kvar där den är.
# A label of a JMAP account (Fastmail): its server, not Gmail. “Done” is app-view-done.
app-delete-jmap-label-body = Etiketten tas bort från din e-postserver. E-post som bara ligger under den flyttas till Klart; resten ligger kvar där den är.
app-delete-proton-label-body = Etiketten tas bort från Proton Mail. E-posten som hade den ligger kvar där den är.
app-delete-proton-folder-body = Mappen tas bort från Proton Mail. E-posten i den ligger kvar i ”All post”.
# A tag of an IMAP account (a keyword on its messages).
app-delete-tag-body = Taggen tas bort från e-posten på din e-postserver. E-posten ligger kvar där den är.
app-delete-folder = Radera mapp
app-delete-label = Radera etikett
app-delete-tag = Radera tagg
# { $n } is how many accounts have the label.
app-delete-every-label-body = { $n ->
        [one] Den tas bort från det här kontot:
       *[other] { $n } konton har den. Välj vilka den ska tas bort från:
    }

## The screen shown in place of the mail while signed out, signing in or loading.

app-status-sign-in-again = Logga in igen
app-status-sign-in = Logga in
app-status-microsoft-ended = Microsoft avslutade kontots inloggning. Nimbra öppnar Microsoft i webbläsaren så att du kan logga in igen.
app-status-waiting-microsoft = Väntar på Microsoft
app-status-waiting-google = Väntar på Google
app-status-finish-in-browser = Slutför inloggningen i webbläsaren och kom sedan tillbaka hit.
app-status-google-app-password = Google tar inte längre emot kontots applösenord. Logga in igen med ett nytt.
app-status-jmap-password = Servern tar inte längre emot kontots lösenord. Logga in igen, eller använd ett applösenord eller en API-nyckel om servern erbjuder det.
app-status-jmap-token = Servern tar inte längre emot kontots API-token. Logga in igen med en ny.
app-status-own-servers = E-postservern tar inte längre emot kontots lösenord. Logga in igen, eller använd ett applösenord om kontot har tvåstegsinloggning.
app-status-connect = Anslut din inkorg
app-status-first-gmail = Lägg till Gmail med ett applösenord från ditt Google-konto, eller valfri annan adress. Din e-post stannar på din { -device }, krypterad.
app-status-add-gmail = Lägg till Gmail
app-status-google = Nimbra öppnar Google i webbläsaren för inloggning. Appen kan läsa och arkivera din e-post och skicka det du skriver. Att radera e-post för alltid kräver först din tillåtelse hos Google.
app-status-connect-gmail = Anslut Gmail
app-status-failed = Något gick fel
app-status-try-again = Försök igen
app-status-waiting-secrets = { $os ->
        [macos] Väntar på nyckelringen
        [windows] Väntar på Autentiseringshanteraren
       *[linux] Väntar på nyckelringen
    }
app-status-fetching = Hämtar din inkorg
app-status-few-seconds = Det tar några sekunder.
app-welcome-private = Nimbra loggar in hos din leverantör. Din e-post stannar på din { -device }, krypterad.
app-status-other-address = Använd en annan adress
app-google-before = Har du loggat in med Google förut?
app-use-google-sign-in = Använd Google-inloggning
app-google-stuck = Fastnat på Googles sida?
app-use-app-password = Använd ett applösenord

## Checking for mail, and its notifications.

# The sample notification posted to check notifications work (NIMBRA_NOTIFY_TEST).
app-mailbox-notify-test = Notiser fungerar.
# A notification for the new mail beyond the few shown one by one.
app-mailbox-more-new = { $n ->
        [one] { $n } nytt meddelande till
       *[other] { $n } nya meddelanden till
    }
# Notification titles for a snoozed conversation coming back.
app-mailbox-no-reply-yet = Inget svar än
app-mailbox-back-from-snooze = Tillbaka från snooze
# An account whose server has stopped answering, or several ("Work, Home +1"); { $time }
# is when it last answered: "9:41 PM", with the date when not today.
app-mailbox-last-updated = { $account }: senast uppdaterat { $time }
# The same, when it has not answered since Nimbra started.
app-mailbox-not-checked = { $account }: kunde inte kontrolleras för ny e-post
# { $error } is what went wrong, as the engine or server said it.
app-mailbox-draft-not-deleted = Utkastet raderades inte: { $error }
app-mailbox-account-offline = Kontot är offline. Ändringen görs när det är tillbaka.

## Settings › Diagnostics › Email to support.

app-diagnostics-no-account = Lägg till ett konto att skicka från, eller kopiera rapporten i stället.
app-diagnostics-composing = Avsluta eller stäng meddelandet du skriver och försök sedan igen.
app-diagnostics-not-opened = Meddelandet kunde inte öppnas. Kopiera rapporten i stället.
# The start of the message to support, above the attached report. The blank lines are
# where the user writes.
app-diagnostics-body =
    Vad hände, och vad höll du på med?{"\u000A"}{"\u000A"}{"\u000A"}Diagnostikrapporten är bifogad. Den innehåller ingen e-post, inga adresser och inga lösenord.

## Settings › Privacy › Apple Contacts (macOS only), the line under its switch.

app-contacts-about = Föreslår adresser, hittar personer i sökningen och visar deras bilder, från kontakterna på den här Macen. Inget skickas någonstans.
app-contacts-restricted = Apple Kontakter är inte tillgängligt på den här Macen.
app-contacts-denied = Nimbra får inte läsa dina kontakter. Du kan tillåta det i Systeminställningar.
app-contacts-not-asked = Nimbra behöver din tillåtelse för att läsa dina kontakter.
app-contacts-waiting = Väntar på att macOS ska be dig om åtkomst.
app-contacts-not-read = Dina kontakter kunde inte läsas.
app-contacts-reading = Läser dina kontakter.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,204").
app-contacts-count = { $n ->
        [0] Inga kontakter med e-postadress på den här Macen.
        [one] { $count } kontakt med e-postadress.
       *[other] { $count } kontakter med e-postadress.
    }

## Settings › Privacy, the hint under “Keep mail on this { -device } for”: how far the mail kept is filled in.

# { $date } is a month and year ("March 2025").
app-kept-through = Sparad från och med { $date }
# { $n } is the count, for the plural; { $count } is the same count as shown ("4,120").
app-kept-filling = { $n ->
        [one] Räknar e-post: { $count } konversation hittills
       *[other] Räknar e-post: { $count } konversationer hittills
    }
# With conversations off, after the conversations: their messages one by one, listed
# before they download. { $n } is the count, for the plural; { $count } is the same
# count as shown ("12,350").
app-kept-listing-messages = { $n ->
        [one] Listar meddelanden: { $count } meddelande hittills
       *[other] Listar meddelanden: { $count } meddelanden hittills
    }
# After the conversations, their messages: how many conversations still wait for theirs.
# { $n } is the count, for the plural; { $count } is the same count as shown ("1,250").
app-kept-downloading = { $n ->
        [one] Hämtar e-post: { $count } konversation kvar
       *[other] Hämtar e-post: { $count } konversationer kvar
    }
app-kept-paused-offline = Du är offline
app-kept-paused-signed-out = Utloggad. Logga in igen för att fortsätta
app-kept-paused-slow-down = Servern bad om att sakta ner
app-kept-paused-no-answer = Servern svarar inte
app-kept-paused-daily-limit = Daglig nedladdningsgräns nådd
app-kept-paused-retry = { $why }. Försöker igen kl. { $time }
app-kept-paused-retry-day = { $why }. Försöker igen { $when }

## Where saved attachments go.

# The Downloads folder, by the name the system shows it with.
app-downloads = Hämtade filer

## The loading screen, while the first load waits for the server.

app-loading-slow = E-postservern tar tid på sig att svara: en stor brevlåda kan ta några minuter första gången. Nimbra fortsätter försöka själv; du behöver inte göra något.
app-loading-rate-limited = E-posttjänsten bad Nimbra att sakta ner en stund. Appen fortsätter försöka själv; du behöver inte göra något.

# The card at the bottom of the window while an account's mail service holds it back for
# asking too much (Gmail's bandwidth limit), under app-cooldown-title. { $account } is its
# address.
app-cooldown-card = E-posttjänstens gräns är nådd: { $account }
# Beside it: when it is checked again. { $time } is minutes and seconds ("4:07").
app-cooldown-left = Försöker igen om { $time }
# The same, once the wait is over and it is being checked.
app-cooldown-now = Försöker igen…
# The card's title, and the notification when that starts.
app-cooldown-title = Synkronisering pausad
app-cooldown-body = { $account } har nått sin e-posttjänsts gräns. Nimbra försöker igen själv om { $time }.

## For screen readers: the main window's panes.

# The list of conversations beside the sidebar.
app-list-a11y = Konversationer
app-file-window-failed = Det gick inte att öppna filfönstret: { $error }
