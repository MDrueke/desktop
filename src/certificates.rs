//! S/MIME in the app: which accounts have a certificate (read from the keychain once, off
//! the main thread), what a new message starts asking for, importing and removing one, and
//! what a message's signature and encryption look like in the reader.

use gpui::{AnyElement, Context, SharedString, prelude::*};

use super::Nimbra;
use crate::smime::{self, Certificate, Encryption, Protection, Scheme, Security, Verdict};
use crate::theme::Theme;
use crate::ui::{Press, icon_button, tip};

impl Nimbra {
    /// Reads every account's certificate and OpenPGP key in the background (the keychain
    /// may be slow to answer the first time), then shows what depends on them.
    pub(super) fn load_certificates(&mut self, cx: &mut Context<Self>) {
        let accounts: Vec<String> = self
            .settings
            .accounts
            .iter()
            .map(|a| a.id.clone())
            .collect();
        cx.spawn(async move |this, cx| {
            let found = cx
                .background_executor()
                .spawn(async move {
                    let certificates = accounts
                        .iter()
                        .filter_map(|id| Some((id.clone(), smime::certificate(id).ok()??)))
                        .collect::<Vec<_>>();
                    (certificates, super::openpgp_keys::read_openpgp(&accounts))
                })
                .await;
            this.update(cx, |this, cx| {
                let (certificates, openpgp) = found;
                this.certificates = certificates.into_iter().collect();
                this.openpgp_read(openpgp);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// `account`'s certificate, when it has one on this device.
    pub(super) fn certificate_of(&self, account: &str) -> Option<&Certificate> {
        self.certificates.get(account)
    }

    /// What a new message from `account` starts asking for: its defaults, while it has a
    /// certificate or an OpenPGP key, in the standard it uses (`scheme_for`).
    pub(super) fn new_protection(&self, account: &str) -> Protection {
        match self.scheme_for(account) {
            Some(scheme) => Protection {
                scheme,
                ..self.default_protection(account)
            },
            None => Protection::default(),
        }
    }

    /// `account` has a new certificate (`smime::import` took it).
    pub(super) fn certificate_imported(
        &mut self,
        account: String,
        certificate: Certificate,
        cx: &mut Context<Self>,
    ) {
        self.certificates.insert(account, certificate);
        cx.notify();
    }

    /// Forgets `account`'s certificate (in the background: the keychain), and its
    /// defaults with it.
    pub(super) fn remove_certificate(&mut self, account: &str, cx: &mut Context<Self>) {
        let gone = account.to_string();
        cx.background_executor()
            .spawn(async move { smime::remove(&gone) })
            .detach();
        self.certificates.remove(account);
        // With one standard left, there is nothing to choose between.
        let forgot = self.settings.set_scheme_of(account, None);
        if self.settings.set_smime_of(account, Protection::default()) || forgot {
            self.save_settings(cx);
        }
        cx.notify();
    }
}

impl Nimbra {
    /// The composer's switches, beside the paperclip: Sign and Encrypt, while its account
    /// has a certificate or an OpenPGP key here (or the draft asks for either, so it can be
    /// turned off), in the standard the message uses; with OpenPGP, Attach my public key.
    pub(super) fn protection_switches(
        &self,
        t: &Theme,
        protection: Protection,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let account = self
            .compose_from()
            .unwrap_or_else(|| self.account_id.clone());
        if self.scheme_for(&account).is_none() && !protection.any() {
            return Vec::new();
        }
        let scheme = if protection.any() {
            protection.scheme
        } else {
            self.scheme_for(&account).unwrap_or_default()
        };
        let openpgp = scheme == crate::smime::Scheme::OpenPgp;
        // A switch for a screen reader, named by what it does ("Sign"), on or off as its
        // state; the tooltip says it in words for the eye.
        let switch =
            |id: &'static str, glyph: &str, on: bool, name: SharedString, tooltip: SharedString| {
                icon_button(t, glyph)
                    .id(id)
                    .role(gpui::Role::Switch)
                    .aria_label(name)
                    .aria_toggled(if on {
                        gpui::Toggled::True
                    } else {
                        gpui::Toggled::False
                    })
                    .press(t)
                    .when(on, |d| d.bg(t.selected))
                    .tooltip(tip(t.dark, tooltip, ""))
            };
        let (sign, signed) = if openpgp {
            (t!("compose-openpgp-sign"), t!("compose-openpgp-signed"))
        } else {
            (t!("compose-smime-sign"), t!("compose-smime-signed"))
        };
        let mut switches = vec![
            switch(
                "compose-sign",
                "badge-check",
                protection.sign,
                sign.clone(),
                if protection.sign { signed } else { sign },
            )
            .on_click(cx.listener(|this, _, _, cx| this.toggle_protection(|p| p.sign ^= true, cx)))
            .into_any_element(),
            switch(
                "compose-encrypt",
                "lock",
                protection.encrypt,
                t!("compose-smime-encrypt"),
                if protection.encrypt {
                    t!("compose-smime-encrypted")
                } else {
                    t!("compose-smime-encrypt")
                },
            )
            .on_click(
                cx.listener(|this, _, _, cx| this.toggle_protection(|p| p.encrypt ^= true, cx)),
            )
            .into_any_element(),
        ];
        if openpgp && self.openpgp_key_of(&account).is_some() {
            let attached = self.public_key_attached();
            let name = if attached {
                t!("compose-openpgp-key-attached")
            } else {
                t!("compose-openpgp-attach-key")
            };
            switches.push(
                switch("compose-attach-key", "key", attached, name.clone(), name)
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_public_key(cx)))
                    .into_any_element(),
            );
        }
        switches
    }

    /// Turns one of the composer's S/MIME switches; the draft is saved again with it.
    fn toggle_protection(&mut self, change: impl FnOnce(&mut Protection), cx: &mut Context<Self>) {
        let account = self
            .compose_from()
            .unwrap_or_else(|| self.account_id.clone());
        let scheme = self.scheme_for(&account);
        let Some(composer) = &mut self.compose else {
            return;
        };
        // Asking for nothing yet, it asks in the account's standard.
        if !composer.protection.any()
            && let Some(scheme) = scheme
        {
            composer.protection.scheme = scheme;
        }
        change(&mut composer.protection);
        composer.error = None;
        composer.missing_keys = Default::default();
        composer.edits += 1;
        composer.saved = false;
        cx.notify();
    }

    /// Why the composer's message cannot go as it asks, before it is queued: no
    /// certificate (or OpenPGP key) for its account here, or a recipient with none to
    /// encrypt to. Blocking (keychain, disk; small).
    pub(super) fn protection_problem(
        &mut self,
        account: &str,
        outgoing: &crate::mail::Outgoing,
    ) -> Option<SharedString> {
        let protection = outgoing.protection;
        if !protection.any() {
            return None;
        }
        if protection.scheme == crate::smime::Scheme::OpenPgp {
            return self.openpgp_problem(account, outgoing);
        }
        if self.certificate_of(account).is_none() {
            return Some(t!("compose-smime-no-certificate"));
        }
        if !protection.encrypt {
            return None;
        }
        let (to, cc, bcc) = outgoing.recipients().ok()?;
        let recipients: Vec<String> = to.into_iter().chain(cc).chain(bcc).collect();
        let missing = smime::missing_certificates(&recipients);
        (!missing.is_empty()).then(|| {
            t!(
                "compose-smime-missing",
                addresses = missing.join(", "),
                count = missing.len()
            )
        })
    }
}

/// A message's S/MIME seal, right after its sender's name (which it never pushes out of
/// the line): a badge for a signature, a lock for encryption alone, in the verdict's
/// colour, with what it means and whose certificate it is in its tooltip. `None` for mail
/// without either.
pub(super) fn security_seal(t: &Theme, security: &Security, index: usize) -> Option<AnyElement> {
    let shown = shown(security, t)?;
    let glyph = if security.signature.is_some() {
        "badge-check"
    } else {
        "lock"
    };
    Some(
        gpui::div()
            .id(("smime", index))
            // What the seal means, and whose certificate, for a screen reader.
            .role(gpui::Role::Image)
            .aria_label(shown.label.clone())
            .aria_description(crate::a11y::spoken_lines(&shown.spoken()))
            .flex()
            .flex_none()
            .items_center()
            .child(crate::ui::icon(glyph, 15., shown.tone))
            .tooltip(crate::tooltip::card(
                t.dark,
                crate::tooltip::Card {
                    title: shown.label,
                    detail: shown.detail,
                    about: shown.signer,
                },
            ))
            .into_any_element(),
    )
}

/// How a message's S/MIME status is shown: a word, its colour, what it means, and who
/// signed it (`signer_lines`).
struct Shown {
    label: SharedString,
    tone: gpui::Hsla,
    detail: SharedString,
    signer: Vec<SharedString>,
}

impl Shown {
    /// What it means and who signed it, for a screen reader.
    fn spoken(&self) -> String {
        let mut lines = vec![self.detail.as_ref()];
        lines.extend(self.signer.iter().map(|line| line.as_ref()));
        lines.join("\n")
    }
}

/// What a message's header shows of its signature and encryption, if it had any: the
/// signature's verdict first (it says who), else the encryption.
fn shown(security: &Security, t: &Theme) -> Option<Shown> {
    let encrypted = security.encryption == Encryption::Decrypted;
    let openpgp = security.scheme == Scheme::OpenPgp;
    if let Some(signature) = &security.signature {
        let signer = signature.signer.as_ref();
        let (label, tone) = match (signature.verdict, encrypted) {
            (Verdict::Trusted, true) => (t!("reading-smime-signed-encrypted"), t.mint),
            (Verdict::Trusted, false) => (t!("reading-smime-signed"), t.mint),
            // OpenPGP: a good signature by a key nobody vouched for, as every key is at
            // first (no authority): signed, the key not compared yet.
            (Verdict::Untrusted, _) if openpgp => (t!("reading-openpgp-unverified"), t.amber),
            (Verdict::Untrusted, _) => (t!("reading-smime-unverified"), t.amber),
            (Verdict::Mismatch, _) => (t!("reading-smime-mismatch"), t.rose),
            (Verdict::Invalid, _) => (t!("reading-smime-invalid"), t.rose),
        };
        let why = match (signature.verdict, openpgp) {
            (Verdict::Trusted, false) => t!("reading-smime-trusted-detail"),
            (Verdict::Trusted, true) => t!("reading-openpgp-trusted-detail"),
            (Verdict::Untrusted, false) => t!("reading-smime-unverified-detail"),
            (Verdict::Untrusted, true) => t!("reading-openpgp-unverified-detail"),
            (Verdict::Mismatch, false) => t!("reading-smime-mismatch-detail"),
            (Verdict::Mismatch, true) => t!("reading-openpgp-mismatch-detail"),
            (Verdict::Invalid, _) => t!("reading-smime-invalid-detail"),
        };
        return Some(Shown {
            label,
            tone,
            detail: why,
            signer: signer.map_or_else(Vec::new, |signer| signer_lines(signer, openpgp)),
        });
    }
    match security.encryption {
        Encryption::Decrypted => Some(Shown {
            label: t!("reading-smime-encrypted"),
            tone: t.violet,
            detail: t!("reading-smime-encrypted-detail"),
            signer: Vec::new(),
        }),
        Encryption::Locked => Some(Shown {
            label: t!("reading-smime-locked"),
            tone: t.amber,
            detail: if openpgp {
                t!("reading-openpgp-locked-detail")
            } else {
                t!("reading-smime-locked-detail")
            },
            signer: Vec::new(),
        }),
        Encryption::None => None,
    }
}

/// A certificate in a few lines: whose, for which address, from whom, until when.
pub(super) fn described(certificate: &Certificate) -> String {
    format!("{}\n{}", whose(certificate), issued(certificate))
}

/// Whose a certificate or an OpenPGP key is, on one line.
fn whose(certificate: &Certificate) -> String {
    let addresses = certificate.addresses.join(", ");
    match (certificate.name.is_empty(), addresses.is_empty()) {
        (false, false) => format!("{} <{addresses}>", certificate.name),
        (false, true) => certificate.name.clone(),
        (true, _) => addresses,
    }
}

/// Who gave a certificate, and until when it is good.
fn issued(certificate: &Certificate) -> SharedString {
    let expires = crate::when::millis(certificate.expires_ms, crate::when::DAY_MONTH_YEAR);
    // The date stays on one line where the rest wraps.
    let expires = expires.replace(' ', "\u{a0}");
    t!(
        "settings-smime-issued",
        issuer = certificate.issuer.as_str(),
        date = expires.as_str()
    )
}

/// A signer, line by line: their name, their address, and who gave their certificate, or
/// their OpenPGP key's fingerprint to compare with theirs.
fn signer_lines(signer: &Certificate, openpgp: bool) -> Vec<SharedString> {
    let proof = if openpgp {
        t!(
            "settings-openpgp-fingerprint",
            fingerprint = signer.fingerprint.as_str()
        )
    } else {
        issued(signer)
    };
    [
        signer.name.clone().into(),
        signer.addresses.join(", ").into(),
        proof,
    ]
    .into_iter()
    .filter(|line: &SharedString| !line.is_empty())
    .collect()
}

/// A locked message's body: it is encrypted, and why it does not open here (in its
/// standard's words: a certificate, or an OpenPGP key).
pub(super) fn locked_note(t: &Theme, scheme: Scheme) -> gpui::AnyElement {
    let said = match scheme {
        Scheme::Smime => t!("reading-smime-locked-detail"),
        Scheme::OpenPgp => t!("reading-openpgp-locked-detail"),
    };
    gpui::div()
        .id("smime-locked")
        .role(gpui::Role::Paragraph)
        .aria_label(said.clone())
        .child(crate::ui::warning_callout(t, &said, None))
        .into_any_element()
}
