//! Scam and look-alike warnings in the reader (`nimbra_core::scam`): for a strong sign a
//! banner under the subject that says why, with Move to spam and Trust this sender, and
//! a shield in place of the sender's picture; for a quiet one a line under the subject. The
//! checks read the latest message against what the account's mail says of its senders.

use std::collections::{HashMap, HashSet};
use std::time::{Duration, Instant};

use nimbra_core::listing::Header;
use nimbra_core::scam::{self, Level, Sign, Verdict};

use super::reader_keys::AsStop as _;
use super::*;

/// How long an account's senders are used before they are asked for again: they change
/// only as mail arrives, and asking copies them.
const SENDERS_FOR: Duration = Duration::from_secs(30);

/// The most conversations whose result is kept (`Cache::verdicts`).
const MOST_VERDICTS: usize = 2_000;

/// How long after launch the history of senders is learnt (`start_learning`), so the
/// accounts are open and launching is left alone.
const LEARN_AFTER: Duration = Duration::from_secs(90);

/// How often the inbox's kept conversations are looked over for any not checked yet
/// (`check_inboxes`): new mail, and mail the fill has kept since.
const INBOX_EVERY: Duration = Duration::from_secs(120);

/// The most inbox conversations of an account looked over, newest first.
const MOST_INBOX: usize = 50_000;

/// The most conversations of an account read and checked in one round: about a second of
/// work, so a large inbox is checked over some minutes, newest first, rather than at once.
const MOST_A_ROUND: usize = 1_000;

/// A while after launch: teaches each account's history of senders from the mail already kept
/// on this computer (genuine senders, and who the user wrote to), once for each account, as
/// it otherwise learns only from mail as it arrives or opens.
pub(super) fn start_learning(cx: &mut Context<Nimbra>) {
    cx.spawn(async move |this, cx| {
        cx.background_executor().timer(LEARN_AFTER).await;
        let Ok(jobs) = this.update(cx, |this, _| {
            this.settings
                .accounts
                .iter()
                .filter_map(|a| {
                    let db = this.db_of(&a.id)?;
                    let client = this.client_for(Some(&a.id))?;
                    Some((db, client, this.own_addresses(&a.id)))
                })
                .collect::<Vec<_>>()
        }) else {
            return;
        };
        let learnt = cx
            .background_spawn(async move {
                // Not Done, whose mail All Mail has too: a page of it read here would have
                // the store keep Done up to date from then on, though never opened.
                let views = [View::Inbox, View::AllMail];
                let mut learnt = false;
                for (db, client, own) in jobs {
                    if !client.senders().learnt_kept()
                        && let Ok(kept) = scam::kept(&db, &own, &views, 50_000)
                    {
                        client.learn_kept(&kept);
                        learnt = true;
                    }
                }
                learnt
            })
            .await;
        if learnt {
            // Rows of thousands of conversations were read.
            crate::memory::settle();
            this.update(cx, |this, cx| {
                *this.scam.borrow_mut() = Cache::default();
                cx.notify();
            })
            .ok();
        }
        // With what was learnt: checked by less, a genuine sender could look like a stranger.
        loop {
            if check_inboxes(&this, cx).await.is_err() {
                return;
            }
            cx.background_executor().timer(INBOX_EVERY).await;
        }
    })
    .detach();
}

/// Checks each account's inbox conversations kept with their messages that aren't checked
/// yet, as the reader would (`kept_found`), so the list shows the shield on a warned one
/// before it is opened. On this computer's kept mail alone, never the network; a
/// conversation whose messages aren't kept yet waits for a later round. Err once the window
/// is gone.
pub(super) async fn check_inboxes(
    this: &gpui::WeakEntity<Nimbra>,
    cx: &mut gpui::AsyncApp,
) -> Result<(), ()> {
    let (jobs, generation) = this
        .update(cx, |this, _| {
            let cache = this.scam.borrow();
            let jobs = this
                .settings
                .accounts
                .iter()
                .filter_map(|a| {
                    let db = this.db_of(&a.id)?;
                    let client = this.client_for(Some(&a.id))?;
                    let prefix = format!("{}/", a.id);
                    let checked: HashSet<String> = cache
                        .checked
                        .iter()
                        .filter(|key| key.starts_with(&prefix))
                        .cloned()
                        .collect();
                    Some((a.id.clone(), db, client, this.own_addresses(&a.id), checked))
                })
                .collect::<Vec<_>>();
            (jobs, cache.generation)
        })
        .map_err(|_| ())?;
    if jobs.is_empty() {
        return Ok(());
    }
    let found = cx
        .background_spawn(async move {
            let mut out = Vec::new();
            for (account, db, client, own, checked) in jobs {
                let senders = client.senders();
                let own = |header: &Header| own_message(header, &own);
                let mut cursor: Option<String> = None;
                let (mut taken, mut read) = (0, 0);
                loop {
                    let Ok(page) = db.page(View::Inbox, None, cursor.as_deref(), 500) else {
                        break;
                    };
                    taken += page.rows.len();
                    for row in &page.rows {
                        let key = inbox_key(&account, row);
                        if checked.contains(&key) {
                            continue;
                        }
                        let Some(kept) = db.thread_listed(row).ok().flatten() else {
                            continue;
                        };
                        if !kept.loaded {
                            continue;
                        }
                        out.push((key, kept_found(&kept, own, &senders)));
                        read += 1;
                        if read >= MOST_A_ROUND {
                            break;
                        }
                    }
                    if read >= MOST_A_ROUND {
                        break;
                    }
                    cursor = page.cursor;
                    if cursor.is_none()
                        || page.at_edge
                        || page.rows.is_empty()
                        || taken >= MOST_INBOX
                    {
                        break;
                    }
                }
            }
            out
        })
        .await;
    if found.is_empty() {
        return Ok(());
    }
    // The messages of a few thousand conversations were read.
    crate::memory::settle();
    this.update(cx, |this, cx| {
        let mut cache = this.scam.borrow_mut();
        // Worked out before the senders changed (one trusted, or learnt): not used.
        if cache.generation != generation {
            return;
        }
        let warned = found.iter().any(|(_, f)| f.is_some());
        for (key, found) in found {
            if let Some(found) = found {
                cache.inbox.insert(key.clone(), found);
            }
            cache.checked.insert(key);
        }
        drop(cache);
        if warned {
            cx.notify();
        }
    })
    .map_err(|_| ())
}

/// The key a conversation of the inbox is checked under: a new message changes it.
fn inbox_key(account: &str, row: &crate::data::Row) -> String {
    let id = row.id.as_deref().unwrap_or_default();
    format!("{account}/{id}/{}", row.message_count)
}

/// Whether the account wrote a message, by its addresses `own`: as `Nimbra::scam_own`.
fn own_message(header: &Header, own: &[String]) -> bool {
    let from = header.from.address.trim();
    header.own_copy
        || header.draft
        || (header.authenticity != mail::Authenticity::Fail
            && !from.is_empty()
            && own.iter().any(|o| o.trim().eq_ignore_ascii_case(from)))
}

/// What the checks find in a conversation read with its messages: its latest message the
/// user didn't write (a reply of theirs must not hide a warning about what it answers), with
/// its text and its HTML, against `senders`. `own` says which messages the user wrote.
fn kept_found(
    row: &crate::data::Row,
    own: impl Fn(&Header) -> bool,
    senders: &scam::Senders,
) -> Option<Found> {
    let (header, blocks, html) = std::iter::once((&row.header, &row.body[..], row.html.as_deref()))
        .chain(
            row.earlier
                .iter()
                .map(|e| (&e.header, &e.blocks[..], e.html.as_deref())),
        )
        .find(|(header, ..)| !own(header))?;
    let mine = std::iter::once(&row.header)
        .chain(row.earlier.iter().map(|e| &e.header))
        .filter(|h| own(h));
    let input = scam::Input {
        answered: scam::answered(&header.from.address, mine),
        subject: &row.subject,
        html,
        ..scam::Input::of_header(header, blocks)
    };
    found(&input, senders)
}

/// What the checks found, by message, and each account's senders as last asked for.
pub(super) struct Cache {
    senders: HashMap<String, (Instant, std::rc::Rc<scam::Senders>)>,
    verdicts: HashMap<String, Option<Found>>,
    /// What `check_inboxes` found in the inbox's kept conversations, by `inbox_key`: only
    /// those warned about.
    inbox: HashMap<String, Found>,
    /// The inbox conversations it checked, by `inbox_key`.
    checked: HashSet<String>,
    /// Which cache this is: one made anew (`Cache::default`) when the senders changed, so a
    /// round of `check_inboxes` worked out with the old ones is not used.
    generation: u64,
}

impl Default for Cache {
    fn default() -> Self {
        static MADE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        Cache {
            senders: HashMap::new(),
            verdicts: HashMap::new(),
            inbox: HashMap::new(),
            checked: HashSet::new(),
            generation: MADE.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        }
    }
}

/// What the checks found in a conversation.
#[derive(Clone)]
struct Found {
    verdict: Verdict,
    /// Trusting its sender takes the red warning away: not with a disguised file, nor for
    /// a message that isn't from the sender it names.
    trust_helps: bool,
}

/// The reason a sign gives, in the reader's words.
pub(super) fn reason(sign: &Sign) -> SharedString {
    match sign {
        Sign::LookAlike { domain, like } => t!("scam-look-alike", domain = domain, like = like),
        Sign::NameInDomain { domain, like } => {
            t!("scam-name-in-domain", domain = domain, like = like)
        }
        Sign::OtherEnding { domain, like } => {
            t!("scam-other-ending", domain = domain, like = like)
        }
        Sign::ClaimsCompany { name, domain, .. } => {
            t!("scam-claims-company", name = name, domain = domain)
        }
        Sign::PersonalMailbox { name, address, .. } => {
            t!("scam-personal-mailbox", name = name, address = address)
        }
        Sign::UnreadableSender { name, .. } => t!("scam-unreadable-sender", name = name),
        Sign::HostedPage { opens, .. } => t!("scam-hosted-page", opens = opens),
        Sign::LinkMismatch { shown, opens } => {
            t!("scam-link-mismatch", shown = shown, opens = opens)
        }
        Sign::OpensLookAlike { like, opens } => {
            t!("scam-opens-look-alike", like = like, opens = opens)
        }
        Sign::LinkLookAlike { shown, opens } => {
            t!("scam-link-look-alike", shown = shown, opens = opens)
        }
        Sign::NumberLink { opens } => t!("scam-number-link", opens = opens),
        Sign::FailedChecks { domain } => t!("scam-failed-checks", domain = domain),
        Sign::KnownName {
            name,
            address,
            usual,
        } => {
            t!(
                "scam-known-name",
                name = name,
                address = address,
                usual = usual
            )
        }
        Sign::AddressInName { name } => t!("scam-address-in-name", name = name),
        Sign::RiskyFile { name } => t!("scam-risky-file", name = name),
        Sign::RepliesElsewhere { address } => t!("scam-replies-elsewhere", address = address),
        Sign::FirstFromDomain { domain } => t!("scam-first-from-domain", domain = domain),
        Sign::Nameless { domain, opens } => {
            t!("scam-nameless", domain = domain, opens = opens)
        }
        Sign::HiddenText => t!("scam-hidden-text"),
        Sign::ImpossibleAddress { address } => {
            t!("scam-impossible-address", address = address)
        }
        Sign::OddLetters { text } => t!("scam-odd-letters", text = text),
        Sign::YourName { name } => t!("scam-your-name", name = name),
        Sign::MailboxNotice => t!("scam-mailbox-notice"),
        Sign::GreetsByAddress => t!("scam-greets-by-address"),
        Sign::OnlyPicture => t!("scam-only-picture"),
    }
}

/// A strong warning's heading: about the company it names, when it names one.
pub(super) fn title(verdict: &Verdict) -> SharedString {
    match company(verdict) {
        Some(site) => t!("scam-title-company", company = site),
        None => t!("scam-title"),
    }
}

/// The company a warning is about, when a sign names one: "This might not be from …".
fn company(verdict: &Verdict) -> Option<String> {
    verdict.signs.iter().find_map(|sign| match sign {
        Sign::ClaimsCompany { site, .. }
        | Sign::PersonalMailbox { site, .. }
        | Sign::UnreadableSender { site, .. }
        | Sign::HostedPage { site, .. } => Some(site.clone()),
        Sign::LookAlike { like, .. }
        | Sign::NameInDomain { like, .. }
        | Sign::OtherEnding { like, .. }
        | Sign::OpensLookAlike { like, .. } => Some(like.clone()),
        _ => None,
    })
}

/// The whole text of the link that the piece `range` of `block` is in: a link with bold
/// letters in it is several spans, and none of them alone may read as the address shown.
pub(super) fn whole_link(block: &Block, range: &std::ops::Range<usize>) -> String {
    let Some(at) = block.spans.iter().position(|span| span.range == *range) else {
        return String::new();
    };
    let link = &block.spans[at].link;
    let joined = |a: &rich::Span, b: &rich::Span| a.range.end == b.range.start && b.link == *link;
    let mut first = at;
    while first > 0
        && block.spans[first - 1].link == *link
        && joined(&block.spans[first - 1], &block.spans[first])
    {
        first -= 1;
    }
    let mut last = at;
    while let Some(next) = block.spans.get(last + 1)
        && joined(&block.spans[last], next)
    {
        last += 1;
    }
    let whole = block.spans[first].range.start..block.spans[last].range.end;
    let text = block.text.get(whole).unwrap_or_default();
    text.trim().to_string()
}

/// The links to `href` in the text of `mail`, each with its message and its text: what a
/// click in its web view is checked by, which says only where the link goes. Addresses are
/// compared as the web view writes them.
pub(super) fn link_texts<'a>(mail: &'a Mail, href: &str) -> Vec<(&'a Header, String)> {
    let normal = |link: &str| {
        url::Url::parse(link.trim())
            .map(|u| u.to_string())
            .unwrap_or_else(|_| link.trim().to_string())
    };
    let wanted = normal(href);
    std::iter::once((&mail.header, &mail.body[..]))
        .chain(mail.earlier.iter().map(|e| (&e.header, &e.blocks[..])))
        .flat_map(|(header, blocks)| blocks.iter().map(move |block| (header, block)))
        .flat_map(|(header, block)| block.spans.iter().map(move |span| (header, block, span)))
        .filter(|(_, _, span)| span.link.as_deref().is_some_and(|l| normal(l) == wanted))
        .map(|(header, block, span)| (header, whole_link(block, &span.range)))
        .collect()
}

/// What a click on a link in a message is checked against: the sites it may open without
/// asking (`scam::link_allowances`), and whether the message is warned about, when any link
/// whose text shows another site asks; otherwise only one opening a look-alike of it does.
pub(super) struct LinkCheck {
    pub(super) allowed: Vec<String>,
    pub(super) warned: bool,
}

impl LinkCheck {
    /// The site a link's text (`shown`) names and the one it opens, when to ask first.
    pub(super) fn warning(&self, shown: &str, link: &str) -> Option<(String, String)> {
        if self.warned {
            scam::link_warning(shown, link, &self.allowed)
        } else {
            scam::link_imitation(shown, link, &self.allowed)
        }
    }
}

/// A shield on a light red circle, in place of a warned sender's picture.
pub(super) fn shield_face(t: &Theme, size: f32) -> AnyElement {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(dp(size))
        .rounded_full()
        .bg(t.rose.opacity(0.16))
        .child(icon("shield-alert", size * 0.58, t.rose))
        .into_any_element()
}

/// What the checks find in `input`, and whether trusting its sender would help.
fn found(input: &scam::Input, senders: &scam::Senders) -> Option<Found> {
    let verdict = scam::check(input, senders)?;
    let trust_helps = verdict.level == Level::Strong && {
        let mut trusting = senders.clone();
        trusting.trust(&input.from.address);
        scam::check(input, &trusting).is_none_or(|v| v.level != Level::Strong)
    };
    Some(Found {
        verdict,
        trust_helps,
    })
}

impl Nimbra {
    /// An account's senders (`scam::Senders`), asked for again once `SENDERS_FOR` has passed;
    /// what the checks found is worked out anew then.
    pub(super) fn scam_senders(&self, account: &str) -> std::rc::Rc<scam::Senders> {
        let mut cache = self.scam.borrow_mut();
        if let Some((at, senders)) = cache.senders.get(account)
            && at.elapsed() < SENDERS_FOR
        {
            return senders.clone();
        }
        // Not connected yet: asked for again at the next draw.
        let Some(client) = self.client_for(Some(account)) else {
            return Default::default();
        };
        let senders = std::rc::Rc::new(client.senders());
        // The same as before, most often: what was found with them still holds.
        if let Some((at, before)) = cache.senders.get_mut(account)
            && *before == senders
        {
            *at = Instant::now();
            return before.clone();
        }
        let prefix = format!("{account}/");
        cache.verdicts.retain(|key, _| !key.starts_with(&prefix));
        cache
            .senders
            .insert(account.to_string(), (Instant::now(), senders.clone()));
        senders
    }

    /// Whether the account wrote a message from `header`: its own copy, or from one of its
    /// addresses, unless it failed the checks: anyone can put the user's address in From.
    pub(super) fn scam_own(&self, account: &str, header: &Header) -> bool {
        let from = header.from.address.trim();
        header.own_copy
            || header.draft
            || (header.authenticity != mail::Authenticity::Fail
                && (self.account_ref(account).is_some_and(|a| a.owns(from))
                    || self
                        .email_of(account)
                        .is_some_and(|me| from.eq_ignore_ascii_case(&me))))
    }

    /// The message of a conversation the checks read: its latest one the user didn't write
    /// (a reply of theirs must not hide a warning about what it answers), with its text and
    /// its HTML.
    fn scam_message<'a>(
        &self,
        account: &str,
        m: &'a Mail,
    ) -> Option<(&'a Header, &'a [Block], Option<&'a str>)> {
        std::iter::once((&m.header, &m.body[..], m.html.as_deref()))
            .chain(
                m.earlier
                    .iter()
                    .map(|e| (&e.header, &e.blocks[..], e.html.as_deref())),
            )
            .find(|(header, ..)| !self.scam_own(account, header))
    }

    /// The place in a conversation (0 the latest, k + 1 is `earlier[k]`) of the message a
    /// warning is about: the one `scam_message` reads.
    pub(super) fn scam_place(&self, m: &Mail) -> Option<usize> {
        let account = self.account_of(m);
        std::iter::once(&m.header)
            .chain(m.earlier.iter().map(|e| &e.header))
            .position(|header| !self.scam_own(account, header))
    }

    /// What the checks find in a conversation (`scam_message`), worked out once for it. For
    /// a row whose messages aren't read yet, from what the list knows of its sender. None
    /// for the account's own mail, Drafts and sample data.
    pub(super) fn scam_verdict(&self, m: &Mail) -> Option<Verdict> {
        self.scam_found(m).map(|found| found.verdict)
    }

    /// Whether a conversation has the strong warning: the banner, and the shield in the list.
    pub(super) fn scam_warned(&self, m: &Mail) -> bool {
        self.scam_verdict(m)
            .is_some_and(|verdict| verdict.level == Level::Strong)
    }

    fn scam_found(&self, m: &Mail) -> Option<Found> {
        // A row of Drafts names who the draft is for. Another window's mail is still checked.
        if self.is_demo() || (self.in_drafts() && self.mails.iter().any(|row| row.id == m.id)) {
            return None;
        }
        let account = self.account_of(m).to_string();
        let senders = self.scam_senders(&account);
        let row_only = !m.loaded;
        let id = m.id.as_deref().unwrap_or_default();
        // With what a new message in the conversation changes. A Message-ID may be missing,
        // or another message's: it is the sender's to write.
        let key = if row_only {
            let from = &m.sender_address;
            format!("{account}/row/{id}/{from}/{:?}", m.authenticity)
        } else {
            let (header, html) = (&m.header, m.html.as_ref().map_or(0, |html| html.len()));
            format!(
                "{account}/{id}/{}/{}/{}/{}/{html}/{}",
                header.message_id,
                header.key,
                header.from.address,
                m.body.len(),
                m.earlier.len()
            )
        };
        // Not read yet, but checked with its kept messages in the background
        // (`check_inboxes`): that says more than its row.
        if row_only {
            let cache = self.scam.borrow();
            let inbox = inbox_key(&account, m);
            if cache.checked.contains(&inbox) {
                return cache.inbox.get(&inbox).cloned();
            }
        }
        if let Some(found) = self.scam.borrow().verdicts.get(&key) {
            return found.clone();
        }
        let found = if row_only {
            let from = mail::Person {
                name: m.sender.clone(),
                address: m.sender_address.clone(),
            };
            let header = Header {
                from,
                authenticity: m.authenticity,
                ..Header::default()
            };
            if m.sender_address.is_empty() || self.scam_own(&account, &header) {
                None
            } else {
                let input = scam::Input {
                    subject: &m.subject,
                    ..scam::Input::of_header(&header, &[])
                };
                found(&input, &senders)
            }
        } else {
            kept_found(m, |h| self.scam_own(&account, h), &senders)
        };
        let verdicts = &mut self.scam.borrow_mut().verdicts;
        // More than are drawn again soon: a long scroll never piles them up.
        if verdicts.len() >= MOST_VERDICTS {
            verdicts.clear();
        }
        verdicts.insert(key, found.clone());
        found
    }

    /// For a click on a link in a message from `header`: what it is checked against
    /// (`LinkCheck`). None: no click in it asks (own mail, trusted senders).
    pub(super) fn link_allowances(
        &self,
        account: &str,
        header: &Header,
        warned: bool,
    ) -> Option<std::rc::Rc<LinkCheck>> {
        if self.scam_own(account, header) {
            return None;
        }
        let senders = self.scam_senders(account);
        let allowed = scam::link_allowances(&scam::Input::of_header(header, &[]), &senders)?;
        Some(std::rc::Rc::new(LinkCheck { allowed, warned }))
    }

    /// Trusts the warned message's sender from now on, and draws again without the warning
    /// once that is kept.
    fn trust_sender(&mut self, address: String, account: &str, cx: &mut Context<Self>) {
        self.tell_scam(account, cx, move |client| client.trust_sender(&address));
    }

    /// Has the account note something of a sender (`tell`), and checks anew once it is kept.
    fn tell_scam(
        &self,
        account: &str,
        cx: &mut Context<Self>,
        tell: impl FnOnce(&mail::Client) + Send + 'static,
    ) {
        let Some(client) = self.client_for(Some(account)) else {
            return;
        };
        cx.spawn(async move |this, cx| {
            cx.background_spawn(async move { tell(client.as_ref()) })
                .await;
            this.update(cx, |this, cx| {
                *this.scam.borrow_mut() = Cache::default();
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Whether the warned conversation can go to Spam: not from Spam itself, Trash or a file.
    pub(super) fn scam_can_spam(&self, m: &Mail) -> bool {
        let spam = Some(mail::Change::Spam);
        let account = self.account_of(m);
        let listed = self.row_of(&message_window::key_of(m), account).is_some();
        !crate::eml_files::is_file_mail(m)
            && self.spam_change_of(m) == spam
            && (!listed || self.spam_change() == spam)
    }

    /// Moves the warned conversation `m` to Spam, by its id where the list doesn't have it
    /// (a message window's), after which its sender's domain never counts as one the user
    /// knows. Whether it moved: a sender is reported only with their message.
    fn scam_to_spam(
        &mut self,
        (address, authenticity): (String, mail::Authenticity),
        m: &Mail,
        cx: &mut Context<Self>,
    ) -> bool {
        let account = self.account_of(m).to_string();
        let change = mail::Change::Spam;
        let row = self.row_of(&message_window::key_of(m), &account);
        match row.filter(|row| !self.done[*row]) {
            Some(row) => self.remove_thread(row, change, cx),
            None if !self.change_unlisted(m, &account, change, cx) => return false,
            None => {}
        }
        self.tell_scam(&account, cx, move |client| {
            client.report_sender(&address, authenticity)
        });
        true
    }

    /// A conversation is moved out of Spam, by Undo or Not spam: what `scam_to_spam` noted
    /// of its sender no longer holds.
    pub(super) fn scam_not_spam(&mut self, m: &Mail, cx: &mut Context<Self>) {
        let account = self.account_of(m).to_string();
        let address = match self.scam_message(&account, m) {
            Some((header, ..)) if !header.from.address.is_empty() => header.from.address.clone(),
            _ => m.sender_address.clone(),
        };
        self.tell_scam(&account, cx, move |client| client.unreport_sender(&address));
    }

    /// The warning under the subject (`scam_verdict`): a banner for a strong sign, a line
    /// for a quiet one, nothing otherwise.
    pub(super) fn scam_card(&self, t: &Theme, m: &Mail, cx: &mut Context<Self>) -> Option<Div> {
        let Found {
            verdict,
            trust_helps,
        } = self.scam_found(m)?;
        let reasons: Vec<SharedString> = verdict.signs.iter().map(reason).collect();
        if verdict.level == Level::Quiet {
            let line: SharedString = format!("{} {}", t!("scam-careful"), reasons.join(" ")).into();
            return Some(
                super::reading::notice(t, Some(t.amber)).child(
                    div()
                        .id("scam-line")
                        .flex_1()
                        .min_w(dp(0.))
                        .role(gpui::Role::Label)
                        .aria_value(line.clone())
                        .flex()
                        .items_start()
                        .gap(dp(12.))
                        .child(icon("shield-alert", 18., t.amber).mt(dp(1.)))
                        .child(div().flex_1().min_w(dp(0.)).child(line)),
                ),
            );
        }
        let title = title(&verdict);
        let account = self.account_of(m).to_string();
        let sender = self
            .scam_message(&account, m)
            .map(|(header, ..)| header.from.address.clone())
            .unwrap_or_else(|| m.sender_address.clone());
        let trusted = (sender.clone(), account.clone());
        let authenticity = self
            .scam_message(&account, m)
            .map_or(m.authenticity, |(header, ..)| header.authenticity);
        let spam = ((sender, authenticity), m.clone());
        let can_spam = self.scam_can_spam(m);
        Some(
            super::reading::notice(t, Some(t.rose))
                .items_start()
                .child(icon("shield-alert", 18., t.rose).mt(dp(1.)))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(dp(6.))
                        .flex_1()
                        .min_w(dp(0.))
                        .child(
                            div()
                                .id("scam-title")
                                .role(gpui::Role::Label)
                                .aria_value(title.clone())
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(title),
                        )
                        .children(reasons.into_iter().enumerate().map(|(i, line)| {
                            div()
                                .id(("scam-reason", i))
                                .role(gpui::Role::Label)
                                .aria_value(line.clone())
                                .flex()
                                .gap(dp(8.))
                                .text_color(t.text2)
                                .child(div().flex_none().child("•"))
                                .child(div().flex_1().min_w(dp(0.)).child(line))
                        }))
                        .child(
                            div()
                                .flex()
                                .flex_wrap()
                                .gap(dp(8.))
                                .pt(dp(6.))
                                .when(can_spam, |d| {
                                    d.child(
                                        button(t, ButtonKind::Secondary, &t!("scam-to-spam"), None)
                                            .text_color(t.rose)
                                            .id("scam-to-spam")
                                            .reader_stop(
                                                self.key_stop("scam-to-spam", cx),
                                                9.,
                                                t.violet,
                                            )
                                            .a11y_button(t!("scam-to-spam"))
                                            .press_soft()
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                let (sender, m) = &spam;
                                                let here = window.window_handle();
                                                // Its own window closes, as with Report spam.
                                                let own = this
                                                    .message_windows
                                                    .iter()
                                                    .any(|w| **w == here);
                                                if this.scam_to_spam(sender.clone(), m, cx) && own {
                                                    window.remove_window();
                                                }
                                            })),
                                    )
                                })
                                .when(trust_helps, |d| {
                                    d.child(
                                        button(t, ButtonKind::Secondary, &t!("scam-trust"), None)
                                            .id("scam-trust")
                                            .reader_stop(
                                                self.key_stop("scam-trust", cx),
                                                9.,
                                                t.violet,
                                            )
                                            .a11y_button(t!("scam-trust"))
                                            .press_soft()
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                let (address, account) = &trusted;
                                                this.trust_sender(address.clone(), account, cx)
                                            })),
                                    )
                                }),
                        ),
                ),
        )
    }
}
