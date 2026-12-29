//! A made-up mailbox behind the real tools, to try the assistants' views in an assistant
//! without touching anyone's mail: `scripts/assistant-demo.sh`. Two accounts in memory:
//! nothing leaves this computer. The first lets the assistant ask to send, with a plain
//! dialog in place of Nimbra's (`answer_sends`); the second stops at drafts. A test, as the server in memory and the accounts
//! and levels set by hand exist only there.

use std::collections::HashMap;
use std::sync::Arc;

use nimbra_core::mail::{self, View};
use nimbra_core::testing::Fake;
use rmcp::ServiceExt;

use super::TEST_ACCOUNTS;
use super::access::{self, Access, Level};
use super::tools::Tools;

/// `Fake`, with messages that say something.
struct Told {
    inner: Arc<Fake>,
    bodies: HashMap<String, String>,
}

/// Passes each of these calls on to the server in memory.
macro_rules! pass_on {
    ($(fn $name:ident($($arg:ident: $of:ty),*) $(-> $out:ty)?;)*) => {
        $(fn $name(&self, $($arg: $of),*) $(-> $out)? { self.inner.$name($($arg),*) })*
    };
}

type Rows = (Vec<mail::Summary>, Option<String>);

impl mail::Provider for Told {
    fn thread(&self, id: &str) -> anyhow::Result<Vec<mail::Message>> {
        let mut messages = self.inner.thread(id)?;
        if let (Some(first), Some(body)) = (messages.first_mut(), self.bodies.get(id)) {
            first.blocks = nimbra_core::rich::from_text(
                body.split("\n\n").map(str::to_string).collect::<Vec<_>>(),
            );
        }
        if let Some(message) = messages.last_mut().filter(|_| LISTS.contains(&id)) {
            message.unsubscribe = Some(format!("https://listes.{id}.example/partir"));
            message.one_click = true;
        }
        Ok(messages)
    }
    /// With what it quotes on its own, as a real server's drafts come.
    fn draft(&self, id: &str) -> anyhow::Result<mail::Draft> {
        let mut draft = self.inner.draft(id)?;
        if let Some(at) = draft.body.find("\n\nOn ") {
            draft.quoted = Some(draft.body.split_off(at).trim_start().to_string());
        }
        Ok(draft)
    }
    /// A page with the email's own text for each file.
    fn download(&self, message_id: &str, _: &str) -> anyhow::Result<Vec<u8>> {
        let id = message_id.trim_end_matches("-1");
        let body = self.bodies.get(id).map(String::as_str);
        Ok(pdf(body.unwrap_or_default()))
    }
    fn threads_page(
        &self,
        view: View,
        label_id: Option<&str>,
        limit: usize,
        page: Option<&str>,
    ) -> anyhow::Result<Rows> {
        if view != View::Search {
            return self.inner.threads_page(view, label_id, limit, page);
        }
        let rows = self.inner.threads_page(View::AllMail, None, 100, None)?.0;
        let query = label_id.unwrap_or_default().to_lowercase();
        let found = rows.into_iter().filter(|row| {
            let body = self.bodies.get(&row.id).map(String::as_str);
            let text = format!(
                "{} {} {} {}",
                row.sender,
                row.sender_address,
                row.subject,
                body.unwrap_or_default()
            );
            matches(&text.to_lowercase(), &query)
        });
        Ok((found.take(limit).collect(), None))
    }
    fn count_clock(&self) -> Option<&nimbra_core::listing::CountClock> {
        self.inner.count_clock()
    }
    pass_on! {
        fn profile() -> anyhow::Result<(String, String)>;
        fn writes() -> u64;
        fn forget_rows();
        fn keep_rows_in(store: &Arc<nimbra_core::store::Store>);
        fn history(start: &str) -> anyhow::Result<mail::Changes>;
        fn page_after(view: View, label_id: Option<&str>, count: usize) -> anyhow::Result<Option<String>>;
        fn summary(id: &str, recipient: bool) -> anyhow::Result<mail::Summary>;
        fn change(id: &str, change: mail::Change) -> anyhow::Result<()>;
        fn draft_for_thread(thread_id: &str) -> anyhow::Result<mail::Draft>;
        fn save_draft(id: Option<&str>, outgoing: &mail::Outgoing) -> anyhow::Result<mail::SavedDraft>;
        fn send_draft(id: &str, outgoing: &mail::Outgoing) -> anyhow::Result<()>;
        fn keep_as_draft(id: Option<&str>, outgoing: &mail::Outgoing) -> anyhow::Result<mail::SavedDraft>;
        fn send_saved_draft(id: &str) -> anyhow::Result<()>;
        fn delete_draft(id: &str) -> anyhow::Result<()>;
        fn send_message(outgoing: &mail::Outgoing) -> anyhow::Result<()>;
        fn delete_thread(id: &str) -> anyhow::Result<()>;
        fn labels() -> anyhow::Result<Vec<mail::Label>>;
        fn create_label(name: &str) -> anyhow::Result<mail::Label>;
        fn rename_label(id: &str, name: &str) -> anyhow::Result<()>;
        fn delete_label(id: &str) -> anyhow::Result<()>;
        fn add_label(id: &str, label_id: &str) -> anyhow::Result<()>;
        fn remove_label(id: &str, label_id: &str) -> anyhow::Result<()>;
        fn relabel(id: &str, add: &[&str], remove: &[&str]) -> anyhow::Result<()>;
        fn counts(label_ids: &[String]) -> HashMap<String, (u32, u32)>;
        fn unread_elsewhere() -> anyhow::Result<u32>;
    }
}

/// (id, sender, address, subject, hours ago, text).
type Letter = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    i64,
    &'static str,
);

/// The letters from a list that takes the user off when it is asked (nothing is asked here:
/// `choices::TEST_LEFT`).
const LISTS: &[&str] = &["jardin", "librairie", "velo", "salon"];

/// Those the user has read.
const READ: &[&str] = &["aubert", "mutuelle", "velo", "salon"];

/// Those from people who write for the first time.
const NEW: &[&str] = &["hugo", "ines"];

const HOME: &[Letter] = &[
    (
        "lea",
        "Léa Marchand",
        "lea@atelier-marchand.example",
        "Devis cuisine, version 2",
        1,
        "Bonjour,\n\nVoici le devis corrigé : j’ai retiré la crédence et gardé le plan de travail en chêne. On arrive à 6 480 €, pose comprise.\n\nJe peux réserver l’équipe pour le 2 février, mais il me faut ton accord avant jeudi.\n\nBonne journée,\n\nLéa",
    ),
    (
        "aubert",
        "Claire Aubert",
        "c.aubert@ecole-tilleuls.example",
        "Sortie du 22 janvier",
        20,
        "Bonjour,\n\nLa classe va au musée le vendredi 22 janvier, de 9 h à 12 h. Il nous manque un parent pour accompagner le groupe.\n\nSeriez-vous disponible ?\n\nClaire Aubert",
    ),
    (
        "train",
        "Lignes du Vercors",
        "info@lignes-vercors.example",
        "Votre train de vendredi change d’horaire",
        3,
        "Bonjour,\n\nEn raison de travaux, votre train du vendredi 15 janvier partira à 17 h 12 au lieu de 17 h 32. Votre place ne change pas : voiture 4, place 26.\n\nLignes du Vercors",
    ),
    (
        "mutuelle",
        "Mutuelle Orée",
        "remboursements@oree.example",
        "Un remboursement vous a été versé",
        26,
        "Bonjour,\n\nNous avons versé 48,20 € sur votre compte pour votre consultation.\n\nMutuelle Orée",
    ),
    (
        "jardin",
        "La Gazette du jardin",
        "lettre@gazette-jardin.example",
        "Que semer en janvier ?",
        5,
        "Nos conseils du mois : fèves, laitues d’hiver et beaucoup de patience.",
    ),
    (
        "librairie",
        "Librairie des Halles",
        "bonjour@librairie-halles.example",
        "Nos dix romans de l’hiver",
        8,
        "Dix romans choisis par nos libraires, à lire au chaud.",
    ),
    (
        "hugo",
        "Hugo Petit",
        "hugo.petit@lycee-berlioz.example",
        "Stage de seconde en juin",
        6,
        "Bonjour,\n\nJe suis en seconde et je cherche un stage de deux semaines en juin. Votre métier m’intéresse beaucoup.\n\nPourrais-je vous appeler ?\n\nHugo Petit",
    ),
    (
        "velo",
        "Vélo Partagé",
        "news@velo-partage.example",
        "Votre mois à vélo",
        30,
        "Vous avez parcouru 42 km en décembre. Bravo !",
    ),
];

const WORK: &[Letter] = &[
    (
        "karim",
        "Karim Benali",
        "karim@studio-solene.example",
        "Contrat Solène, article 4",
        18,
        "Salut,\n\nLe client a relu le contrat. Tout lui va, sauf l’article 4 : il voudrait payer à 45 jours au lieu de 30.\n\nÇa te convient, ou je tiens sur 30 ?\n\nKarim",
    ),
    (
        "ines",
        "Inès Caron",
        "ines@caron-conseil.example",
        "Doublez vos ventes en 30 jours",
        7,
        "Bonjour,\n\nJ’aide les studios comme le vôtre à doubler leurs ventes. Quinze minutes cette semaine ?\n\nInès Caron",
    ),
    (
        "outil",
        "Planche",
        "notifications@planche.example",
        "3 nouvelles tâches terminées",
        4,
        "Trois tâches ont été terminées dans le projet Solène.",
    ),
    (
        "salon",
        "Salon du Design",
        "contact@salon-design.example",
        "Les inscriptions sont ouvertes",
        28,
        "Le salon ouvre ses portes en mars. Inscrivez-vous dès maintenant.",
    ),
];

/// Mail put away already: (id, sender, address, subject, day, text, its file).
type Kept = (
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    &'static str,
    Option<&'static str>,
);

const KEPT: &[Kept] = &[
    (
        "engie-11",
        "Engie",
        "factures@engie.example",
        "Votre facture de novembre est disponible",
        "2026-12-04",
        "Bonjour,\n\nVotre facture d’électricité de novembre est disponible. Montant : 92,40 €, prélevé le 15 décembre.\n\nEngie",
        Some("facture-novembre.pdf"),
    ),
    (
        "engie-10",
        "Engie",
        "factures@engie.example",
        "Votre facture d’octobre est disponible",
        "2026-11-04",
        "Bonjour,\n\nVotre facture d’électricité d’octobre est disponible. Montant : 84,20 €, prélevé le 15 novembre.\n\nEngie",
        Some("facture-octobre.pdf"),
    ),
    (
        "engie-09",
        "Engie",
        "factures@engie.example",
        "Votre facture de septembre est disponible",
        "2026-10-05",
        "Bonjour,\n\nVotre facture d’électricité de septembre est disponible. Montant : 77,50 €, prélevé le 15 octobre.\n\nEngie",
        Some("facture-septembre.pdf"),
    ),
    (
        "engie-06",
        "Engie",
        "factures@engie.example",
        "Votre facture de juin est disponible",
        "2026-07-03",
        "Bonjour,\n\nVotre facture d’électricité de juin est disponible. Montant : 41,10 €, prélevé le 15 juillet.\n\nEngie",
        Some("facture-juin.pdf"),
    ),
    (
        "vol-aller",
        "Air Lusitanie",
        "reservations@air-lusitanie.example",
        "Votre vol Lyon–Lisbonne est confirmé",
        "2026-12-08",
        "Bonjour,\n\nVol AL 412, vendredi 12 février 2027, départ de Lyon à 09 h 40, arrivée à Lisbonne à 11 h 05. Terminal 1, siège 14A.\n\nAir Lusitanie",
        Some("billet-aller.pdf"),
    ),
    (
        "vol-retour",
        "Air Lusitanie",
        "reservations@air-lusitanie.example",
        "Votre vol Lisbonne–Lyon est confirmé",
        "2026-12-08",
        "Bonjour,\n\nVol AL 415, mardi 16 février 2027, départ de Lisbonne à 18 h 25, arrivée à Lyon à 21 h 50. Terminal 2, siège 9C.\n\nAir Lusitanie",
        Some("billet-retour.pdf"),
    ),
    (
        "hotel",
        "Hôtel Alfama",
        "bonjour@hotel-alfama.example",
        "Votre séjour à Lisbonne",
        "2026-12-09",
        "Bonjour,\n\nVotre chambre est réservée du 12 au 16 février 2027, petit déjeuner compris, pour 412 €. Nous vous attendons à partir de 15 h.\n\nHôtel Alfama",
        None,
    ),
];

/// Whether an email says what a search asks: any of its parts between ORs, whole. Dates and
/// states aren't looked at.
fn matches(text: &str, query: &str) -> bool {
    query
        .replace(['(', ')', '{', '}'], " ")
        .split(" or ")
        .any(|part| {
            let mut words = part
                .split_whitespace()
                .filter_map(|word| match word.split_once(':') {
                    Some(("from" | "subject", word)) => Some(word),
                    Some(_) => None,
                    None => Some(word),
                })
                .map(|word| word.trim_matches('"'))
                .peekable();
            words.peek().is_some() && words.all(|word| text.contains(word))
        })
}

/// A page with these lines (PDF, in the reader's own font).
fn pdf(text: &str) -> Vec<u8> {
    let mut page = b"BT /F 12 Tf 56 780 Td 18 TL\n".to_vec();
    for paragraph in text.split('\n') {
        let mut line = String::new();
        let mut lines = Vec::new();
        for word in paragraph.split(' ') {
            if line.chars().count() + word.chars().count() > 80 {
                lines.push(std::mem::take(&mut line));
            }
            line.push_str(word);
            line.push(' ');
        }
        lines.push(line);
        for line in lines {
            page.push(b'(');
            page.extend(line.chars().filter_map(|c| match c {
                '(' | ')' | '\\' => None,
                '€' => Some(0x80),
                '’' => Some(0x92),
                '–' => Some(0x96),
                c => u8::try_from(u32::from(c)).ok(),
            }));
            page.extend(b") '\n");
        }
    }
    page.extend(b"ET");
    let mut out = b"%PDF-1.4\n".to_vec();
    let mut at = Vec::new();
    let mut object = |out: &mut Vec<u8>, body: &[u8]| {
        at.push(out.len());
        out.extend(format!("{} 0 obj\n", at.len()).bytes());
        out.extend(body);
        out.extend(b"\nendobj\n");
    };
    object(&mut out, b"<</Type/Catalog/Pages 2 0 R>>");
    object(&mut out, b"<</Type/Pages/Kids[3 0 R]/Count 1>>");
    object(&mut out, b"<</Type/Page/Parent 2 0 R/MediaBox[0 0 595 842]/Contents 5 0 R/Resources<</Font<</F 4 0 R>>>>>>");
    object(
        &mut out,
        b"<</Type/Font/Subtype/Type1/BaseFont/Helvetica/Encoding/WinAnsiEncoding>>",
    );
    let mut stream = format!("<</Length {}>>stream\n", page.len()).into_bytes();
    stream.extend(page);
    stream.extend(b"\nendstream");
    object(&mut out, &stream);
    let start = out.len();
    out.extend(b"xref\n0 6\n0000000000 65535 f \n");
    for at in at {
        out.extend(format!("{at:010} 00000 n \n").bytes());
    }
    out.extend(format!("trailer<</Size 6/Root 1 0 R>>\nstartxref\n{start}\n%%EOF").bytes());
    out
}

fn mailbox(email: &str, letters: &[Letter], kept: &[Kept]) -> Arc<mail::Client> {
    let inner = Fake::new(email);
    let now = access::now_ms();
    for (id, sender, address, subject, hours, body) in letters {
        let labels: &[&str] = if READ.contains(id) {
            &["INBOX"]
        } else {
            &["INBOX", "UNREAD"]
        };
        let mut row = Fake::thread(id, labels, now - hours * 3_600_000);
        row.sender = sender.to_string();
        row.sender_address = address.to_string();
        row.senders = vec![address.to_string()];
        row.subject = subject.to_string();
        row.snippet = body.replace("\n\n", " ");
        if NEW.contains(id) {
            let account = if HOME.iter().any(|(home, ..)| home == id) {
                "home"
            } else {
                "work"
            };
            let waits = nimbra_core::listing::Row::from_summary(row.clone());
            super::TEST_WAITING
                .lock()
                .unwrap()
                .push((account.into(), waits));
        }
        inner.add(row);
    }
    for (id, sender, address, subject, day, body, file) in kept {
        let at = chrono::DateTime::parse_from_rfc3339(&format!("{day}T09:00:00+01:00"));
        let mut row = Fake::thread(id, &[], at.expect("a day").timestamp_millis());
        row.sender = sender.to_string();
        row.sender_address = address.to_string();
        row.senders = vec![address.to_string()];
        row.subject = subject.to_string();
        row.snippet = body.replace("\n\n", " ");
        row.has_attachments = Some(file.is_some());
        inner.add(row);
        if let Some(name) = file {
            let file = mail::Attachment {
                message_id: format!("{id}-1"),
                attachment_id: "file-1".into(),
                name: name.to_string(),
                mime: "application/pdf".into(),
                size: pdf(body).len() as u64,
                rfc_message_id: None,
            };
            inner
                .files
                .lock()
                .unwrap()
                .insert(id.to_string(), vec![file]);
        }
    }
    let bodies = letters
        .iter()
        .map(|l| (l.0.to_string(), l.5.to_string()))
        .chain(kept.iter().map(|k| (k.0.to_string(), k.5.to_string())))
        .collect();
    Arc::new(Told { inner, bodies })
}

/// The first mailbox's letters, for the tests that need lists to leave.
pub(super) fn letters(email: &str) -> Arc<mail::Client> {
    let waiting = super::TEST_WAITING.lock().unwrap().len();
    let client = mailbox(email, HOME, &[]);
    super::TEST_WAITING.lock().unwrap().truncate(waiting);
    client
}

/// What the window alone shows (`send_window::try_out`).
#[cfg(unix)]
fn message(draft: &mail::Draft) -> serde_json::Value {
    let known = ["marchand", "solene", "camille"];
    let unknown: Vec<String> = [&draft.to, &draft.cc, &draft.bcc]
        .iter()
        .flat_map(|list| list.split([',', ';']))
        .map(mail::address_of)
        .filter(|a| !a.is_empty() && !known.iter().any(|k| a.contains(k)))
        .collect();
    serde_json::json!({
        "to": draft.to,
        "cc": draft.cc,
        "bcc": draft.bcc,
        "subject": draft.subject,
        "body": mail::Outgoing::from(draft).body,
        "files": draft.attachments.iter().map(|a| &a.name).collect::<Vec<_>>(),
        "unknown": unknown,
    })
}

/// The app on its sample mail, with a home of its own under `target/assistant-demo-home`: it
/// never reads the user's settings, mail or keys, nor reaches the Nimbra they run.
#[cfg(unix)]
fn sample_app() -> Option<std::process::Command> {
    let app = std::env::var_os("NIMBRA_DEMO_APP")?;
    let home = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("target/assistant-demo-home");
    let mut run = std::process::Command::new(app);
    run.env("NIMBRA_DEMO", "1").env("HOME", &home);
    for (name, folder) in [
        ("XDG_CONFIG_HOME", "config"),
        ("XDG_DATA_HOME", "data"),
        ("XDG_STATE_HOME", "state"),
        ("XDG_CACHE_HOME", "cache"),
    ] {
        let folder = home.join(folder);
        std::fs::create_dir_all(&folder).ok()?;
        run.env(name, folder);
    }
    // On Linux, where the Nimbra the user runs would answer in its place, it has a runtime
    // folder of its own too (a short path, for its socket), and still finds their screen.
    if cfg!(target_os = "linux") {
        let folder = std::env::temp_dir().join("nimbra-assistant-demo-run");
        std::fs::create_dir_all(&folder).ok()?;
        let theirs = std::env::var_os("XDG_RUNTIME_DIR").map(std::path::PathBuf::from);
        if let (Some(theirs), Some(display)) = (theirs, std::env::var_os("WAYLAND_DISPLAY")) {
            run.env("WAYLAND_DISPLAY", theirs.join(display));
        }
        run.env("XDG_RUNTIME_DIR", folder);
    }
    Some(run)
}

/// Shows it and waits for the first word it prints; the window goes on with its Undo.
#[cfg(unix)]
fn answer_of(message: &serde_json::Value) -> Option<String> {
    use std::io::BufRead as _;
    // Elsewhere the app has no such window (`main`), and would start as the user's own.
    if !cfg!(target_os = "macos") {
        return None;
    }
    let mut app = sample_app()?;
    let path = std::env::temp_dir().join("nimbra-assistant-demo-message.json");
    if std::fs::write(&path, message.to_string()).is_err() {
        return None;
    }
    let shown = app
        .env("NIMBRA_SEND_WINDOW", &path)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null())
        .spawn();
    let mut shown = shown.ok()?;
    let said = shown.stdout.take().and_then(|out| {
        std::io::BufReader::new(out)
            .lines()
            .map_while(Result::ok)
            .find(|line| ["send", "edit", "cancel"].contains(&line.as_str()))
    });
    std::thread::spawn(move || shown.wait());
    said
}

/// Opens a Nimbra on its sample mail, with the draft in its composer if there is one, as the
/// user's own Nimbra would. One at a time.
#[cfg(unix)]
fn open_in_sample(message: Option<&serde_json::Value>) {
    static OPEN: std::sync::Mutex<Option<std::process::Child>> = std::sync::Mutex::new(None);
    let path = std::env::temp_dir().join("nimbra-assistant-demo-draft.json");
    let Some(mut run) = sample_app() else {
        return;
    };
    if std::env::var_os("NIMBRA_ASSISTANT_DEMO_ANSWER").is_some()
        || message.is_some_and(|m| std::fs::write(&path, m.to_string()).is_err())
    {
        return;
    }
    let mut open = OPEN.lock().unwrap();
    if let Some(mut before) = open.take() {
        let _ = before.kill();
        let _ = before.wait();
    }
    if message.is_some() {
        run.env("NIMBRA_SCREEN", "compose")
            .env("NIMBRA_DEMO_DRAFT", &path);
    }
    *open = run
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .ok();
}

/// Asks about mail with Nimbra's own window, as `answer_sends`. A yes to someone new, or a
/// no, takes them out of those who wait.
#[cfg(unix)]
async fn answer_choice(asked: super::choices::ChoiceAsked) {
    use super::choices::Choice;
    let (choice, until, site) = match &asked.choice {
        Choice::Archive => ("archive", None, ""),
        Choice::Inbox => ("inbox", None, ""),
        Choice::Snooze(until) => ("snooze", Some(*until), ""),
        Choice::Unsubscribe(site) => ("unsubscribe", None, site.as_str()),
        Choice::LetIn => ("accept", None, ""),
        Choice::Block => ("block", None, ""),
    };
    let (names, people): (Vec<_>, Vec<_>) = asked.people.iter().cloned().unzip();
    let shown = serde_json::json!({
        "stage": "choice",
        "choice": choice,
        "until": until,
        "site": site,
        "names": names,
        "people": people,
        "emails": asked.emails,
    });
    let yes = match std::env::var("NIMBRA_ASSISTANT_DEMO_ANSWER") {
        Ok(answer) => {
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            answer == "yes"
        }
        Err(_) => {
            let said = tokio::task::spawn_blocking(move || answer_of(&shown)).await;
            said.ok().flatten().as_deref() == Some("send")
        }
    };
    if !yes {
        return; // The answer dropped: the user said no.
    }
    if matches!(asked.choice, Choice::LetIn | Choice::Block) {
        let gone = &asked.people[0].1;
        let mut waiting = super::TEST_WAITING.lock().unwrap();
        for (_, row) in waiting.iter().filter(|(_, r)| r.sender_address == *gone) {
            if asked.choice == Choice::Block {
                let account = TEST_ACCOUNTS.lock().unwrap();
                let client = account.iter().find(|(id, _, _)| *id == asked.account);
                if let (Some((_, _, client)), Some(id)) = (client, &row.id) {
                    let _ = client.change(id, mail::Change::Archive);
                }
            }
        }
        waiting.retain(|(_, row)| row.sender_address != *gone);
    }
    let _ = asked.answer.send(Ok(()));
}

/// Asks with Nimbra's own window (`app::send_window`), run alone (`NIMBRA_DEMO_APP`, which
/// scripts/assistant-demo.sh builds; a Mac's), or answers what `NIMBRA_ASSISTANT_DEMO_ANSWER`
/// says ("yes", or anything else for no). A yes only takes the draft away.
#[cfg(unix)]
async fn answer_sends() {
    let mut events = crate::integration::take_events().expect("the events");
    while let Some(event) = events.next().await {
        let asked = match event {
            crate::integration::Event::McpSend(asked) => asked,
            crate::integration::Event::McpOpenDraft(asked) => {
                open_in_sample(Some(&message(&asked.draft)));
                let _ = asked.answer.send(Ok(()));
                continue;
            }
            crate::integration::Event::McpOpen(_) => {
                open_in_sample(None);
                continue;
            }
            crate::integration::Event::McpChoice(asked) => {
                tokio::spawn(answer_choice(*asked));
                continue;
            }
            crate::integration::Event::McpPreview(asked) => {
                let path = std::env::temp_dir().join(mail::safe_file_name(&asked.name));
                if std::env::var_os("NIMBRA_ASSISTANT_DEMO_ANSWER").is_none()
                    && std::fs::write(&path, &asked.bytes).is_ok()
                {
                    let look = std::process::Command::new("qlmanage")
                        .arg("-p")
                        .arg(&path)
                        .stdout(std::process::Stdio::null())
                        .stderr(std::process::Stdio::null())
                        .spawn();
                    // Waited for, so it leaves nothing behind once closed.
                    if let Ok(mut look) = look {
                        std::thread::spawn(move || look.wait());
                    }
                }
                continue;
            }
            _ => continue,
        };
        tokio::spawn(async move {
            let yes = match std::env::var("NIMBRA_ASSISTANT_DEMO_ANSWER") {
                Ok(answer) => {
                    tokio::time::sleep(std::time::Duration::from_millis(1200)).await;
                    answer == "yes"
                }
                Err(_) => {
                    let mut shown = message(&asked.draft);
                    shown["client"] = asked.client.clone().into();
                    shown["email"] = asked.email.clone().into();
                    shown["delete"] = asked.delete.into();
                    let said = {
                        let shown = shown.clone();
                        tokio::task::spawn_blocking(move || answer_of(&shown)).await
                    };
                    let said = said.ok().flatten();
                    if said.as_deref() == Some("edit") {
                        open_in_sample(Some(&shown));
                    }
                    said.as_deref() == Some("send")
                }
            };
            if !yes {
                return; // The answer dropped: the user said no.
            }
            let client = TEST_ACCOUNTS
                .lock()
                .unwrap()
                .iter()
                .find(|(id, _, _)| *id == asked.account)
                .map(|(_, _, client)| client.clone());
            // Who asked deletes it (`write.rs`), where that was the question.
            if let Some(client) = client.filter(|_| !asked.delete) {
                let _ = client.delete_draft(&asked.draft.id);
            }
            let _ = asked
                .answer
                .send(Ok("Sent: the user said yes in Nimbra.".into()));
            let _ = asked.ended.send(super::SendEnded::Left);
        });
    }
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
#[ignore = "a server to try by hand: scripts/assistant-demo.sh"]
async fn assistant_demo() {
    let _serial = super::tests_serial().await;
    let path = std::env::var_os("NIMBRA_ASSISTANT_DEMO").expect("where to listen");
    let _ = std::fs::remove_file(&path);
    *TEST_ACCOUNTS.lock().unwrap() = vec![
        (
            "home".into(),
            "camille@example.com".into(),
            mailbox("camille@example.com", HOME, KEPT),
        ),
        (
            "work".into(),
            "camille@studio.example".into(),
            mailbox("camille@studio.example", WORK, &[]),
        ),
    ];
    *super::TEST_LOOKS.lock().unwrap() =
        vec![("home", "Perso", "#4a86e8"), ("work", "Studio", "#ffad47")];
    let mut levels = Access::default();
    levels.levels.insert("home".into(), Level::Send);
    levels.levels.insert("work".into(), Level::Drafts);
    levels.clients.push(access::Client {
        name: "Demo".into(),
        allowed: true,
        answered_ms: 1,
        seen_ms: 0,
    });
    access::set_loaded(levels);
    let listener = tokio::net::UnixListener::bind(&path).expect("listen");
    tokio::spawn(answer_sends());
    let busy = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    // Gone a while after the last assistant hung up.
    let idle = std::time::Duration::from_secs(600);
    loop {
        match tokio::time::timeout(idle, listener.accept()).await {
            Ok(Ok((stream, _))) => {
                let busy = busy.clone();
                busy.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                tokio::spawn(async move {
                    if let Ok(server) = Tools::new("Demo").serve(stream).await {
                        let _ = server.waiting().await;
                    }
                    busy.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
                });
            }
            Ok(Err(error)) => panic!("{error}"),
            Err(_) if busy.load(std::sync::atomic::Ordering::SeqCst) == 0 => break,
            Err(_) => {}
        }
    }
    let _ = std::fs::remove_file(&path);
}
