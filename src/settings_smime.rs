//! Settings › an account's page › S/MIME: the account's certificate, imported from a
//! PKCS#12 file (`.p12`, `.pfx`) with the file's password, shown and removed (after a
//! second press), and what new mail from the account asks for. The file and its password
//! are never kept: only the certificate and its key, in the keychain (`smime::import`).

use super::*;
use crate::smime::{self, ImportError, Protection};
use gpui::Role;

/// A certificate file picked, waiting for its password.
pub(super) struct Picked {
    account: String,
    name: String,
    bytes: Vec<u8>,
}

impl SettingsWindow {
    /// The S/MIME group of `account`'s page.
    pub(super) fn smime_group(
        &mut self,
        t: &Theme,
        account: &crate::settings::AccountRef,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let owner = self.owner.read(cx);
        let certificate = owner.certificate_of(&account.id).cloned();
        let protection = owner.settings.smime_of(&account.id);
        let owner_uses_smime = owner.scheme_for(&account.id) == Some(crate::smime::Scheme::Smime);
        let id = account.id.clone();
        let mut rows = Vec::new();
        match certificate {
            Some(certificate) if self.smime_removing.as_deref() == Some(id.as_str()) => {
                rows.push(self.remove_row(t, &id, &certificate, cx));
            }
            Some(certificate) => {
                let shown = super::certificates::described(&certificate);
                let (who, detail) = shown.split_once('\n').unwrap_or((&shown, ""));
                let asked = id.clone();
                rows.push(row(
                    t,
                    who,
                    detail,
                    button(t, ButtonKind::Secondary, &t!("settings-smime-remove"), None)
                        .id("smime-remove")
                        // Remove, the certificate's owner and details as its description.
                        .a11y_button(t!("settings-smime-remove"))
                        .aria_description(crate::a11y::spoken_lines(&shown))
                        .stop(self.stops.get("smime-remove", cx), t)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.smime_removing = Some(asked.clone());
                            cx.notify();
                        })),
                ));
                // With an OpenPGP key too, the defaults are shown under the standard new
                // mail uses (`settings_openpgp`'s choice).
                if owner_uses_smime {
                    rows.push(self.protection_toggle(t, &id, protection, Switch::Sign, cx));
                    rows.push(self.protection_toggle(t, &id, protection, Switch::Encrypt, cx));
                }
            }
            None => match &self.smime_picked {
                Some(picked) if picked.account == id => {
                    rows.push(self.password_row(t, &picked.name.clone(), cx));
                }
                _ => {
                    let asked = account.clone();
                    rows.push(row(
                        t,
                        &setting!(
                            Accounts,
                            "smime-certificate",
                            "settings-smime-certificate",
                            "settings-smime-certificate-detail",
                            keywords = ["s/mime", "smime", "security"],
                            target_id = edit_account_target,
                            available = has_account
                        )
                        .label(),
                        &t!("settings-smime-certificate-detail"),
                        button(t, ButtonKind::Secondary, &t!("settings-smime-import"), None)
                            .id("smime-import")
                            .a11y_button(t!("settings-smime-import"))
                            .aria_description(t!("settings-smime-certificate-detail"))
                            .stop(self.stops.get("smime-import", cx), t)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.pick_certificate(asked.clone(), cx)
                            })),
                    ));
                }
            },
        }
        if let Some((_, note)) = self.smime_note.as_ref().filter(|(at, _)| *at == id) {
            // Why it didn't work, said when it shows.
            rows.push(
                div()
                    .id("smime-note")
                    .role(Role::Alert)
                    .aria_live(gpui::Live::Assertive)
                    .aria_label(note.clone())
                    .child(crate::ui::error_callout(t, note, None))
                    .into_any_element(),
            );
        }
        group(t, Some(&t!("settings-smime")), rows)
    }

    /// Sign or Encrypt new messages, for `account`.
    fn protection_toggle(
        &self,
        t: &Theme,
        account: &str,
        protection: Protection,
        switch: Switch,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (id, label, detail, on) = match switch {
            Switch::Sign => (
                "smime-sign",
                setting!(
                    Accounts,
                    "smime-sign",
                    "settings-smime-sign",
                    "settings-smime-sign-detail",
                    keywords = ["s/mime", "smime", "security"],
                    target_id = edit_account_target,
                    available = has_account
                )
                .label(),
                t!("settings-smime-sign-detail"),
                protection.sign,
            ),
            Switch::Encrypt => (
                "smime-encrypt",
                setting!(
                    Accounts,
                    "smime-encrypt",
                    "settings-smime-encrypt",
                    "settings-smime-encrypt-detail",
                    keywords = ["s/mime", "smime", "security"],
                    target_id = edit_account_target,
                    available = has_account
                )
                .label(),
                t!("settings-smime-encrypt-detail"),
                protection.encrypt,
            ),
        };
        let account = account.to_string();
        row(
            t,
            &label,
            &detail,
            self.toggle_control(t, id, on, cx, move |n| {
                let mut asked = n.settings.smime_of(&account);
                match switch {
                    Switch::Sign => asked.sign ^= true,
                    Switch::Encrypt => asked.encrypt ^= true,
                }
                n.settings.set_smime_of(&account, asked);
            })
            .aria_label(label.clone())
            .aria_description(detail.clone()),
        )
    }

    /// The system's Open dialog, then the file read, then its password asked.
    fn pick_certificate(&mut self, account: crate::settings::AccountRef, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t!("settings-smime-import-prompt")),
        });
        cx.spawn(async move |this, cx| {
            let paths = match crate::picker::answer(picked.await) {
                Ok(Some(paths)) => paths,
                Ok(None) => return,
                Err(said) => {
                    this.update(cx, |this, cx| {
                        this.smime_note = Some((account.id.clone(), said));
                        cx.notify();
                    })
                    .ok();
                    return;
                }
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let name = path
                .file_name()
                .map(|name| name.to_string_lossy().into_owned())
                .unwrap_or_default();
            let read = cx
                .background_executor()
                .spawn(async move {
                    // A certificate is a few kilobytes: a big file is read no further.
                    use std::io::Read;
                    let mut bytes = Vec::new();
                    std::fs::File::open(&path)?
                        .take(1 << 20)
                        .read_to_end(&mut bytes)
                        .map(|_| bytes)
                })
                .await;
            this.update(cx, |this, cx| {
                this.smime_note = None;
                match read {
                    Ok(bytes) => {
                        this.smime_picked = Some(Picked {
                            account: account.id.clone(),
                            name,
                            bytes,
                        });
                        this.smime_password
                            .update(cx, |input, cx| input.set(String::new(), 0, cx));
                        let focus = this.smime_password.read(cx).focus_handle(cx);
                        this.pending_focus = Some(focus);
                    }
                    Err(_) => {
                        this.smime_note =
                            Some((account.id.clone(), t!("settings-smime-unreadable")))
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// "Password for <file>": the secure field, Cancel and Import.
    fn password_row(&mut self, t: &Theme, name: &str, cx: &mut Context<Self>) -> AnyElement {
        let focus = self.smime_password.read(cx).focus_handle(cx);
        let asked = t!("settings-smime-password", file = name);
        self.smime_password
            .update(cx, |input, _| input.set_label(asked.clone()));
        row(
            t,
            &asked,
            &t!("settings-smime-password-detail"),
            div()
                .flex()
                .items_center()
                .gap(dp(8.))
                .child(
                    div()
                        .relative()
                        .flex()
                        .items_center()
                        .w(dp(180.))
                        .min_w(dp(0.))
                        .flex_shrink(1.)
                        .h(dp(34.))
                        .px(dp(12.))
                        .rounded(dp(9.))
                        .bg(t.hover)
                        .border_1()
                        .border_color(t.border)
                        .child(div().w_full().child(self.smime_password.clone()))
                        .child(self.stops.reveal_for(&focus, 9., t)),
                )
                .child(
                    button(t, ButtonKind::Ghost, &t!("settings-smime-cancel"), None)
                        .id("smime-cancel")
                        .a11y_button(t!("settings-smime-cancel"))
                        .stop(self.stops.get("smime-cancel", cx), t)
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_certificate(cx))),
                )
                .child(
                    button(
                        t,
                        ButtonKind::Primary,
                        &t!("settings-smime-import-button"),
                        None,
                    )
                    .id("smime-import-now")
                    .a11y_button(t!("settings-smime-import-button"))
                    .stop(self.stops.get("smime-import-now", cx), t)
                    .on_click(cx.listener(|this, _, _, cx| this.import_certificate(cx))),
                ),
        )
    }

    /// The password field's Return.
    pub(super) fn smime_password_event(&mut self, event: &InputEvent, cx: &mut Context<Self>) {
        if matches!(event, InputEvent::Enter) {
            self.import_certificate(cx);
        }
    }

    fn cancel_certificate(&mut self, cx: &mut Context<Self>) {
        self.smime_picked = None;
        self.smime_note = None;
        self.smime_password
            .update(cx, |input, cx| input.set(String::new(), 0, cx));
        cx.notify();
    }

    /// Imports the picked file with the password typed, off the main thread (OpenSSL and
    /// the keychain), then forgets both.
    fn import_certificate(&mut self, cx: &mut Context<Self>) {
        let Some(picked) = self.smime_picked.take() else {
            return;
        };
        let password = self.smime_password.read(cx).text();
        self.smime_password
            .update(cx, |input, cx| input.set(String::new(), 0, cx));
        let addresses: Vec<String> = self
            .owner
            .read(cx)
            .account_ref(&picked.account)
            .map(|account| {
                account
                    .addresses()
                    .into_iter()
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        let account = picked.account.clone();
        cx.spawn(async move |this, cx| {
            let imported = cx
                .background_executor()
                .spawn(async move {
                    let addresses: Vec<&str> = addresses.iter().map(String::as_str).collect();
                    smime::import(&picked.account, &addresses, &picked.bytes, &password)
                })
                .await;
            this.update(cx, |this, cx| {
                match imported {
                    Ok(certificate) => {
                        this.smime_note = None;
                        let account = account.clone();
                        this.owner
                            .update(cx, |n, cx| n.certificate_imported(account, certificate, cx));
                    }
                    Err(error) => this.smime_note = Some((account.clone(), import_error(error))),
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// "Remove the certificate?": what removing it means, Cancel and Remove.
    fn remove_row(
        &self,
        t: &Theme,
        account: &str,
        certificate: &smime::Certificate,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let account = account.to_string();
        let who = certificate
            .addresses
            .first()
            .cloned()
            .unwrap_or_else(|| certificate.name.clone());
        let ask = t!("settings-smime-remove-ask", address = who.as_str());
        row(
            t,
            &ask,
            &t!("settings-smime-remove-detail"),
            div()
                .flex()
                .items_center()
                .gap(dp(8.))
                .child(
                    button(t, ButtonKind::Ghost, &t!("settings-smime-cancel"), None)
                        .id("smime-keep")
                        .a11y_button(t!("settings-smime-cancel"))
                        .aria_description(ask.clone())
                        .stop(self.stops.get("smime-keep", cx), t)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.smime_removing = None;
                            cx.notify();
                        })),
                )
                .child(
                    button(t, ButtonKind::Primary, &t!("settings-smime-remove"), None)
                        .id("smime-remove-now")
                        .a11y_button(t!("settings-smime-remove"))
                        .aria_description(ask.clone())
                        .bg(t.removing().0)
                        .text_color(t.removing().1)
                        .stop(self.stops.get("smime-remove-now", cx), t)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.smime_removing = None;
                            let account = account.clone();
                            this.owner
                                .update(cx, |n, cx| n.remove_certificate(&account, cx));
                            cx.notify();
                        })),
                ),
        )
    }
}

#[derive(Clone, Copy)]
enum Switch {
    Sign,
    Encrypt,
}

/// Why a file was not imported, as the user is told.
fn import_error(error: ImportError) -> SharedString {
    match error {
        ImportError::WrongPassword => t!("settings-smime-wrong-password"),
        ImportError::NoKey => t!("settings-smime-no-key"),
        ImportError::NotForMail => t!("settings-smime-not-for-mail"),
        ImportError::NotForAddress => t!("settings-smime-not-for-address"),
        ImportError::Expired => t!("settings-smime-expired"),
        ImportError::Keychain => t!("settings-smime-keychain"),
    }
}
