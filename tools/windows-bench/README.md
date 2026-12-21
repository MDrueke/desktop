# Nimbra daily for Windows, and its timing script

`nimbra.exe` here is the fork's `daily` branch: the email view and the message editor can
each be WebView2 or drawn by Nimbra itself (Blitz for emails, Nimbra's own editor).

## Run it

`nimbra.exe` is the whole app: no installer is needed. WebView2 comes with Windows 10 and 11.

1. Quit any Nimbra already running, also from its tray icon: Windows runs one per user.
2. Start `nimbra.exe`. It uses the same settings and accounts as an installed Nimbra
   (`%APPDATA%\Nimbra`, `%LOCALAPPDATA%\Nimbra`).
3. Settings › Reading › Email renderer: WebView2 or Blitz. Settings › Composing › Message
   editor: WebView2 or Nimbra. Both take effect at once (the editor at the next message).

Nimbra's own editor checks spelling with Windows' own checker: in the app's language if
Windows has it (Settings › Time & language › Language & region), else in Windows' own, and
with the words added to Windows' dictionary.

Not in this build: Google and Microsoft sign-in (the release's own sign-in clients are not
in the fork's build), so add accounts by IMAP; updates (it never updates itself, and an
installed release's update does not replace it).

To try something without your mail: `$env:NIMBRA_DEMO=1; .\nimbra.exe` opens the sample
mailbox. `NIMBRA_HTML` (`webview` or `blitz`) and `NIMBRA_EDITOR` (`webview` or `native`)
override the settings for one run.

## Time it

In PowerShell, in this folder:

```powershell
powershell -ExecutionPolicy Bypass -File .\bench.ps1            # 3 runs of each combination
powershell -ExecutionPolicy Bypass -File .\bench.ps1 -Runs 5
```

Each run starts Nimbra on the sample mailbox with empty settings in a temporary folder:
your own Nimbra's data is neither read nor changed. Its windows come and go for some
minutes; leave the PC alone meanwhile. The sample's conversations show emails from
`mails\` (MIT and Apache templates from `tests/blitz-corpus`) and one long one made of ten.

The app times itself (`src/bench.rs`), in milliseconds:

| column | from | to |
|---|---|---|
| first | the app's start | the first conversation's email ready to show |
| next, prev | J / K | the next or previous conversation's email ready |
| reply 1st, reply | Reply | the editor showing the reply (1st: the editor is made) |
| unfold 1st, unfold | the quote's ••• | the quote shown (Nimbra's editor only) |

The script adds the processes (nimbra.exe and WebView2's), their private memory and
working set with the reply open, and their CPU time over the whole run.

What "ready to show" means differs, and favours WebView2: Blitz's email counts once its
first tiles are drawn, while WebView2 draws itself out of the app's sight, so its email
counts once loaded, before its pixels are on the screen.

Results go to `results-<date>\`: `summary.csv` (the medians), `runs.jsonl` (every step of
every run) and `machine.json` (CPU, GPU, Windows and WebView2 versions).
