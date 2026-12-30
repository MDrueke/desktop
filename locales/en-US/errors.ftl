# What the mail engine’s own errors say. What a server said is shown as it said it.

errors-offline = You’re offline. Nimbra will catch up when the connection is back.
# The mail server was reached but took too long to answer. { $host } is its name.
errors-no-answer = { $host } took too long to answer. Try again in a moment.
errors-signed-out = Your sign-in has expired
errors-rate-limited = Gmail is busy right now (too many requests). Try again in a minute.
# A JMAP request that waited too long for one of the account’s request slots: nothing
# was changed, and it is tried again by itself where it can be.
errors-busy = The mail server is busy. Try again in a moment.
# A move or label between a shared mailbox and the account's own (or another shared one).
errors-other-mailbox = Mail can’t be moved between a shared mailbox and another mailbox yet.
# Mail put into another account (Move to, Copy to). Message-ID is a header's name: it stays.
errors-no-message-id = This message has no Message-ID, so it can’t be put in another account.
errors-not-kept = The server took this message, but it is not in that folder.
# Gmail over IMAP with All Mail's Show in IMAP turned off: Done (or removing a label) had no copy to change.
errors-all-mail-hidden = Gmail can’t take mail out of a mailbox while All Mail is hidden from IMAP. In Gmail’s settings, under Labels, turn on Show in IMAP for All Mail.
# A Microsoft 365 shared mailbox Microsoft did not let the user open: no Full Access to it,
# or IMAP off for it (Microsoft gives the same answer for both). { $address } is its address.
errors-shared-mailbox-unavailable = Microsoft didn’t let you open { $address }. Check that you have Full Access to it and that IMAP is on for it (your admin can check both). A new permission can take up to an hour to work.
# Why a shared mailbox typed in Settings › Accounts was not added.
errors-shared-mailbox-not-an-address = That is not an email address.
errors-shared-mailbox-own-address = That is this account’s own address. Add a mailbox shared with it.
errors-shared-mailbox-already-there = That shared mailbox is already there.
errors-shared-mailbox-not-microsoft = Only a Microsoft account can open a shared mailbox this way.
# { $most } is how many shared mailboxes an account can open (10).
errors-shared-mailbox-too-many = An account can open at most { $most } shared mailboxes.
errors-shared-mailbox-no-id = Nimbra could not add it. Try again.
errors-may-have-arrived = Gmail’s answer did not arrive. Check your connection.
errors-too-large = This conversation is too large to open in Nimbra.
errors-draft-gone = That draft is no longer in Gmail.
# A password was refused where the provider takes only an app password. { $provider } is
# "apple" (iCloud) or "other"; { $name } is the provider’s name (Google, Yahoo, AOL).
errors-needs-app-password = { $provider ->
        [apple] iCloud needs an app-specific password here, not your Apple Account password.
       *[other] { $name } needs an app password here, not the account’s own password.
    }
errors-auth-failed = The server did not accept the user name or password.
errors-smtp-turned-off = Sign in to Microsoft again to send this account’s mail: its organization has turned off sending over SMTP.
errors-needs-full-access = Deleting permanently needs one more permission from Google.
errors-needs-consent = Sign in to Microsoft again to show the account's photo.
errors-alias-not-an-address = That is not an email address.
errors-alias-own-address = That is the account’s own address.
errors-alias-already-there = That address is already there.
# A background request stopped because what started it was paused.
errors-held = a background request gave way
