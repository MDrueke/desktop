# Assistants

Nimbra can be used from AI assistants that speak [MCP](https://modelcontextprotocol.io),
such as Claude Desktop, Claude Code, Cursor and VS Code. They can search and read your
mail, sort it, and write drafts in it. Nimbra decides what they reach, and nothing is sent
without your yes in Nimbra.

- [Turning it on](#turning-it-on)
- [What each account allows](#what-each-account-allows)
- [Connecting an assistant](#connecting-an-assistant)
- [Your own drafts](#your-own-drafts)
- [Sending](#sending)
- [The tools](#the-tools)
- [How it works](#how-it-works)
- [Safety](#safety)

## Turning it on

**Settings › Assistants MCP › Let assistants use Nimbra.** It is off until you turn it on. Even
then, no account shares anything until you choose its level.

The first time an assistant connects, Nimbra asks whether to allow it, by name ("Claude",
"Cursor"). **Assistants you answered** lists your answers, and **Forget** asks again next time.

## What each account allows

Each level includes the ones before it.

| Level  | The assistant can                                                             |
| ------ | ----------------------------------------------------------------------------- |
| Off    | Nothing. It doesn't see the account at all.                                   |
| Read   | List mailboxes and threads, search, read threads and their attachments, and see which email you have open. |
| Triage | Also archive, trash, star and mark threads or single messages read or unread, report threads as spam or not spam, and add or remove the account's labels. |
| Drafts | Also write drafts, and change or delete the drafts it wrote, until you schedule them, and [suggest changes](#your-own-drafts) to one you wrote. |
| Send   | Also ask you to send a draft it wrote (see [Sending](#sending)).              |

A tool that no account's level allows isn't offered to assistants at all. Assistants can
never delete mail for good, make, rename or delete labels, see your sign-ins, or change
what they may do. Filters, smart mailboxes and [some settings](#setting-nimbra-up) change
only after Nimbra shows you the change and you say yes.

## Connecting an assistant

**Settings › Assistants MCP › Connect an assistant:**

- **Claude Desktop** and **Cursor:** **Connect** adds Nimbra to the app's settings
  (`claude_desktop_config.json`, `~/.cursor/mcp.json`), keeping everything else there.
  Restart the app.
- **Claude Code:** **Copy command** copies
  `claude mcp add --scope user nimbra -- <path to nimbra-mcp>`; run it in a terminal. The
  Claude Code plugin in `assistants/claude-code` does the same:
  `/plugin marketplace add nimbra-mail/desktop`, then `/plugin install nimbra@nimbra`.
- **Any other app:** **Copy command** copies the helper's command: give it to the app as a
  local (stdio) MCP server.

The helper is `nimbra-mcp`, installed with Nimbra: `Nimbra.app/Contents/MacOS/nimbra-mcp`
on a Mac, beside `nimbra` on Linux (`<AppImage> --mcp` for an AppImage), beside
`nimbra.exe` on Windows.
`scripts/mcpb.sh` packs it as a Claude Desktop extension (`.mcpb`).

Nimbra must be running; the helper starts it in the background when it isn't.

## Your own drafts

Ask an assistant to tighten a draft you wrote, or to finish it. It reads the draft
(`read_user_draft`) and sends back the text as it would be (`suggest_draft_changes`). The
first time for each draft, Nimbra asks whether that assistant may; a yes lasts until you quit
Nimbra. The draft then opens in the composer with what differs marked, as writing help marks
its changes: go through them, **Accept** or **Reject**.

- Until you accept, none of it is in your draft: what is saved, also as you close the
  message, is your own text. **Send** waits until you have answered.
- If the draft says something else than what the assistant read, nothing is shown and it is
  told to read it again. After your yes it reads what you have typed until then, saved or not.
- Rejected, or accepted and then undone, your text is back as it was.
- It only changes the text: not the people, the subject, the files or your signature. Links it
  makes up are left out.

The changes need Nimbra's formatted editor. Without it, the assistant is told to say them in
words.

## Sending

`send_draft` never sends by itself. Nimbra shows you the whole message: its subject, who
it's to and from, the files and the text, with a warning for anyone you have never written
to as far as Nimbra knows. Only **Send** there sends it. **Edit** opens it in the composer
instead, to change and send yourself; the assistant hears it wasn't sent. If you don't
answer within five minutes, nothing is sent. A message that can't be sent stays in Drafts.

On a Mac this is a small window over the app you are in, also in full screen: Nimbra's own
window doesn't come forward. It takes the keyboard only when you have just pressed
**Send** in the conversation: Esc cancels, and Tab goes to a button for Return to press, so a
Return you were typing elsewhere never sends. After a yes it counts down your undo delay
(**Settings › Composing**), and **Undo send** there, or `Z` in Nimbra, keeps the message in
Drafts. On Windows and Linux Nimbra comes forward and asks in its main window.

## Setting Nimbra up

Ask for it in words: "make a smart mailbox with everything sent to news@example.com", or "use
the dark theme and mark mail read by hand". Nimbra shows you each change, and only your yes
makes it. If you don't answer within five minutes, nothing changes.

An assistant can also read your settings as JSON and ask to change several at once
(`change_settings_json`). You see every change, what it is now and what it would be, and one yes
makes them all; a no, closing the question or five minutes without an answer changes nothing. What
the assistant may do is checked again when you say yes. A value Nimbra can't use is refused before
you are asked. If you keep [your settings in a file](guide.md#the-settings-file), the change is
written there too.

What an assistant can read there and ask to change:

- The theme, its colors and your own custom ones, darkened emails, contrast, the interface size,
  the text size, scrollbars, the language, and on a Mac the app icon.
- The list: density, separation, reading pane, starred first, account colors, unread mail standing
  out, two-line preview, column titles, checkboxes, words on the toolbar, mailbox names, star or
  flag, notes under rows and their color, conversations or single emails, the same email shown
  once, grouping by sender, and Inbox Zero.
- The layout presets (Nimbra, Gmail, Apple Mail and Outlook), each with all it sets: "lay Nimbra
  out like Outlook" is one question, with every change in it.
- The sidebar: whether it is hidden, which of the standard mailboxes it hides, its section titles
  and the Space switcher.
- Reading and writing: when mail is marked read, message order, the subject on its own line,
  formatted or plain emails, where attachments show and whether with thumbnails, what Space does, quoting in replies, marking
  done after an answer, and writing in a window of its own.
- How often mail is checked, and the count on the app icon.
- Swipes and keyboard shortcuts. A key another action has moves, and you are shown both; a key one
  of your quick actions has is refused.

What it can't read there or change, as it guards you or could name people, accounts, servers or
folders: accounts, Spaces, signatures, templates, filters, notes, color rules, quick actions,
remote pictures and the senders you load them from, senders' pictures, the undo delay, the
attachment reminder, notifications, updates, the tray, where files are saved, how much mail is
kept, AI, and what assistants may do. Smart mailboxes have [tools](#the-tools) of their own.

Smart mailboxes and settings belong to no account: reading them needs an account at Read, and
changing them one at Triage. A smart mailbox that names an account assistants can't see is
left out of what they are told.

## The tools

Accounts are named by their email address.

| Tool               | Level  | What it does                                                    |
| ------------------ | ------ | --------------------------------------------------------------- |
| `list_accounts`    | Read   | The accounts assistants may use, and their levels.              |
| `list_mailboxes`   | Read   | Standard mailboxes and the account's labels, folders or tags.   |
| `list_threads`     | Read   | A page of a mailbox, newest first, with a cursor. A thread whose latest message was never sent has `latest_is_draft` true, here and in `search_threads`. |
| `search_threads`   | Read   | Gmail-style search in one account or every readable one.        |
| `read_thread`      | Read   | A thread's messages as plain text, quoted history left out. One that was written but never sent has `draft` true. |
| `get_open`         | Read   | The conversation you have open in Nimbra, and the ones picked in the list ([The email you have open](#the-email-you-have-open)). |
| `read_link`        | Read   | The thread of the email a link names ([Links](#links-to-an-email)), from whichever allowed account has it. |
| `list_attachments` | Read   | Names, types and sizes of a thread's files.                     |
| `get_attachment`   | Read   | Small text and pictures inline; larger files saved (up to 50 MB). |
| `search_files`     | Read   | Files you've sent and received, by name, kind and sender, from the mail kept on this computer. |
| `search_notes`     | Read   | Your private notes on conversations, by words or all of them.   |
| `list_filters`     | Read   | The account's filters (Settings › Filters): each a search and what it does to new mail. |
| `show_mail`        | Read   | Shows emails in the conversation, grouped as your request needs ([Emails in the conversation](#emails-in-the-conversation)). |
| `change_threads`   | Triage | Archive, unarchive, trash, untrash, spam, not spam, star, unstar, read, unread. |
| `change_messages`  | Triage | Trash, untrash, star, unstar, read or unread single messages of a thread. |
| `label_threads`    | Triage | Adds one of the account's labels to threads, or removes it ([Labels](#labels)). |
| `snooze_threads`   | Triage | Snoozes threads until a time, or one of Nimbra's own (`tomorrow_morning`…), or cancels their snooze and puts them back in the inbox. |
| `set_note`         | Triage | Writes your private note on a conversation, or removes it.      |
| `create_filter`    | Triage | Makes a filter for new mail from now on: archive, mark read, star, add a label, move to a folder, or trash. Asks you first. |
| `delete_filter`    | Triage | Deletes one of the account's filters. Asks you first.           |
| `list_smart_mailboxes` | Read | Your smart mailboxes and their conditions.                     |
| `create_smart_mailbox`, `update_smart_mailbox`, `delete_smart_mailbox` | Triage | Makes, changes or deletes a smart mailbox. Asks you first. |
| `list_settings`    | Read   | The settings `change_setting` can change, and their values ([Setting Nimbra up](#setting-nimbra-up)). |
| `change_setting`   | Triage | Changes one of them. Asks you first.                            |
| `read_settings_json` | Read | The settings an assistant may change, as JSON.                   |
| `change_settings_json` | Triage | Changes several of them at once. Asks you first, about all of them together. |
| `set_sender_category` | Triage | Puts a sender's mail in an inbox category from now on, or back to automatic. On a Gmail account, only with **Sort on Gmail too** turned on. |
| `create_draft`     | Drafts | A new message, reply, reply-all or forward, as the composer makes it, with files ([Files](#files)). |
| `read_draft`       | Drafts | A draft it wrote, as it is now: you may have changed it since. Says when it is scheduled or gone. |
| `update_draft`     | Drafts | Changes a draft it wrote, and adds or takes off its files.      |
| `delete_draft`     | Drafts | Deletes a draft it wrote.                                       |
| `read_user_draft`  | Drafts | The draft in a thread, also one you wrote ([Your own drafts](#your-own-drafts)). |
| `suggest_draft_changes` | Drafts | Marks changes to a draft you wrote, for you to accept or reject. Asks you first, once for each draft. |
| `send_draft`       | Send   | Asks you to send a draft it wrote.                              |

The two views below have tools of their own, for their buttons. Nimbra lists them only to
apps that show views, marked as the view's, and refuses them to any other. Keeping them from
the assistant is then up to that app: what protects you is that they only show something, or
open Nimbra's question, which you alone answer.

| Tool               | Level  | What it does                                                    |
| ------------------ | ------ | --------------------------------------------------------------- |
| `open_file`        | Read   | Opens a file with Quick Look (on a Mac only).                   |
| `open_nimbra`      | Read   | Brings Nimbra in front (**Open Nimbra**).                       |
| `ask_to_change`, `change_answer` | Triage | Opens Nimbra's question about emails (on a Mac only), then says what you answered. |
| `find_lists`       | Triage | Which emails are from a list Nimbra can take you off.           |
| `open_draft`       | Drafts | Opens the draft in Nimbra's composer, with your changes.        |
| `ask_to_delete`    | Drafts | Opens Nimbra's question about deleting the draft.               |
| `ask_to_send`      | Send   | Opens Nimbra's question about sending the draft.                |
| `send_answer`      | Drafts | What you answered to the last two, and what became of the message. |

## Emails in the conversation

Ask an assistant what matters in your mail, for your energy invoices of this autumn or where
a contract stands. In apps that show views
([MCP Apps](https://modelcontextprotocol.io/extensions/apps/overview)), the answer is a list
in the conversation: the emails, in groups that suit what you asked, each with the note or
the figure that matters. Open one to read it, or, on a Mac, its file to see it with Quick
Look. Archive or snooze it, each with an Undo. **Reply** asks the assistant for a draft. Elsewhere, the
assistant tells you the same in words.

A blue dot marks unread mail. With several accounts, **All** shows them together, each email
with the name and the color of its mailbox in Nimbra, and a tab shows one alone. The last
line names who the rest is from (newsletters, notifications): click it to see each email,
archive it, or **Unsubscribe** where the list takes you off without a page to open. When
people who write to you for the first time wait in Gatekeeper, they have a section of their own with
**Accept** and **Block**, and Nimbra's warning when their mail looks like a scam.

Unsubscribe, Accept and Block ask you in Nimbra's small window, so an assistant can't do
them for you. In T3 Code, Archive and Snooze ask there too, in place of that app's own
question. That window is there only on a Mac for now: on Windows and Linux the list has no
Unsubscribe, Accept, Block or button to open a file (do those in Nimbra), and Archive and
Snooze work at once, with their Undo, in every app.

The views speak Nimbra's language (**Settings › General › Language**).

The assistant chooses the emails and writes the titles, notes and figures: check a figure
that matters in the email or its file, a click away. Nimbra takes the senders, dates and
file names from the mail itself. Nimbra must be running to bring snoozed mail back.

## The draft

In the same apps, a draft an assistant writes shows in the conversation as a message you can
change there: the people it goes to, its subject and its text. What you change stays
in the conversation until you send or open it, and the assistant is told. If the draft changed elsewhere in the
meantime, you choose which version to keep. **Nimbra's icon** goes on in Nimbra's composer with
your changes. **Send** is there on accounts at the Send level: it shows the message as you
changed it in Nimbra, which asks you as for any send ([Sending](#sending)). Until your yes
nothing is saved or sent. After it, the draft shows as on its way until your undo delay is
over; press Undo in Nimbra and it is a draft to change again. **Discard draft** asks in
Nimbra the same way.

On a phone (T3 Code driving your computer, for one), both views are only read: the emails and
the draft show, with nothing to press that would act on the computer or ask there. Send the
draft from Nimbra on your computer.

The two views (`src/mcp/mail.html`, `src/mcp/draft.html`) load nothing from the network and
can do only what the account's level allows. `scripts/assistant-demo.sh` is the same server
on a made-up mailbox, to try them in an assistant without any real mail.

## Labels

`label_threads` adds or removes a label the account already has, by its id from
`list_mailboxes`; it never makes, renames or deletes one, and never takes inbox, trash or
another standard mailbox (`change_threads` archives and trashes). On Gmail a conversation
carries any number of labels. On other accounts (Microsoft, iCloud and other IMAP servers)
a label is a folder: adding it copies the conversation into that folder, and removing it
takes it out of there (to Archive if it was in no other folder). On IMAP accounts that
keep tags (iCloud and Zoho Mail among them), a tag (kind tag in list_mailboxes) is added or removed without moving the
conversation. Where the server keeps each message in one folder (Zoho, Proton Mail
Bridge's folders), adding it moves the conversation out of the inbox, and removing it
moves it back.

## Links to an email

Every thread and message an assistant reads carries its `link` (`nimbra://message/…`), the
link **Copy Nimbra link** gives in Nimbra: the email's Message-ID, so it holds through moves
between folders and on every device. An assistant can put it in a to-do or an issue it
writes, and clicking it opens the email in Nimbra. `read_link` takes a link you paste and
reads that email's thread from whichever account you allowed has it: Nimbra asks each
readable account in turn, its server for older mail, and stops at the first that has it.
A link names an email and nothing else, so `read_link` only reads.

## The email you have open

`get_open` tells an assistant what you're looking at in Nimbra, so "summarize this",
"reply to this email" or "archive these" need no search or link. It names the
conversation open in the Nimbra window you used last (a message window of its own, or the
reader beside the list), and the conversations picked in the list when two or more are,
by account, thread id and subject; the assistant reads them with `read_thread`.

It answers for the moment it's asked, and nothing else: Nimbra never tells an assistant
what you open as you go, and keeps no history of it. A conversation in an account that
doesn't allow reading is left out without being named, and when nothing is open the
assistant is told to ask you which email you mean.

## Files

A draft can carry files of three kinds:

- **From your mail:** a file of the same account, named by its thread, message and
  attachment id (as `list_attachments` gives them). A forward carries its message's files
  already.
- **Written by the assistant:** a small text file (up to 1 MB) of plain data only, ending
  in `.txt .md .csv .tsv .json .xml .yaml .yml .ics` or `.vcf`. Nothing that runs or
  renders where it's opened (scripts, web pages, programs).
- **On your computer:** a file of any kind (a PDF, a photo…) named by its whole path, such
  as `~/Documents/report.pdf`, only where you allow it.

**Settings › Assistants MCP › Files on this Mac** (this PC, this computer) chooses which:

| Choice        | An assistant can attach                                                    |
| ------------- | -------------------------------------------------------------------------- |
| None          | No file from your computer. This is the default.                           |
| Choose folder | Files in the folder you pick and the folders in it.                        |
| Any file      | Any file you can open, except the places below. Settings warns you first. |

Whatever you choose, Nimbra never attaches hidden files or files in hidden folders (such
as `~/.ssh` or `.env`), Nimbra's own folders, and with **Any file** what the system and
apps keep for themselves: `~/Library` on a Mac (but iCloud Drive and the drives in
`~/Library/CloudStorage`), `AppData` on Windows, and the system's folders (`/etc`,
`/proc`…). A path is resolved before it's checked, so a link or `..` can't lead out of the
folder you chose. When an assistant asks for a file you don't allow, Nimbra tells it why
and where you'd change it, so it can tell you.

The assistant gets the file's name back, never its content. The choice is kept in the
encrypted record with each account's level, so another program can't widen it. Each file
an assistant took from your computer is in **Recent activity**, by its path.

A call adds at most 10 files, and a draft's files come to at most 25 MB. The send sheet
lists every file before anything goes out.

Search takes `from: to: cc: bcc: subject: is:unread is:read is:starred has:attachment
newer_than: older_than: list: deliveredto: larger: smaller:`, `+word`, words, and `( )` or
`{ }` around several everywhere; `label:`, `in:`, `before:`, `after:` and `OR`
on Gmail, and `label:` also finds a tag on IMAP accounts that keep tags.

## How it works

The app is the MCP server (`src/mcp/`, the official Rust SDK `rmcp`, protocol 2026-07-28
with older clients still served). An assistant starts `nimbra-mcp` (`src/bin/`, std only),
which passes MCP's bytes to the running app over a socket only you can use:
`~/Library/Application Support/Nimbra/mcp.sock` (mode 600) on a Mac,
`$XDG_RUNTIME_DIR/com.riangle.nimbra/mcp` on Linux, the named pipe
`\\.\pipe\Nimbra.MCP.<user>` (your account alone) on Windows. So the engine keeps one
owner: the app's sign-ins, connections and encrypted stores, never a second process's, and
no other program can reach the server through the network.

On a Mac signed by Nimbra's team, the app serves only a helper signed by that team as
`com.riangle.nimbra.mcp`, checked by the connection's audit token. Levels, the assistants
you answered and the activity log are in an encrypted store of their own (`mcp`), whose key
only Nimbra gets from the keychain; the on switch is `assistants.json` in the data folder.

## Safety

Every email is written by its sender and can try to give an assistant instructions (a
"prompt injection"). Nimbra limits what that can do:

- Mail reaches assistants as plain text inside an `untrusted` marker. Links name only their
  site, never the address; pictures are their description; hidden characters are removed.
- An assistant reaches only the accounts and levels you chose, and changes only its own
  drafts. In yours it can only suggest, once you said it may, and you accept each change.
  One you schedule leaves as you left it: the assistant can't change, delete or send
  it until you cancel that.
- Sending always waits for you, in Nimbra's window, which an assistant can't answer for you.
- Calls are limited per account and minute, so your own mail keeps up (Gmail's quota is
  shared).
- **Recent activity** in Settings › Assistants MCP shows the latest calls, and **All
  activity** every one, with the assistant, what it did, the account and whether it was
  allowed, never a message's text. **Clear** there empties it.

Mail an assistant reads goes to that assistant's provider, under its terms. Give each
account only the level you need.
