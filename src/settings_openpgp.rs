//! Settings › an account's page › OpenPGP, beside S/MIME and drawn as it is: the account's
//! key, imported from a file (`.asc`, `.gpg`, `.key`; its passphrase asked only when it has
//! one) or made here in one press, its details, its public key exported, a backup of the
//! secret key, removed (after a second press), what new mail asks for, and, with an S/MIME
//! certificate too, which of the two new mail uses. The file and its passphrase are never
//! kept: only the key, unlocked, in the keychain (`openpgp::import`).
//!
//! Settings › Accounts also lists people's public keys (the engine's key book), once
//! OpenPGP is in use: where each came from, whether it was verified, Import, Verify (its
//! fingerprint shown whole, to compare) and Remove.

use super::*;
use crate::openpgp::{self, Fingerprint, ImportError, KeyInfo, KeyOrigin, KnownKey, Trust};
use crate::smime::{Protection, Scheme};
use gpui::Role;

/// The people's keys' group, where its notes are kept (`State::note`): no account.
const PEOPLE: &str = "";

/// A key file picked, waiting for its passphrase.
pub(super) struct Picked {
    account: String,
    name: String,
    bytes: Vec<u8>,
}

/// What the OpenPGP rows are in the middle of.
#[derive(Default)]
pub(super) struct State {
    /// A key file that needs its passphrase.
    picked: Option<Picked>,
    /// Why the last action did not work, or what it did, for the account (id) whose page
    /// shows it (`PEOPLE`: the people's keys); `true` for an error.
    note: Option<(String, SharedString, bool)>,
    /// The account whose Remove asks for confirmation.
    removing: Option<String>,
    /// The account whose backup asks for a passphrase for the file.
    backing_up: Option<String>,
    /// The account whose key is being made or imported.
    busy: Option<String>,
    /// The person's key whose fingerprint is shown whole, to compare before Mark verified.
    verifying: Option<Fingerprint>,
    /// The person's key whose Remove asks for confirmation.
    removing_key: Option<Fingerprint>,
}

/// Whether Settings lists people's keys: once any account has a key, or the book has one.
fn uses_openpgp(n: &Nimbra) -> bool {
    n.uses_openpgp()
}

impl SettingsWindow {
    /// The OpenPGP group of `account`'s page.
    pub(super) fn openpgp_group(
        &mut self,
        t: &Theme,
        account: &crate::settings::AccountRef,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let owner = self.owner.read(cx);
        let key = owner.openpgp_key_of(&account.id).cloned();
        let both = key.is_some() && owner.certificate_of(&account.id).is_some();
        let uses = owner.scheme_for(&account.id) == Some(Scheme::OpenPgp);
        let protection = owner.settings.openpgp_of(&account.id);
        let id = account.id.clone();
        let mut rows = Vec::new();
        match key {
            Some(key) if self.openpgp.removing.as_deref() == Some(id.as_str()) => {
                rows.push(self.openpgp_remove_row(t, &id, &key, cx));
            }
            Some(key) => {
                rows.push(self.key_row(t, &id, &key, cx));
                rows.push(self.export_row(t, &id, &key, cx));
                if self.openpgp.backing_up.as_deref() == Some(id.as_str()) {
                    rows.push(self.backup_passphrase_row(t, &id, &key, cx));
                } else {
                    rows.push(self.backup_row(t, &id, cx));
                }
                if both {
                    rows.push(self.scheme_row(t, &id, cx));
                }
                if uses {
                    rows.push(self.openpgp_toggle(t, &id, protection, Switch::Sign, cx));
                    rows.push(self.openpgp_toggle(t, &id, protection, Switch::Encrypt, cx));
                }
            }
            None => match &self.openpgp.picked {
                Some(picked) if picked.account == id => {
                    let name = picked.name.clone();
                    rows.push(self.passphrase_row(t, &name, cx));
                }
                _ => rows.push(self.no_key_row(t, account, cx)),
            },
        }
        rows.extend(self.openpgp_note(t, &id));
        group(t, Some(&t!("settings-openpgp")), rows)
    }

    /// No key yet: what one is for, Create key and Import….
    fn no_key_row(
        &self,
        t: &Theme,
        account: &crate::settings::AccountRef,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let busy = self.openpgp.busy.as_deref() == Some(account.id.as_str());
        let (create_for, import_for) = (account.clone(), account.clone());
        let label = setting!(
            Accounts,
            "openpgp-key",
            "settings-openpgp-key",
            "settings-openpgp-key-detail",
            keywords = ["openpgp", "pgp", "gpg", "gnupg", "security", "encryption"],
            target_id = edit_account_target,
            available = has_account
        )
        .label();
        let detail = t!("settings-openpgp-key-detail");
        row(
            t,
            &label,
            &detail,
            div()
                .flex()
                .items_center()
                .gap(dp(8.))
                .child(
                    button(
                        t,
                        ButtonKind::Secondary,
                        &if busy {
                            t!("settings-openpgp-creating")
                        } else {
                            t!("settings-openpgp-create")
                        },
                        None,
                    )
                    .id("openpgp-create")
                    .a11y_button(t!("settings-openpgp-create"))
                    .aria_description(detail.clone())
                    .when(busy, |b| b.opacity(0.6))
                    .stop(self.stops.get("openpgp-create", cx), t)
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.create_key(create_for.clone(), cx)),
                    ),
                )
                .child(
                    button(
                        t,
                        ButtonKind::Secondary,
                        &t!("settings-openpgp-import"),
                        None,
                    )
                    .id("openpgp-import")
                    .a11y_button(t!("settings-openpgp-import"))
                    .aria_description(detail.clone())
                    .stop(self.stops.get("openpgp-import", cx), t)
                    .on_click(
                        cx.listener(move |this, _, _, cx| this.pick_key(import_for.clone(), cx)),
                    ),
                ),
        )
    }

    /// The key: whose (its first User ID), its fingerprint, algorithm and dates; Remove.
    fn key_row(
        &self,
        t: &Theme,
        account: &str,
        key: &KeyInfo,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let who = key
            .user_ids
            .first()
            .cloned()
            .or_else(|| key.addresses.first().cloned())
            .unwrap_or_default();
        let detail = key_details(key);
        let asked = account.to_string();
        row(
            t,
            &who,
            &detail,
            button(
                t,
                ButtonKind::Secondary,
                &t!("settings-openpgp-remove"),
                None,
            )
            .id("openpgp-remove")
            .a11y_button(t!("settings-openpgp-remove"))
            .aria_description(crate::a11y::spoken_lines(&format!("{who}\n{detail}")))
            .stop(self.stops.get("openpgp-remove", cx), t)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.openpgp.removing = Some(asked.clone());
                this.openpgp.note = None;
                cx.notify();
            })),
        )
    }

    /// Public key: Export…, to give to people who write to the account.
    fn export_row(
        &self,
        t: &Theme,
        account: &str,
        key: &KeyInfo,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (account, key) = (account.to_string(), key.clone());
        row(
            t,
            &t!("settings-openpgp-public"),
            &t!("settings-openpgp-public-detail"),
            button(
                t,
                ButtonKind::Secondary,
                &t!("settings-openpgp-export"),
                None,
            )
            .id("openpgp-export")
            .a11y_button(t!("settings-openpgp-export"))
            .aria_description(t!("settings-openpgp-public-detail"))
            .stop(self.stops.get("openpgp-export", cx), t)
            .on_click(
                cx.listener(move |this, _, _, cx| this.export_public(account.clone(), &key, cx)),
            ),
        )
    }

    /// Back up secret key: what the file is (anyone with it can read the mail), Back up….
    fn backup_row(&self, t: &Theme, account: &str, cx: &mut Context<Self>) -> AnyElement {
        let account = account.to_string();
        row(
            t,
            &t!("settings-openpgp-backup"),
            &t!("settings-openpgp-backup-detail"),
            button(
                t,
                ButtonKind::Secondary,
                &t!("settings-openpgp-backup-button"),
                None,
            )
            .id("openpgp-backup")
            .a11y_button(t!("settings-openpgp-backup-button"))
            .aria_description(t!("settings-openpgp-backup-detail"))
            .stop(self.stops.get("openpgp-backup", cx), t)
            .on_click(cx.listener(move |this, _, _, cx| {
                this.openpgp.backing_up = Some(account.clone());
                this.openpgp.note = None;
                this.openpgp_passphrase
                    .update(cx, |input, cx| input.set(String::new(), 0, cx));
                let focus = this.openpgp_passphrase.read(cx).focus_handle(cx);
                this.pending_focus = Some(focus);
                cx.notify();
            })),
        )
    }

    /// "Passphrase for the backup": the secure field (empty for none), Cancel and Save….
    fn backup_passphrase_row(
        &mut self,
        t: &Theme,
        account: &str,
        key: &KeyInfo,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let asked = t!("settings-openpgp-backup-passphrase");
        let (account, key) = (account.to_string(), key.clone());
        let field = self.passphrase_field(t, asked.clone(), cx);
        row(
            t,
            &asked,
            &t!("settings-openpgp-backup-passphrase-detail"),
            div()
                .flex()
                .items_center()
                .gap(dp(8.))
                .child(field)
                .child(
                    button(t, ButtonKind::Ghost, &t!("settings-openpgp-cancel"), None)
                        .id("openpgp-backup-cancel")
                        .a11y_button(t!("settings-openpgp-cancel"))
                        .stop(self.stops.get("openpgp-backup-cancel", cx), t)
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_openpgp(cx))),
                )
                .child(
                    button(t, ButtonKind::Primary, &t!("settings-openpgp-save"), None)
                        .id("openpgp-backup-save")
                        .a11y_button(t!("settings-openpgp-save"))
                        .stop(self.stops.get("openpgp-backup-save", cx), t)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.save_backup(account.clone(), &key, cx)
                        })),
                ),
        )
    }

    /// With an S/MIME certificate too: which of the two new mail is signed and encrypted
    /// with.
    fn scheme_row(&self, t: &Theme, account: &str, cx: &mut Context<Self>) -> AnyElement {
        let label = t!("settings-openpgp-scheme");
        let options = [t!("settings-smime"), t!("settings-openpgp")];
        let options: Vec<&str> = options.iter().map(|o| o.as_ref()).collect();
        let selected =
            usize::from(self.owner.read(cx).scheme_for(account) == Some(Scheme::OpenPgp));
        let account = account.to_string();
        row(
            t,
            &label,
            &t!("settings-openpgp-scheme-detail"),
            self.choice_with(
                t,
                "openpgp-scheme",
                &label,
                &options,
                selected,
                cx,
                move |this, i, cx| {
                    let scheme = if i == 1 {
                        Scheme::OpenPgp
                    } else {
                        Scheme::Smime
                    };
                    let account = account.clone();
                    this.owner
                        .update(cx, |n, cx| n.pick_scheme(&account, scheme, cx));
                },
            ),
        )
    }

    /// Sign or Encrypt new messages, for `account`, with its OpenPGP key.
    fn openpgp_toggle(
        &self,
        t: &Theme,
        account: &str,
        protection: Protection,
        switch: Switch,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let (id, label, detail, on) = match switch {
            Switch::Sign => (
                "openpgp-sign",
                setting!(
                    Accounts,
                    "openpgp-sign",
                    "settings-openpgp-sign",
                    "settings-openpgp-sign-detail",
                    keywords = ["openpgp", "pgp", "gpg", "security"],
                    target_id = edit_account_target,
                    available = has_account
                )
                .label(),
                t!("settings-openpgp-sign-detail"),
                protection.sign,
            ),
            Switch::Encrypt => (
                "openpgp-encrypt",
                setting!(
                    Accounts,
                    "openpgp-encrypt",
                    "settings-openpgp-encrypt",
                    "settings-openpgp-encrypt-detail",
                    keywords = ["openpgp", "pgp", "gpg", "security"],
                    target_id = edit_account_target,
                    available = has_account
                )
                .label(),
                t!("settings-openpgp-encrypt-detail"),
                protection.encrypt,
            ),
        };
        let account = account.to_string();
        row(
            t,
            &label,
            &detail,
            self.toggle_control(t, id, on, cx, move |n| {
                let mut asked = n.settings.openpgp_of(&account);
                match switch {
                    Switch::Sign => asked.sign ^= true,
                    Switch::Encrypt => asked.encrypt ^= true,
                }
                n.settings.set_openpgp_of(&account, asked);
            })
            .aria_label(label.clone())
            .aria_description(detail.clone()),
        )
    }

    /// The passphrase field, labelled `asked`, as S/MIME's password field is drawn.
    fn passphrase_field(
        &mut self,
        t: &Theme,
        asked: SharedString,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let focus = self.openpgp_passphrase.read(cx).focus_handle(cx);
        self.openpgp_passphrase
            .update(cx, |input, _| input.set_label(asked));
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
            .child(div().w_full().child(self.openpgp_passphrase.clone()))
            .child(self.stops.reveal_for(&focus, 9., t))
            .into_any_element()
    }

    /// "Passphrase for <file>": shown only when the key picked has one. The field,
    /// Cancel and Import.
    fn passphrase_row(&mut self, t: &Theme, name: &str, cx: &mut Context<Self>) -> AnyElement {
        let asked = t!("settings-openpgp-passphrase", file = name);
        let field = self.passphrase_field(t, asked.clone(), cx);
        row(
            t,
            &asked,
            &t!("settings-openpgp-passphrase-detail"),
            div()
                .flex()
                .items_center()
                .gap(dp(8.))
                .child(field)
                .child(
                    button(t, ButtonKind::Ghost, &t!("settings-openpgp-cancel"), None)
                        .id("openpgp-cancel")
                        .a11y_button(t!("settings-openpgp-cancel"))
                        .stop(self.stops.get("openpgp-cancel", cx), t)
                        .on_click(cx.listener(|this, _, _, cx| this.cancel_openpgp(cx))),
                )
                .child(
                    button(
                        t,
                        ButtonKind::Primary,
                        &t!("settings-openpgp-import-button"),
                        None,
                    )
                    .id("openpgp-import-now")
                    .a11y_button(t!("settings-openpgp-import-button"))
                    .stop(self.stops.get("openpgp-import-now", cx), t)
                    .on_click(cx.listener(|this, _, _, cx| this.import_picked(cx))),
                ),
        )
    }

    /// The passphrase field's Return: Import, or Save the backup.
    pub(super) fn openpgp_passphrase_event(&mut self, event: &InputEvent, cx: &mut Context<Self>) {
        if !matches!(event, InputEvent::Enter) {
            return;
        }
        if self.openpgp.picked.is_some() {
            self.import_picked(cx);
        } else if let Some(account) = self.openpgp.backing_up.clone()
            && let Some(key) = self.owner.read(cx).openpgp_key_of(&account).cloned()
        {
            self.save_backup(account, &key, cx);
        }
    }

    /// Cancel: forgets the file picked or the backup asked for, and what was typed.
    fn cancel_openpgp(&mut self, cx: &mut Context<Self>) {
        self.openpgp.picked = None;
        self.openpgp.backing_up = None;
        self.openpgp.note = None;
        self.openpgp_passphrase
            .update(cx, |input, cx| input.set(String::new(), 0, cx));
        cx.notify();
    }

    /// Create key: a new key for the account's name and address, no questions (Ed25519,
    /// made by the engine), kept in the keychain.
    fn create_key(&mut self, account: crate::settings::AccountRef, cx: &mut Context<Self>) {
        if self.openpgp.busy.is_some() {
            return;
        }
        self.openpgp.busy = Some(account.id.clone());
        self.openpgp.note = None;
        cx.notify();
        let sample = self.owner.read(cx).openpgp_is_sample();
        let id = account.id.clone();
        cx.spawn(async move |this, cx| {
            let made = cx
                .background_executor()
                .spawn(async move {
                    if sample {
                        return Ok(crate::data::sample_openpgp().0);
                    }
                    openpgp::generate(&account.id, &account.name, &account.email)
                })
                .await;
            this.update(cx, |this, cx| {
                this.openpgp.busy = None;
                match made {
                    Ok(key) => {
                        let id = id.clone();
                        this.owner
                            .update(cx, |n, cx| n.openpgp_key_set(id, key, cx));
                    }
                    Err(error) => {
                        this.openpgp.note = Some((
                            id.clone(),
                            t!("settings-openpgp-not-created", error = error.to_string()),
                            true,
                        ))
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Import…: the system's Open dialog, then the file read and tried without a
    /// passphrase; the passphrase is asked only when the key has one.
    fn pick_key(&mut self, account: crate::settings::AccountRef, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t!("settings-openpgp-import-prompt")),
        });
        cx.spawn(async move |this, cx| {
            let paths = match crate::picker::answer(picked.await) {
                Ok(Some(paths)) => paths,
                Ok(None) => return,
                Err(said) => {
                    this.update(cx, |this, cx| {
                        this.openpgp.note = Some((account.id.clone(), said, true));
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
                .spawn(async move { read_key_file(&path) })
                .await;
            this.update(cx, |this, cx| {
                this.openpgp.note = None;
                match read {
                    Ok(bytes) => {
                        this.openpgp.picked = Some(Picked {
                            account: account.id.clone(),
                            name,
                            bytes,
                        });
                        this.import_with(None, cx);
                    }
                    Err(_) => {
                        this.openpgp.note =
                            Some((account.id.clone(), t!("settings-smime-unreadable"), true))
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Import, with the passphrase typed.
    fn import_picked(&mut self, cx: &mut Context<Self>) {
        let passphrase = self.openpgp_passphrase.read(cx).text();
        self.openpgp_passphrase
            .update(cx, |input, cx| input.set(String::new(), 0, cx));
        self.import_with(Some(passphrase), cx);
    }

    /// Imports the picked file, off the main thread (the engine and the keychain): with
    /// `passphrase`, or first without one. It asks for one when the key needs it, and
    /// forgets the file once it is in.
    fn import_with(&mut self, passphrase: Option<String>, cx: &mut Context<Self>) {
        let Some(picked) = self.openpgp.picked.as_ref() else {
            return;
        };
        let (account, bytes) = (picked.account.clone(), picked.bytes.clone());
        let addresses: Vec<String> = self
            .owner
            .read(cx)
            .account_ref(&account)
            .map(|account| {
                account
                    .addresses()
                    .into_iter()
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
        self.openpgp.busy = Some(account.clone());
        let id = account.clone();
        cx.spawn(async move |this, cx| {
            let imported = cx
                .background_executor()
                .spawn(async move {
                    let addresses: Vec<&str> = addresses.iter().map(String::as_str).collect();
                    openpgp::import(&account, &addresses, &bytes, passphrase.as_deref())
                })
                .await;
            this.update(cx, |this, cx| {
                this.openpgp.busy = None;
                match imported {
                    Ok(key) => {
                        this.openpgp.picked = None;
                        this.openpgp.note = None;
                        let id = id.clone();
                        this.owner
                            .update(cx, |n, cx| n.openpgp_key_set(id, key, cx));
                    }
                    // The passphrase asked, once: the field, and Import.
                    Err(ImportError::NeedsPassphrase) => {
                        let focus = this.openpgp_passphrase.read(cx).focus_handle(cx);
                        this.pending_focus = Some(focus);
                    }
                    Err(error @ ImportError::WrongPassphrase) => {
                        this.openpgp.note = Some((id.clone(), import_error(error), true));
                    }
                    Err(error) => {
                        this.openpgp.picked = None;
                        this.openpgp.note = Some((id.clone(), import_error(error), true));
                    }
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Export…: the Save dialog, then the public key written there.
    fn export_public(&mut self, account: String, key: &KeyInfo, cx: &mut Context<Self>) {
        let name = super::openpgp_keys::public_key_file_name(key);
        let sample = self.owner.read(cx).openpgp_is_sample();
        let asked = cx.prompt_for_new_path(&save_dir(), Some(&name));
        cx.spawn(async move |this, cx| {
            let path = match crate::picker::answer(asked.await) {
                Ok(Some(path)) => path,
                Ok(None) => return,
                Err(said) => {
                    this.update(cx, |this, cx| {
                        this.openpgp.note = Some((account, said, true));
                        cx.notify();
                    })
                    .ok();
                    return;
                }
            };
            let id = account.clone();
            let written = cx
                .background_executor()
                .spawn(async move {
                    let armored = if sample {
                        crate::data::SAMPLE_PUBLIC_KEY.to_string()
                    } else {
                        openpgp::export_public(&account)?
                            .ok_or_else(|| anyhow::anyhow!("no key"))?
                    };
                    std::fs::write(&path, armored)?;
                    anyhow::Ok(path)
                })
                .await;
            this.update(cx, |this, cx| {
                this.openpgp.note = Some(saved_note(&id, written));
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Save… of the backup: the Save dialog, then the secret key, locked with the
    /// passphrase typed (none when it was left empty), written for this user only.
    fn save_backup(&mut self, account: String, key: &KeyInfo, cx: &mut Context<Self>) {
        let passphrase = self.openpgp_passphrase.read(cx).text();
        self.openpgp_passphrase
            .update(cx, |input, cx| input.set(String::new(), 0, cx));
        self.openpgp.backing_up = None;
        cx.notify();
        let name = super::openpgp_keys::public_key_file_name(key).replace(
            ".asc",
            &format!("_{}.asc", t!("settings-openpgp-backup-file")),
        );
        let sample = self.owner.read(cx).openpgp_is_sample();
        let asked = cx.prompt_for_new_path(&save_dir(), Some(&name));
        cx.spawn(async move |this, cx| {
            let path = match crate::picker::answer(asked.await) {
                Ok(Some(path)) => path,
                Ok(None) => return,
                Err(said) => {
                    this.update(cx, |this, cx| {
                        this.openpgp.note = Some((account, said, true));
                        cx.notify();
                    })
                    .ok();
                    return;
                }
            };
            let id = account.clone();
            let written = cx
                .background_executor()
                .spawn(async move {
                    if sample {
                        std::fs::write(&path, crate::data::SAMPLE_PUBLIC_KEY)?;
                        return anyhow::Ok(path);
                    }
                    let passphrase = Some(passphrase).filter(|p| !p.is_empty());
                    let armored = openpgp::export_backup(&account, passphrase.as_deref())?
                        .ok_or_else(|| anyhow::anyhow!("no key"))?;
                    write_private(&path, armored.as_bytes())?;
                    anyhow::Ok(path)
                })
                .await;
            this.update(cx, |this, cx| {
                this.openpgp.note = Some(saved_note(&id, written));
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// "Remove the OpenPGP key?": what removing it means, Cancel and Remove.
    fn openpgp_remove_row(
        &self,
        t: &Theme,
        account: &str,
        key: &KeyInfo,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let account = account.to_string();
        let who = key.addresses.first().cloned().unwrap_or_default();
        let ask = t!("settings-openpgp-remove-ask", address = who.as_str());
        row(
            t,
            &ask,
            &t!("settings-openpgp-remove-detail"),
            div()
                .flex()
                .items_center()
                .gap(dp(8.))
                .child(
                    button(t, ButtonKind::Ghost, &t!("settings-openpgp-cancel"), None)
                        .id("openpgp-keep")
                        .a11y_button(t!("settings-openpgp-cancel"))
                        .aria_description(ask.clone())
                        .stop(self.stops.get("openpgp-keep", cx), t)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.openpgp.removing = None;
                            cx.notify();
                        })),
                )
                .child(
                    button(t, ButtonKind::Primary, &t!("settings-openpgp-remove"), None)
                        .id("openpgp-remove-now")
                        .a11y_button(t!("settings-openpgp-remove"))
                        .aria_description(ask.clone())
                        .bg(t.removing().0)
                        .text_color(t.removing().1)
                        .stop(self.stops.get("openpgp-remove-now", cx), t)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.openpgp.removing = None;
                            let account = account.clone();
                            this.owner
                                .update(cx, |n, cx| n.remove_openpgp_key(&account, cx));
                            cx.notify();
                        })),
                ),
        )
    }

    /// What the last OpenPGP action did, or why it didn't, said when it shows.
    fn openpgp_note(&self, t: &Theme, at: &str) -> Option<AnyElement> {
        let (_, note, error) = self.openpgp.note.as_ref().filter(|(id, ..)| id == at)?;
        let callout = if *error {
            crate::ui::error_callout(t, note, None)
        } else {
            crate::ui::callout(t, t.mint, note.clone(), None).into_any_element()
        };
        Some(
            div()
                .id(SharedString::from(format!("openpgp-note-{at}")))
                .role(if *error { Role::Alert } else { Role::Status })
                .aria_live(if *error {
                    gpui::Live::Assertive
                } else {
                    gpui::Live::Polite
                })
                .aria_label(note.clone())
                .child(callout)
                .into_any_element(),
        )
    }
}

impl SettingsWindow {
    /// Settings › Accounts › People's OpenPGP keys: every public key Nimbra has, once
    /// OpenPGP is in use (`uses_openpgp`); `None` before.
    pub(super) fn openpgp_people(
        &mut self,
        t: &Theme,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let owner = self.owner.read(cx);
        if !owner.uses_openpgp() {
            return None;
        }
        let mut book: Vec<KnownKey> = owner
            .openpgp_book()
            .iter()
            // The accounts' own keys show on their pages.
            .filter(|known| !owner.is_own_key(&known.info.fingerprint))
            .cloned()
            .collect();
        book.sort_by_key(|known| known.info.addresses.first().cloned().unwrap_or_default());
        let title = setting!(
            Accounts,
            "openpgp-people",
            "settings-openpgp-people",
            "settings-openpgp-people-detail",
            keywords = ["openpgp", "pgp", "gpg", "public key", "keys", "encryption"],
            available = uses_openpgp
        )
        .label();
        let mut rows = vec![row(
            t,
            &t!("settings-openpgp-people-import-title"),
            &t!("settings-openpgp-people-detail"),
            button(
                t,
                ButtonKind::Secondary,
                &t!("settings-openpgp-import"),
                None,
            )
            .id("openpgp-people-import")
            .a11y_button(t!("settings-openpgp-people-import-title"))
            .aria_description(t!("settings-openpgp-people-detail"))
            .stop(self.stops.get("openpgp-people-import", cx), t)
            .on_click(cx.listener(|this, _, _, cx| this.pick_public_keys(cx))),
        )];
        if book.is_empty() {
            rows.push(note_row(
                t,
                &t!("settings-openpgp-people-empty"),
                &t!("settings-openpgp-people-empty-detail"),
            ));
        }
        for (at, known) in book.iter().enumerate() {
            rows.push(self.person_key_row(t, at, known, cx));
            if known.trust == Trust::Changed {
                let address = known.info.addresses.first().cloned().unwrap_or_default();
                let said = super::openpgp_keys::changed_words(
                    &address,
                    self.owner.read(cx).key_before(known),
                    known,
                );
                rows.push(
                    div()
                        .id(("openpgp-changed-key", at))
                        .role(Role::Note)
                        .aria_label(said.clone())
                        .px(dp(16.))
                        .pb(dp(12.))
                        .child(crate::ui::warning_callout(t, &said, None))
                        .into_any_element(),
                );
            }
        }
        rows.extend(self.openpgp_note(t, PEOPLE));
        Some(group(t, Some(&title), rows))
    }

    /// A person's key: their User ID, its fingerprint, where it came from and whether it
    /// was verified; Verify… (the fingerprint whole, to compare, then Mark verified) and
    /// Remove (asked again).
    fn person_key_row(
        &self,
        t: &Theme,
        at: usize,
        known: &KnownKey,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let who = known
            .info
            .user_ids
            .first()
            .cloned()
            .or_else(|| known.info.addresses.first().cloned())
            .unwrap_or_default();
        let address = known.info.addresses.first().cloned().unwrap_or_default();
        let fingerprint = known.info.fingerprint.clone();
        let print = t!(
            "settings-openpgp-fingerprint",
            fingerprint = fingerprint.to_string()
        );
        let state = format!(
            "{} · {}",
            origin_words(known.origin),
            trust_words(known.trust)
        );
        let verifying = self.openpgp.verifying.as_ref() == Some(&fingerprint);
        let removing = self.openpgp.removing_key.as_ref() == Some(&fingerprint);
        let ghost = |id: (&'static str, usize), label: SharedString| {
            button(t, ButtonKind::Ghost, &label, None)
                .id(id)
                .a11y_button(label)
        };
        if verifying {
            let ask = t!("settings-openpgp-verify-ask", address = address.as_str());
            let confirmed = fingerprint.clone();
            return person_row(
                t,
                &ask,
                &format!("{print}\n{}", t!("settings-openpgp-verify-detail")),
                div()
                    .flex()
                    .items_center()
                    .gap(dp(8.))
                    .child(
                        ghost(("openpgp-verify-cancel", at), t!("settings-openpgp-cancel"))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.openpgp.verifying = None;
                                cx.notify();
                            })),
                    )
                    .child(
                        button(
                            t,
                            ButtonKind::Primary,
                            &t!("settings-openpgp-mark-verified"),
                            None,
                        )
                        .id(("openpgp-verified", at))
                        .a11y_button(t!("settings-openpgp-mark-verified"))
                        .aria_description(print.clone())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.openpgp.verifying = None;
                            let fingerprint = confirmed.clone();
                            this.owner
                                .update(cx, |n, cx| n.mark_key_verified(fingerprint, cx));
                            cx.notify();
                        })),
                    ),
            );
        }
        if removing {
            let ask = t!(
                "settings-openpgp-remove-key-ask",
                address = address.as_str()
            );
            let gone = fingerprint.clone();
            return person_row(
                t,
                &ask,
                &t!(
                    "settings-openpgp-remove-key-detail",
                    address = address.as_str()
                ),
                div()
                    .flex()
                    .items_center()
                    .gap(dp(8.))
                    .child(
                        ghost(("openpgp-keep-key", at), t!("settings-openpgp-cancel")).on_click(
                            cx.listener(|this, _, _, cx| {
                                this.openpgp.removing_key = None;
                                cx.notify();
                            }),
                        ),
                    )
                    .child(
                        button(t, ButtonKind::Primary, &t!("settings-openpgp-remove"), None)
                            .id(("openpgp-remove-key-now", at))
                            .a11y_button(t!("settings-openpgp-remove"))
                            .aria_description(ask.clone())
                            .bg(t.removing().0)
                            .text_color(t.removing().1)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.openpgp.removing_key = None;
                                let fingerprint = gone.clone();
                                this.owner
                                    .update(cx, |n, cx| n.remove_known_key(fingerprint, cx));
                                cx.notify();
                            })),
                    ),
            );
        }
        let (verify, remove) = (fingerprint.clone(), fingerprint);
        person_row(
            t,
            &who,
            &format!("{print}\n{state}"),
            div()
                .flex()
                .items_center()
                .gap(dp(8.))
                .when(known.trust != Trust::Verified, |d| {
                    d.child(
                        button(
                            t,
                            ButtonKind::Secondary,
                            &t!("settings-openpgp-verify"),
                            None,
                        )
                        .id(("openpgp-verify", at))
                        .a11y_button(t!("settings-openpgp-verify"))
                        .aria_description(who.clone())
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.openpgp.verifying = Some(verify.clone());
                            this.openpgp.removing_key = None;
                            cx.notify();
                        })),
                    )
                })
                .child(
                    button(
                        t,
                        ButtonKind::Secondary,
                        &t!("settings-openpgp-remove"),
                        None,
                    )
                    .id(("openpgp-remove-key", at))
                    .a11y_button(t!("settings-openpgp-remove"))
                    .aria_description(who.clone())
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.openpgp.removing_key = Some(remove.clone());
                        this.openpgp.verifying = None;
                        cx.notify();
                    })),
                ),
        )
    }

    /// Import… of people's keys: the Open dialog, then every public key in the file added
    /// to the book (as the user's own choice: verified).
    fn pick_public_keys(&mut self, cx: &mut Context<Self>) {
        let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
            files: true,
            directories: false,
            multiple: false,
            prompt: Some(t!("settings-openpgp-import-prompt")),
        });
        cx.spawn(async move |this, cx| {
            let paths = match crate::picker::answer(picked.await) {
                Ok(Some(paths)) => paths,
                Ok(None) => return,
                Err(said) => {
                    this.update(cx, |this, cx| {
                        this.openpgp.note = Some((PEOPLE.into(), said, true));
                        cx.notify();
                    })
                    .ok();
                    return;
                }
            };
            let Some(path) = paths.into_iter().next() else {
                return;
            };
            let read = cx
                .background_executor()
                .spawn(async move { read_key_file(&path) })
                .await;
            this.update(cx, |this, cx| {
                let bytes = match read {
                    Ok(bytes) => bytes,
                    Err(_) => {
                        this.openpgp.note =
                            Some((PEOPLE.into(), t!("settings-smime-unreadable"), true));
                        cx.notify();
                        return;
                    }
                };
                let weak = cx.entity().downgrade();
                this.owner.update(cx, |n, cx| {
                    n.add_public_keys(bytes, KeyOrigin::Imported, cx, move |_, added, cx| {
                        let note = match added {
                            Ok(keys) if !keys.is_empty() => (
                                PEOPLE.to_string(),
                                t!("settings-openpgp-people-added", count = keys.len()),
                                false,
                            ),
                            Ok(_) => (
                                PEOPLE.to_string(),
                                import_error(ImportError::Unreadable),
                                true,
                            ),
                            Err(error) => (PEOPLE.to_string(), import_error(error), true),
                        };
                        weak.update(cx, |this, cx| {
                            this.openpgp.note = Some(note);
                            cx.notify();
                        })
                        .ok();
                    })
                });
            })
            .ok();
        })
        .detach();
    }
}

/// A person's key in the list: who and the key's details on the left, wrapping in their
/// own column, and its buttons on the right, whatever their number, as every other row
/// of the group (`row` would put two buttons under a long fingerprint).
fn person_row(t: &Theme, label: &str, detail: &str, control: impl IntoElement) -> AnyElement {
    div()
        .flex()
        .items_center()
        .gap(dp(16.))
        .min_h(dp(48.))
        .px(dp(16.))
        .py(dp(10.))
        .child(
            div()
                .flex_1()
                .min_w(dp(0.))
                .flex()
                .flex_col()
                .gap(dp(2.))
                .child(
                    div()
                        .font_weight(FontWeight::MEDIUM)
                        .child(label.to_string()),
                )
                .child(meta(detail.to_string(), t.text3)),
        )
        .child(div().flex_none().child(control))
        .into_any_element()
}

#[derive(Clone, Copy)]
enum Switch {
    Sign,
    Encrypt,
}

/// A key in two lines: its fingerprint; its algorithm, when it was made and until when.
pub(super) fn key_details(key: &KeyInfo) -> String {
    let date = |ms: i64| crate::when::millis(ms, crate::when::DAY_MONTH_YEAR);
    let created = date(key.created_ms);
    let made = match key.expires_ms {
        Some(expires) => {
            let expires = date(expires);
            t!(
                "settings-openpgp-details-expires",
                algorithm = key.algorithm.as_str(),
                created = created.as_str(),
                expires = expires.as_str()
            )
        }
        None => t!(
            "settings-openpgp-details",
            algorithm = key.algorithm.as_str(),
            created = created.as_str()
        ),
    };
    format!(
        "{}\n{made}",
        t!(
            "settings-openpgp-fingerprint",
            fingerprint = key.fingerprint.to_string()
        )
    )
}

/// Where a person's key came from, in a few words.
fn origin_words(origin: KeyOrigin) -> SharedString {
    match origin {
        KeyOrigin::Imported => t!("settings-openpgp-origin-imported"),
        KeyOrigin::Autocrypt => t!("settings-openpgp-origin-autocrypt"),
        KeyOrigin::Wkd => t!("settings-openpgp-origin-wkd"),
        KeyOrigin::Keyserver => t!("settings-openpgp-origin-keyserver"),
        KeyOrigin::Attached => t!("settings-openpgp-origin-attached"),
        KeyOrigin::Manual => t!("settings-openpgp-origin-manual"),
    }
}

/// Whether a person's key was verified, in a word or two.
fn trust_words(trust: Trust) -> SharedString {
    match trust {
        Trust::Unverified => t!("settings-openpgp-trust-unverified"),
        Trust::Verified => t!("settings-openpgp-trust-verified"),
        Trust::Changed => t!("settings-openpgp-trust-changed"),
    }
}

/// Why a key was not imported, as the user is told.
fn import_error(error: ImportError) -> SharedString {
    match error {
        ImportError::NeedsPassphrase | ImportError::WrongPassphrase => {
            t!("settings-openpgp-wrong-passphrase")
        }
        ImportError::Unreadable => t!("settings-openpgp-unreadable"),
        ImportError::NoSecretKey => t!("settings-openpgp-no-secret"),
        ImportError::NotForAddress => t!("settings-openpgp-not-for-address"),
        ImportError::Unusable => t!("settings-openpgp-unusable"),
        ImportError::Keychain => t!("settings-openpgp-keychain"),
    }
}

/// "Saved <file>." or why not, as a note under the account's key.
fn saved_note(
    account: &str,
    written: anyhow::Result<std::path::PathBuf>,
) -> (String, SharedString, bool) {
    match written {
        Ok(path) => {
            let name = path
                .file_name()
                .map(|n| n.to_string_lossy().into_owned())
                .unwrap_or_default();
            (
                account.to_string(),
                t!("settings-openpgp-saved", name = name),
                false,
            )
        }
        Err(error) => (
            account.to_string(),
            t!("settings-openpgp-not-saved", error = error.to_string()),
            true,
        ),
    }
}

/// Where a key is saved first: Downloads, else home.
fn save_dir() -> std::path::PathBuf {
    crate::folders::downloads()
        .or_else(|| std::env::var_os("HOME").map(std::path::PathBuf::from))
        .unwrap_or_default()
}

/// A key file's bytes, read no further than the engine takes (`MAX_KEY_BYTES`): a bigger
/// file is no key.
fn read_key_file(path: &std::path::Path) -> std::io::Result<Vec<u8>> {
    use std::io::Read;
    let mut bytes = Vec::new();
    std::fs::File::open(path)?
        .take(openpgp::MAX_KEY_BYTES as u64 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > openpgp::MAX_KEY_BYTES {
        return Err(std::io::Error::other("too large"));
    }
    Ok(bytes)
}

/// Writes a secret key's backup readable by this user only (on Unix; elsewhere the
/// folder's own permissions hold).
fn write_private(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
        options.mode(0o600);
        let mut file = options.open(path)?;
        // A file that was there keeps its mode on open: made private all the same.
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
        file.write_all(bytes)
    }
    #[cfg(not(unix))]
    {
        options.open(path)?.write_all(bytes)
    }
}
