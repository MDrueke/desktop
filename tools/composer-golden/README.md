# composer-golden

Checks that the native message editor sends what the WebKit editor sends. Each case is
written in both editors of a debug build, on sample data (`NIMBRA_DEMO=1`), in a private
headless sway. The HTML each editor gives the composer is kept. `compare.js` shows both
in Chromium, as a recipient would see them, and lists the differences.

Nothing here touches a real mailbox, the keyring or your desktop: each run has its own
sway, `HOME` and clipboard.

## What it needs

- `sway`, `wtype`, `grim`, `wl-copy` (wl-clipboard)
- Node with `playwright-core`, and Chromium (`CHROMIUM` names another binary)
- The WPE libraries for the WebKit editor: `NIMBRA_WPE_DIR`, as for any build that has it
- A debug build. The two hooks it uses exist only in debug builds (`composer.rs`):
  - `NIMBRA_GOLDEN_LOAD`: a new message starts with this file's HTML, as a draft reopened.
  - `NIMBRA_GOLDEN_DUMP`: where the composer's HTML is written at each change.

## Running

```sh
cargo build --bin nimbra
cargo build --release --manifest-path tools/composer-golden/vptr/Cargo.toml
tools/composer-golden/run.py -j 3            # all cases, or name some
node tools/composer-golden/compare.js        # out/report.md
```

`run.py` writes `out/raw/CASE.EDITOR.html` (what is sent) and `out/shots/CASE.EDITOR.png`
(the window at the end). `compare.js` writes `out/report.md` and, for each case,
`out/compare/CASE.txt` (both readings) and `out/compare/CASE.png` (both renderings, side
by side).

Options: `--keep` keeps each run's folder with the app's log (`NIMBRA_EDITOR_DEBUG=1`
logs each key the native editor gets). `--pace` is the wait after each step,
`--startup` the wait for the app to start. `--no-reopen` skips the second phase.

## Cases

A case is a file of steps in `cases/`; `run.py`'s header lists the verbs. Three kinds:

- **Edits**: typed and clicked in a new message. Each is also **reopened**
  (`reopen-CASE`): what WebKit wrote is loaded into both editors again, as a draft written
  before the native editor was chosen.
- **Loads** (`load-*`): a draft from another client, opened and not changed.
- **Pastes** (`paste-*`): HTML put on the clipboard as `text/html`, then Ctrl+V.

The HTML in `cases/html/` is written to look like each client's markup. It was not
captured from those clients. To add a real paste, copy something in the source app and
then run:

```sh
wl-paste -t text/html > tools/composer-golden/cases/html/paste-NAME.html
printf 'paste paste-NAME.html\n' > tools/composer-golden/cases/paste-NAME.case
```

## Reading the report

Each line of a reading is a line of text as laid out at 560 px: quote bars (`|`), list
marker and depth, the gap above it, its left edge, and its text in runs with their style
(bold, italic, lines, colour, background, font, size, link). Arial 14 px, `#222` text is
the default and is not written. `NO TEXT` means an editor sent no text: the run failed, or the case
left the message empty (WebKit's undo takes back all the typing at once).

A difference is not always a native bug. The native editor sets font and size per
paragraph and folds them to the toolbar's choices, so a line with mixed fonts comes out
in one font. It also does not keep a `<div>`'s own borders and padding.
A paste drops the page's grey colours, its plain sans font and a heading's own size
(`html::pasted_look`), which WebKit's page keeps.

## How the input is made, and its limits

Keys go in with `wtype` and clicks with `vptr` (a small `zwlr_virtual_pointer` client in
`vptr/`). The headless sway has no keyboard of its own. While a run lasts, one `wtype`
that only waits holds a keyboard open. Without it, the window loses the keyboard focus
each time a `wtype` call ends. GPUI then counts the window as inactive, and WebKit's
page closes its link bar. Sway also drops the first key of each `wtype` call, so each
call starts with a Shift. After each step the runner waits until the app has written
nothing for 0.8 s, so that keys don't arrive while the app is still busy. A case that
still loses keys shows it in the report: text that runs together where a line break was
typed.
