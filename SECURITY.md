# Security policy

Nimbra holds your mail, your sign-ins and your passwords, so we take security reports seriously. Thanks for helping
keep it safe.

## Supported versions

| Version | Fixes |
| --- | --- |
| The latest release | ✅ |
| `main` | ✅ |
| Anything older | ❌ Update first |

If you're on an older version, update and check the problem is still there before you report it.

## Verifying a download

Every release is built from its tag by GitHub Actions, on Blacksmith's runners, and each file carries a build attestation:

```sh
gh attestation verify Nimbra-0.2.0.dmg --repo nimbra-mail/desktop
```

prints the workflow, commit and tag it was built from. The Mac app is also signed with Nimbra's Developer ID (team
`62TSR9B3L6`) and notarized by Apple, and the app installs an update only when all of that checks out.
[Releasing](docs/releasing.md#verifying-a-download) has the details.

## Reporting a vulnerability

**Please don't open a public issue, discussion or pull request for a security problem.**

Report it privately through GitHub: [Report a vulnerability](https://github.com/nimbra-mail/desktop/security/advisories/new)
(the repository's **Security** tab › **Report a vulnerability**). The report stays private between you, the
maintainers and anyone we invite to help fix it.

Please include:

- what an attacker can do, and what they need first (an email they send you, a network they control, local access…);
- the steps to reproduce it, and a proof of concept if you have one (a crafted `.eml` is ideal);
- the Nimbra version (Settings › About) and your system and its version;
- anything you've already found about the cause.

## What to expect

Nimbra is a small project, so these are aims rather than promises:

- We confirm we've received your report within a week.
- We tell you whether we can reproduce it and how serious we think it is, and keep you posted while we fix it.
- We aim to ship a fix for a confirmed serious problem within 30 days, usually much sooner.
- When the fix is out, we publish a GitHub Security Advisory and credit you by name, unless you'd rather we didn't.

Please give us a reasonable chance to ship a fix before you publish anything, and tell us when you plan to.

## Scope

In scope:

- **Untrusted email.** Anything a received message can do: script or style execution, escaping the reader's
  sanitising or the original view's content security policy, loading remote content when it shouldn't, navigating
  or opening links by itself, reading local files.
- **Secrets.** Sign-ins, refresh tokens and passwords leaving the Keychain, or being logged or written to disk.
- **The local store.** Reading the encrypted mail store (`~/Library/Application Support/Nimbra/store`) without the
  Keychain key, or anything written there in the clear.
- **Sign-in.** The Google and Microsoft OAuth flows (PKCE, the loopback redirect), and taking over another account.
- **Transport.** IMAP and SMTP connections without certificate checks, or downgraded to plain text.
- **Sending.** Mail sent without the user pressing Send, to the wrong recipients, or from the wrong account.

Elsewhere:

- A bug in GPUI, WebKit, rustls or another dependency belongs to that project; report it there. If Nimbra hasn't
  picked up a published fix yet, that's ours, so tell us.
- Not counted: attacks that need someone who already controls your Mac or your unlocked account, social
  engineering, and missing hardening with no real way to attack it.

## Safe harbor

We won't take legal action against you, or ask anyone else to, for security research done in good faith under this
policy. Good faith means you test only against your own accounts, devices and data, don't keep or share data that
isn't yours, and give us a reasonable chance to fix the problem before you publish anything.

If you're not sure whether something is allowed, ask us in your report first.
