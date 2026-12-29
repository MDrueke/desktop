# Testing Nimbra

```sh
cargo test
```

runs every unit test. They use sample data and `example.com` addresses, and never touch the network or a real
mailbox. `i18n::tests` checks every language against English (`locales/`): the same messages and `{ $variables }`,
each drawn without an error on macOS, Windows and Linux, and every `t!` key in the code present in English.

## User flows

`src/flow_tests.rs` plays what a user does, step by step, in the whole app: real clicks (found by role and name, as a
screen reader has them) and keys, against a mail server in memory, on the app's own clock. Each flow is played on an
IMAP account, a Gmail one, two accounts, one that loses its server, and some on one with very long names. Those in
`src/flow_troubles.rs` are what goes wrong: a server that refuses, has no room or loses its answer, a wrong address, a
sign-in that ended, no mail at all, a first load that fails. `src/flow_daily.rs` is where mail could be lost or go to
the wrong people (the bin, reply all, files, Send later, signing in again, a draft taken up again), and
`src/flow_more.rs` the rest of a day: mail that comes, Snooze, labels, several messages at once, accounts, Gatekeeper,
filters, templates, Spaces and Settings. `cargo test` checks them in English; to play them in every language, light and
dark in turn (English and French in both), and see them:

```sh
scripts/flows.sh           # plays them, draws every action, and compares with the approved pictures
scripts/flows.sh approve   # the last run's pictures are now the approved ones
scripts/flows.sh whole     # the same, sparing nothing: before a release (see below)
scripts/flows.sh fit       # which texts are cut, shortened or over another, in every language
scripts/flows.sh reply     # only the flows whose name has "reply"
scripts/flows.sh /en-US    # only in English
```

It needs no window and takes no focus: the pictures are drawn by the system's renderer into memory, on macOS and
Linux. The page to look at is `target/flows.noindex/index.html`, where changed pictures come first, with the one before.
The command ends with 1 when a flow failed, and with 2 when all passed but a picture changed, is new, or is no longer
made (a step or a flow taken out). `approve` refuses a run with a failure, or one stopped before its end.
The approved pictures stay on your machine, as fonts and GPUs differ. Emails in their own formatting and the rich editor
are web views, which these pictures do not have: messages show in the app's reader, and the editor as plain text.
Nothing slides (Reduce Motion is on), and what a picture shows of today or of this Mac is fixed (`flow_tests::playing`).
Each flow starts on 12 March 2024 at noon UTC, and `Flow::later` moves its clock on, so that a snooze or a scheduled
message comes due: code that asks for the time to act on it, or to show it, calls `when::now_ms` or `when::now_local`.
A menu that is a window of its own (Snooze, Send later) is only drawn once the flow goes in it (`Flow::in_menu`).

About 3,200 flows and 31,200 pictures take some twelve seconds on an M6, six at once, when nothing changed, and twenty when
half of them are new. A run that short spares what it knows already:

- A picture is only rendered when what the renderer is given for it (its scene) is not what the approved one was
  drawn from.
- A flow is played once for several languages: after each step, the app is put in each of them and drawn again. So
  what a language would change in how a step *acts* is not seen. The few flows where a text stays as it was first
  said (`ONE_LANGUAGE`) are played in each.
- Two pictures drawn from the same scenes in every language are twins: one is drawn in all of them, the other in one,
  unless the first changed.
- Text laid out by the system is kept between runs, by the fonts, the system and GPUI's patch.

`scripts/flows.sh whole` does none of the last three: each flow is launched in each language, and all is drawn.

An approved picture says that nothing moved, not that it was right the day it was approved. `scripts/flows.sh fit`
looks at the room of each text instead (`src/flow_fit.rs`), in the usual windows and in the smallest: cut off, out of
its button, over another text, or shortened with "…" where it is the app's own words. It does not see a text left with
no room at all, menus the system draws, nor web views.

Tooltips are looked at too, with no need to point at them: those of all that is drawn at each step are drawn in the
room worked out for them (`tooltip::fit`), and one whose words go out of its background is an error, in every
language with `fit` and in English in `cargo test`. What shows only under the pointer (a row's buttons) has its
tooltips looked at only in the flows that go there.

## Live tests

The IMAP and SMTP code is in [nimbra-core](https://github.com/nimbra-mail/core) now, with its live tests against
local Dovecot and Mailpit servers; its `docs/testing.md` has the setup.
