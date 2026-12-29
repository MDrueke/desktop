//! Drafts as an assistant writes them, made the way Nimbra's composer makes them: a reply
//! answers the message it is about (threaded by its Message-ID and References, to the
//! people the composer would put there), goes out from the address the message was sent
//! to, and carries the signature and the quoted message the composer would. What the
//! assistant writes is plain text.

use nimbra_core::composing::{self, Answer};
use nimbra_core::listing::Header;
use nimbra_core::mail::{self, Message, Outgoing, Person, ReplyTo};
use nimbra_core::protection::{Encryption, Protection};
use nimbra_core::settings::{AccountRef, Settings};

/// What kind of message.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    New,
    Reply,
    ReplyAll,
    Forward,
}

impl Kind {
    pub fn parse(text: Option<&str>) -> Result<Kind, String> {
        match text.unwrap_or("new").trim().to_ascii_lowercase().as_str() {
            "" | "new" => Ok(Kind::New),
            "reply" => Ok(Kind::Reply),
            "reply_all" | "replyall" | "reply-all" => Ok(Kind::ReplyAll),
            "forward" => Ok(Kind::Forward),
            other => Err(format!(
                "unknown kind {other}: new, reply, reply_all or forward"
            )),
        }
    }
}

/// What the assistant asked for.
pub struct Asked {
    pub kind: Kind,
    /// Added to whoever a reply goes to; everyone a new message or forward goes to.
    pub to: Vec<String>,
    pub cc: Vec<String>,
    pub bcc: Vec<String>,
    /// `None`: a reply's or forward's own ("Re: …").
    pub subject: Option<String>,
    pub body: String,
}

/// The message answered or forwarded, with its thread.
pub struct About<'a> {
    pub thread_id: &'a str,
    pub subject: &'a str,
    pub message: &'a Message,
    /// "Fri, Nov 21, 2026 at 9:41 PM", as quoted.
    pub date: String,
}

/// The message to save as a draft. `defaults`: what the account's new mail asks for (Sign,
/// Encrypt), as in the composer.
pub fn outgoing(
    settings: &Settings,
    account: &AccountRef,
    defaults: Protection,
    asked: &Asked,
    about: Option<&About>,
) -> Result<Outgoing, String> {
    let own: Vec<String> = account.addresses().into_iter().map(String::from).collect();
    let mut to = Vec::new();
    let mut cc = Vec::new();
    let mut bcc = Vec::new();
    let mut subject = String::new();
    let mut quoted = None;
    let mut quoted_html = None;
    let mut kept = Vec::new();
    let mut reply = None;
    let mut from = account.default_from();
    match (asked.kind, about) {
        (Kind::New, _) => {}
        (_, None) => return Err("a reply or forward needs thread_id (and message_id)".into()),
        (kind, Some(about)) => {
            let header = Header::from_message(about.message);
            let answer = match kind {
                Kind::Reply => Answer::Reply,
                Kind::ReplyAll => Answer::ReplyAll,
                _ => Answer::Forward,
            };
            let reply_to = (!about.message.message_id.is_empty()).then(|| ReplyTo {
                thread_id: about.thread_id.to_string(),
                message_id: about.message.message_id.clone(),
                references: about.message.references.clone(),
            });
            let answered = composing::answer(
                answer,
                &composing::Source {
                    subject: about.subject,
                    sender: about.message.from.label(),
                    header: &header,
                    body: &about.message.blocks,
                    html: about.message.html.as_deref(),
                    reply_to,
                    fallback_to: None,
                    fallback_all: &[],
                },
                &own,
                &about.date,
                settings.quote_replies,
            );
            to = answered.to;
            cc = answered.cc;
            bcc = answered.bcc;
            subject = answered.subject;
            quoted = answered.quoted;
            quoted_html = answered.quoted_html;
            kept = answered.kept;
            reply = answered.reply;
            if kind != Kind::Forward {
                // From the address the message was sent to, as the composer does.
                from = match composing::sent_to(&header, &own) {
                    Some(address) => account.alias(&address).map(|alias| Person {
                        name: alias.name.clone(),
                        address: alias.address.clone(),
                    }),
                    None => account.default_from(),
                };
            }
        }
    }
    add(&mut to, &asked.to);
    add(&mut cc, &asked.cc);
    add(&mut bcc, &asked.bcc);
    if let Some(asked) = asked
        .subject
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        subject = asked.to_string();
    }
    let signature = signature(settings, account, from.as_ref());
    // As the account's new mail asks. An answer to mail that came encrypted goes encrypted
    // too, in the standard it came in (as the composer has it, Sign kept only within one
    // standard): it quotes what it answers, and a forward carries its files.
    let protection = about
        .filter(|_| asked.kind != Kind::New)
        .map(|about| &about.message.security)
        .filter(|security| security.encryption == Encryption::Decrypted)
        .map_or(defaults, |security| Protection {
            sign: defaults.sign && defaults.scheme == security.scheme,
            encrypt: true,
            scheme: security.scheme,
        });
    Ok(Outgoing {
        to: to.join(", "),
        cc: cc.join(", "),
        bcc: bcc.join(", "),
        subject,
        body: text_body(&asked.body, signature.as_deref(), quoted.as_deref()),
        html: Some(html_body(
            &asked.body,
            signature.as_deref(),
            quoted.as_deref(),
            quoted_html.as_deref(),
        )),
        files: Vec::new(),
        kept,
        reply,
        from,
        reply_to: None,
        protection,
    })
}

/// What an assistant changes in its draft: each field given replaces the draft's.
pub struct Rewrite {
    pub to: Option<Vec<String>>,
    pub cc: Option<Vec<String>>,
    pub bcc: Option<Vec<String>>,
    pub subject: Option<String>,
    pub body: Option<String>,
}

/// An assistant's draft written again: its people, subject and text as asked (each kept
/// when not), its thread, quote and files as they were.
pub fn rewritten(
    settings: &Settings,
    account: &AccountRef,
    draft: &mail::Draft,
    asked: Rewrite,
) -> Outgoing {
    let Rewrite {
        to,
        cc,
        bcc,
        subject,
        body,
    } = asked;
    let from = sender(account, draft);
    let signature = signature(settings, account, from.as_ref());
    let written = body.unwrap_or_else(|| written_part(&draft.body, signature.as_deref()));
    let quoted = draft.quoted.as_deref();
    // Keep the saved quote block as the composer does, even on a subject-only edit.
    let quoted_html = quoted
        .and(draft.html.as_deref())
        .and_then(composing::draft_parts)
        .map(|(_, quote)| quote);
    Outgoing {
        to: to
            .map(|list| list.join(", "))
            .unwrap_or_else(|| draft.to.clone()),
        cc: cc
            .map(|list| list.join(", "))
            .unwrap_or_else(|| draft.cc.clone()),
        bcc: bcc
            .map(|list| list.join(", "))
            .unwrap_or_else(|| draft.bcc.clone()),
        subject: subject.unwrap_or_else(|| draft.subject.clone()),
        body: text_body(&written, signature.as_deref(), quoted),
        html: Some(html_body(
            &written,
            signature.as_deref(),
            quoted,
            quoted_html.as_deref(),
        )),
        files: Vec::new(),
        kept: draft.attachments.clone(),
        reply: draft.reply.clone(),
        from,
        reply_to: None,
        protection: draft.protection,
    }
}

/// A draft with these changes, saved nowhere: for the user to look at in Nimbra.
pub fn changed(
    settings: &Settings,
    account: &AccountRef,
    draft: mail::Draft,
    asked: Rewrite,
) -> mail::Draft {
    let body = asked.body.clone();
    let out = rewritten(settings, account, &draft, asked);
    let signature = signature(settings, account, sender(account, &draft).as_ref());
    // The text left alone keeps the formatting it was saved with.
    let (body, html) = match body {
        Some(written) => (text_body(&written, signature.as_deref(), None), out.html),
        None => (draft.body, draft.html),
    };
    mail::Draft {
        to: out.to,
        cc: out.cc,
        bcc: out.bcc,
        subject: out.subject,
        body,
        html,
        ..draft
    }
}

/// Who a draft is from, when that is one of the account's addresses.
fn sender(account: &AccountRef, draft: &mail::Draft) -> Option<Person> {
    draft
        .from
        .clone()
        .filter(|p| account.alias(&p.address).is_some())
}

/// The signature put under what an account writes `from` an address (HTML).
fn signature(settings: &Settings, account: &AccountRef, from: Option<&Person>) -> Option<String> {
    settings
        .default_signature_from(&account.id, from.map(|p| p.address.as_str()))
        .map(|s| s.full_html())
        .filter(|html| !html.trim().is_empty())
}

/// What was written of a saved draft: neither its signature nor what it quotes.
pub fn written(settings: &Settings, account: &AccountRef, draft: &mail::Draft) -> String {
    let signature = signature(settings, account, sender(account, draft).as_ref());
    written_part(&draft.body, signature.as_deref())
        .trim_end()
        .to_string()
}

/// Whether two texts say the same: servers fold lines and trim spaces as they save.
pub fn same_text(one: &str, other: &str) -> bool {
    let words = |text: &str| {
        super::text::clean(text)
            .split_whitespace()
            .map(String::from)
            .collect::<Vec<_>>()
    };
    words(one) == words(other)
}

/// What was written of a draft's text, without the signature the composer put under it.
fn written_part(body: &str, signature: Option<&str>) -> String {
    let body = match body.split_once("\n\n-- \n") {
        Some((written, _)) => written,
        None => body,
    };
    match signature.map(nimbra_core::signature::to_text) {
        Some(sig) if !sig.is_empty() => body.trim_end().trim_end_matches(&sig).to_string(),
        _ => body.to_string(),
    }
}

/// Adds addresses not there yet (any case).
fn add(list: &mut Vec<String>, more: &[String]) {
    for address in more.iter().map(|a| a.trim()).filter(|a| !a.is_empty()) {
        if !list.iter().any(|a| a.eq_ignore_ascii_case(address)) {
            list.push(address.to_string());
        }
    }
}

/// The text part: what was written, the signature after the usual "-- " line, the quote.
fn text_body(written: &str, signature: Option<&str>, quoted: Option<&str>) -> String {
    let mut body = written.trim_end().to_string();
    if let Some(signature) = signature.map(nimbra_core::signature::to_text)
        && !signature.is_empty()
    {
        body.push_str("\n\n-- \n");
        body.push_str(&signature);
    }
    if let Some(quoted) = quoted {
        body.push_str("\n\n");
        body.push_str(quoted);
    }
    body
}

fn html_body(
    written: &str,
    signature: Option<&str>,
    quoted: Option<&str>,
    quoted_html: Option<&str>,
) -> String {
    let written = nimbra_core::rich::text_to_html(written.trim_end());
    match quoted_html {
        Some(quote) => composing::message_html_quoting(&written, signature, quote),
        None => composing::message_html(&written, signature, quoted),
    }
}

/// Addresses as given: a list, or one string with commas.
pub fn addresses(list: Option<Vec<String>>) -> Vec<String> {
    list.unwrap_or_default()
        .iter()
        .flat_map(|item| item.split(','))
        .map(|a| a.trim().to_string())
        .filter(|a| !a.is_empty())
        .collect()
}

/// Every address is one (`name <a@b.c>` or `a@b.c`): an assistant's typo never becomes a
/// recipient.
pub fn check_addresses(list: &[String]) -> Result<(), String> {
    for item in list {
        let address = item
            .rsplit_once('<')
            .map(|(_, rest)| rest.trim_end_matches('>'))
            .unwrap_or(item)
            .trim();
        let valid = address
            .split_once('@')
            .is_some_and(|(user, domain)| !user.is_empty() && domain.contains('.'))
            && !address.contains(char::is_whitespace);
        if !valid {
            return Err(format!("{item} isn't an email address"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account() -> AccountRef {
        serde_json::from_value(serde_json::json!({"id": "", "email": "me@example.com"}))
            .expect("account")
    }

    fn message() -> Message {
        let fake = nimbra_core::testing::Fake::new("me@example.com");
        fake.add(nimbra_core::testing::Fake::thread("t1", &["INBOX"], 1_000));
        use nimbra_core::mail::Provider;
        fake.thread("t1").expect("thread").remove(0)
    }

    #[test]
    fn a_new_message_goes_to_whom_it_was_asked_to() {
        let asked = Asked {
            kind: Kind::New,
            to: vec!["ana@example.com".into()],
            cc: Vec::new(),
            bcc: Vec::new(),
            subject: Some("Lunch".into()),
            body: "Tomorrow?\n\nBest".into(),
        };
        let out = outgoing(
            &Settings::default(),
            &account(),
            Protection::default(),
            &asked,
            None,
        )
        .unwrap();
        assert_eq!(out.to, "ana@example.com");
        assert_eq!(out.subject, "Lunch");
        assert_eq!(out.body, "Tomorrow?\n\nBest");
        assert!(out.reply.is_none());
        assert!(out.html.unwrap().contains("<div>Tomorrow?</div>"));
    }

    #[test]
    fn a_reply_is_threaded_and_addressed_like_the_composers() {
        let message = message();
        let asked = Asked {
            kind: Kind::Reply,
            to: Vec::new(),
            cc: vec!["boss@example.com".into()],
            bcc: Vec::new(),
            subject: None,
            body: "Thanks!".into(),
        };
        let about = About {
            thread_id: "t1",
            subject: "Subject t1",
            message: &message,
            date: "Tue".into(),
        };
        let out = outgoing(
            &Settings::default(),
            &account(),
            Protection::default(),
            &asked,
            Some(&about),
        )
        .unwrap();
        assert_eq!(out.subject, "Re: Subject t1");
        assert!(out.to.contains("t1@example.com"), "{}", out.to);
        assert_eq!(out.cc, "boss@example.com");
        if !message.message_id.is_empty() {
            assert_eq!(out.reply.as_ref().unwrap().thread_id, "t1");
        }
    }

    #[test]
    fn a_draft_asks_for_what_the_accounts_new_mail_does() {
        use nimbra_core::protection::Scheme;
        let mut source = message();
        let asked = |kind| Asked {
            kind,
            to: vec!["ana@example.com".into()],
            cc: Vec::new(),
            bcc: Vec::new(),
            subject: None,
            body: "Yes".into(),
        };
        let written = |source: &Message, defaults, kind| {
            let about = About {
                thread_id: "t1",
                subject: "Plan",
                message: source,
                date: "Tue".into(),
            };
            let about = (kind != Kind::New).then_some(&about);
            outgoing(
                &Settings::default(),
                &account(),
                defaults,
                &asked(kind),
                about,
            )
            .unwrap()
            .protection
        };
        let signs = Protection {
            sign: true,
            scheme: Scheme::OpenPgp,
            ..Default::default()
        };
        let both = Protection {
            encrypt: true,
            ..signs
        };
        for kind in [Kind::New, Kind::Reply, Kind::Forward] {
            for defaults in [Protection::default(), signs, both] {
                assert_eq!(written(&source, defaults, kind), defaults, "{kind:?}");
            }
        }
        // Encrypted mail's answer keeps the account's Sign, but not in another standard.
        source.security.encryption = Encryption::Decrypted;
        source.security.scheme = Scheme::OpenPgp;
        assert_eq!(written(&source, signs, Kind::Reply), both);
        source.security.scheme = Scheme::Smime;
        let answer = written(&source, signs, Kind::Reply);
        assert!(answer.encrypt && !answer.sign);
        assert_eq!(answer.scheme, Scheme::Smime);
    }

    #[test]
    fn an_answer_to_encrypted_mail_is_encrypted_as_it_came() {
        use nimbra_core::protection::Scheme;
        let mut source = message();
        let answer = |source: &Message, kind| {
            let about = About {
                thread_id: "t1",
                subject: "Plan",
                message: source,
                date: "Tue".into(),
            };
            let asked = Asked {
                kind,
                to: vec!["ana@example.com".into()],
                cc: Vec::new(),
                bcc: Vec::new(),
                subject: None,
                body: "Yes".into(),
            };
            let out = outgoing(
                &Settings::default(),
                &account(),
                Protection::default(),
                &asked,
                Some(&about),
            )
            .unwrap();
            out.protection
        };
        for kind in [Kind::Reply, Kind::ReplyAll, Kind::Forward] {
            source.security.encryption = Encryption::None;
            assert!(!answer(&source, kind).any());
            for scheme in [Scheme::Smime, Scheme::OpenPgp] {
                source.security.encryption = Encryption::Decrypted;
                source.security.scheme = scheme;
                let asked = answer(&source, kind);
                assert!(asked.encrypt, "{kind:?}");
                assert_eq!(asked.scheme, scheme);
            }
        }
    }

    // Read both alternatives as a saved IMAP draft. The fake provider doesn't split quotes.
    fn reopen(out: &Outgoing) -> mail::Draft {
        let raw = format!(
            "MIME-Version: 1.0\r\nContent-Type: multipart/alternative; boundary=parts\r\n\r\n\
             --parts\r\nContent-Type: text/plain; charset=utf-8\r\n\r\n{}\r\n\
             --parts\r\nContent-Type: text/html; charset=utf-8\r\n\r\n{}\r\n--parts--\r\n",
            out.body,
            out.html.as_deref().unwrap(),
        );
        nimbra_core::mime::draft(raw.as_bytes(), "d", "m", "t1", &Default::default()).unwrap()
    }

    fn edit(draft: &mail::Draft, body: Option<&str>) -> Outgoing {
        rewritten(
            &Settings::default(),
            &account(),
            draft,
            Rewrite {
                to: None,
                cc: None,
                bcc: None,
                subject: Some("Edited".into()),
                body: body.map(str::to_string),
            },
        )
    }

    #[test]
    fn updating_replies_and_forwards_keeps_the_original_html_quote() {
        let mut source = message();
        let html = r#"<a href="https://example.com/plan"><b>Plan</b></a>"#;
        source.blocks = nimbra_core::rich::from_html(html);
        source.html = Some(html.into());
        let about = About {
            thread_id: "t1",
            subject: "Plan",
            message: &source,
            date: "Tue".into(),
        };
        for kind in [Kind::Reply, Kind::ReplyAll, Kind::Forward] {
            let asked = Asked {
                kind,
                to: vec!["ana@example.com".into()],
                cc: Vec::new(),
                bcc: Vec::new(),
                subject: None,
                body: "First".into(),
            };
            let out = outgoing(
                &Settings::default(),
                &account(),
                Protection::default(),
                &asked,
                Some(&about),
            )
            .unwrap();
            let mut draft = reopen(&out);
            let (_, quote) = composing::draft_parts(draft.html.as_deref().unwrap()).unwrap();
            assert!(quote.contains("https://example.com/plan"));
            let plain = draft.quoted.clone().unwrap();
            for body in [Some("Second"), None, Some("Third")] {
                let updated = edit(&draft, body);
                let html = updated.html.as_deref().unwrap();
                assert_eq!(composing::draft_parts(html).unwrap().1, quote, "{kind:?}");
                let expected = body.unwrap_or("Second");
                assert_eq!(html.matches("https://example.com/plan").count(), 1);
                assert_eq!(updated.subject, "Edited");
                assert_eq!(updated.body, format!("{expected}\n\n{plain}"));
                assert!(html.contains(expected));
                draft = reopen(&updated);
                assert_eq!(draft.quoted.as_ref(), Some(&plain));
            }
        }
    }

    #[test]
    fn updating_without_a_recognizable_html_quote_falls_back_to_text() {
        let mut draft = reopen(&Outgoing {
            body: "Old\n\n> Plain quote".into(),
            html: Some("<div>Old</div>".into()),
            ..Default::default()
        });
        for html in [draft.html.take(), None] {
            draft.html = html;
            let updated = edit(&draft, Some("New"));
            assert_eq!(updated.body, "New\n\n> Plain quote");
            assert!(updated.html.unwrap().contains("Plain quote"));
        }
    }

    #[test]
    fn a_reply_needs_its_message() {
        let asked = Asked {
            kind: Kind::Reply,
            to: Vec::new(),
            cc: Vec::new(),
            bcc: Vec::new(),
            subject: None,
            body: String::new(),
        };
        assert!(
            outgoing(
                &Settings::default(),
                &account(),
                Protection::default(),
                &asked,
                None
            )
            .is_err()
        );
    }

    #[test]
    fn only_addresses_are_recipients() {
        assert!(check_addresses(&["Ana <ana@example.com>".into(), "b@c.io".into()]).is_ok());
        assert!(check_addresses(&["ana at example".into()]).is_err());
        assert!(check_addresses(&["a b@c.io".into()]).is_err());
        assert_eq!(
            addresses(Some(vec!["a@b.co, c@d.co".into(), " ".into()])),
            vec!["a@b.co".to_string(), "c@d.co".to_string()]
        );
    }

    #[test]
    fn the_signature_is_not_written_twice() {
        assert_eq!(written_part("Hi\n\n-- \nAna", None), "Hi");
        assert_eq!(written_part("Hi", None), "Hi");
    }
}
