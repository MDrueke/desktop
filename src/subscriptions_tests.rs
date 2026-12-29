use super::super::app_tests::{inbox, signed_in};
use super::*;
use nimbra_core::testing::Fake;

fn line(address: &str, (emails, counted, opened): (usize, usize, usize)) -> Line {
    Line {
        account: "a".into(),
        sender: Subscription {
            address: address.into(),
            emails,
            counted,
            opened,
            latest_ms: 10 * DAY,
            ..Default::default()
        },
    }
}

fn by_hand(why: Why, opened: bool) -> Choice {
    Choice::ByHand {
        why,
        opened,
        archive: Vec::new(),
    }
}

#[test]
fn the_least_opened_come_first_and_the_decided_last() {
    let lines = vec![
        line("left", (9, 9, 0)),
        line("unknown", (9, 0, 0)),
        line("read", (3, 3, 3)),
        line("kept", (9, 9, 0)),
        line("never", (2, 2, 0)),
        line("some", (4, 4, 1)),
        line("insists", (1, 1, 0)),
        line("by-hand", (1, 1, 1)),
    ];
    let left = |at_ms| Choice::Left {
        way: Way::OneClick,
        at_ms,
    };
    let choices = HashMap::from([
        ("a\nleft".to_string(), left(9 * DAY)),
        ("a\nkept".to_string(), Choice::Kept),
        // Asked ten days before its last message.
        ("a\ninsists".to_string(), left(0)),
        ("a\nby-hand".to_string(), by_hand(Why::Refused, true)),
    ]);
    let order: Vec<_> = (sorted(lines, &choices).into_iter())
        .map(|l| l.sender.address)
        .collect();
    assert_eq!(
        order,
        [
            "by-hand", "insists", "some", "read", "unknown", "never", "kept", "left"
        ]
    );
}

#[test]
fn each_line_says_what_is_known_of_its_emails() {
    let known = |counts| line("a", counts).known().to_string();
    // None of the last few was opened: among those never opened, whatever came before.
    assert!(line("a", (9, 3, 0)).unopened());
    assert_eq!(known((9, 3, 0)), "9 emails");
    // Read before openings were counted, or maybe only marked so.
    assert!(!line("a", (21, 1, 0)).unopened());
    assert_eq!(known((21, 1, 0)), "20 of 21 marked read");
    assert_eq!(known((12, 10, 2)), "2 of 10 opened");
    // Too few to say.
    assert!(!line("a", (2, 2, 0)).unopened());
    assert_eq!(known((2, 2, 0)), "2 emails");
}

#[test]
fn choices_read_back() {
    let choices = HashMap::from([
        (
            "a\nx@y.example".to_string(),
            Choice::Left {
                way: Way::Page,
                at_ms: 5,
            },
        ),
        ("a\nz".to_string(), by_hand(Why::Refused, true)),
    ]);
    let kept = serde_json::to_string(&choices).expect("written");
    let read: HashMap<String, Choice> = serde_json::from_str(&kept).expect("read");
    assert_eq!(read, choices);
}

/// The test inbox with its page open on one list that sent t1 and t2.
fn page(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, link: &str) -> String {
    nimbra.update(cx, |n, cx| n.show_subscriptions(cx));
    cx.run_until_parked();
    let key = nimbra.update(cx, |n, cx| {
        let mut deals = line("deals@city.example", (2, 2, 0));
        deals.account = n.account_id.clone();
        deals.sender.unsubscribe = link.into();
        deals.sender.one_click = link.starts_with("https:");
        deals.sender.in_inbox = vec!["t1".into(), "t2".into()];
        let key = deals.key();
        n.subscriptions.lines = vec![deals];
        cx.notify();
        key
    });
    cx.run_until_parked();
    key
}

fn in_inbox(fake: &Fake) -> Vec<&'static str> {
    (["t1", "t2", "t3"].into_iter())
        .filter(|id| fake.labels_of(id).iter().any(|l| l == "INBOX"))
        .collect()
}

fn click(cx: &mut gpui::VisualTestContext, name: &str) {
    let name: &'static str = Box::leak(name.to_string().into_boxed_str());
    let at = cx.debug_bounds(name).unwrap_or_else(|| panic!("{name}"));
    cx.simulate_click(at.center(), gpui::Modifiers::none());
    cx.run_until_parked();
}

fn answer(
    nimbra: &Entity<Nimbra>,
    cx: &mut gpui::VisualTestContext,
    link: &str,
    result: anyhow::Result<()>,
) {
    nimbra.update(cx, |n, cx| {
        n.list_answered(link.to_string(), result, None, cx)
    });
    cx.run_until_parked();
}

fn refused() -> anyhow::Result<()> {
    Err(nimbra_core::unsubscribe::Refused.into())
}

fn part(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, name: &str) -> Part {
    nimbra.read_with(cx, |n, _| {
        let line = (n.subscriptions.lines.iter()).find(|l| l.name() == name);
        n.subscriptions.part(line.expect("listed"))
    })
}

/// Its name, what `line` counts, its link, and its conversations in the inbox.
type Sender<'a> = (&'a str, (usize, usize, usize), &'a str, &'a [&'a str]);

/// The senders of a page, each in the account shown.
fn senders(nimbra: &Entity<Nimbra>, cx: &mut gpui::VisualTestContext, lines: &[Sender<'_>]) {
    nimbra.update(cx, |n, cx| {
        n.subscriptions.lines = (lines.iter())
            .map(|(name, counts, link, inbox)| {
                let mut line = line(name, *counts);
                line.account = n.account_id.clone();
                // `one:` a list that takes one click.
                line.sender.one_click = link.starts_with("one:");
                line.sender.unsubscribe = link.replace("one:", "https:");
                line.sender.in_inbox = inbox.iter().map(|id| id.to_string()).collect();
                line
            })
            .collect();
        cx.notify();
    });
    cx.run_until_parked();
}

#[test]
fn old_emails_are_archived_only_once_the_list_says_yes() {
    let link = "https://list.example/u";
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let key = page(&nimbra, cx, link);
    click(cx, "subscription-pick deals@city.example");
    click(cx, "subscriptions-ask");
    nimbra.update(cx, |n, _| {
        assert!(n.subscriptions.sent.is_empty(), "asks first");
        n.subscriptions.archive = true;
    });
    click(cx, "subscriptions-leave");
    assert_eq!(part(&nimbra, cx, "deals@city.example"), Part::Waiting);
    answer(&nimbra, cx, link, Err(anyhow::anyhow!("offline")));
    assert_eq!(in_inbox(&fake), ["t1", "t2", "t3"]);
    // Asked again, it still archives them.
    click(cx, "subscription-again deals@city.example");
    assert_eq!(part(&nimbra, cx, "deals@city.example"), Part::Waiting);
    answer(&nimbra, cx, link, Ok(()));
    assert_eq!(in_inbox(&fake), ["t3"]);
    nimbra.read_with(cx, |n, _| {
        assert!(matches!(
            n.subscriptions.choices.get(&key),
            Some(Choice::Left {
                way: Way::OneClick,
                ..
            })
        ));
    });
}

#[test]
fn an_email_to_leave_is_written_over_the_mailbox_and_the_user_says_when_it_is_sent() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    let key = page(&nimbra, cx, "mailto:leave@list.example");
    click(cx, "subscription-pick deals@city.example");
    click(cx, "subscriptions-ask");
    click(cx, "subscriptions-leave");
    assert_eq!(part(&nimbra, cx, "deals@city.example"), Part::ByHand);
    click(cx, "subscription-open deals@city.example");
    nimbra.update(cx, |n, cx| {
        assert!(n.compose.is_some() && !n.subscriptions.is_open());
        assert_eq!(
            n.subscriptions.choices.get(&key),
            Some(&by_hand(Why::Only, true))
        );
        n.compose = None;
        n.subscriptions.open = true;
        cx.notify();
    });
    cx.run_until_parked();
    click(cx, "subscription-done deals@city.example");
    assert_eq!(part(&nimbra, cx, "deals@city.example"), Part::Left);
}

#[test]
fn keys_on_the_page_never_reach_the_list_under_it() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let key = page(&nimbra, cx, "https://list.example/u");
    for keys in ["e", "#", "s", "space", "u"] {
        cx.simulate_keystrokes(keys);
    }
    cx.run_until_parked();
    assert_eq!(in_inbox(&fake), ["t1", "t2", "t3"]);
    let starred = |id: &str| fake.labels_of(id).iter().any(|l| l == "STARRED");
    assert!(!["t1", "t2", "t3"].into_iter().any(starred));
    // The line lit, kept with the key that puts mail away.
    cx.simulate_keystrokes("j e");
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        assert_eq!(n.subscriptions.choices.get(&key), Some(&Choice::Kept));
    });
    // Return on it asks, and asks only; Esc goes back one step at a time.
    cx.simulate_keystrokes("enter enter");
    cx.run_until_parked();
    let at = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            let page = &n.subscriptions;
            assert!(page.sent.is_empty());
            (page.asking, page.picks().len(), page.is_open())
        })
    };
    assert_eq!(at(cx), (true, 1, true));
    cx.simulate_keystrokes("escape");
    assert_eq!(at(cx), (false, 1, true));
    cx.simulate_keystrokes("escape");
    assert_eq!(at(cx), (false, 0, true));
    cx.simulate_keystrokes("x");
    assert_eq!(at(cx), (false, 1, true));
    // Another mailbox takes the page away.
    nimbra.update(cx, |n, cx| n.select_mailbox(View::Inbox, cx));
    cx.run_until_parked();
    assert!(!nimbra.read_with(cx, |n, _| n.subscriptions.is_open()));
}

#[test]
fn only_the_emails_shown_in_full_count_as_opened() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    let opens = |cx: &mut gpui::VisualTestContext| {
        cx.run_until_parked();
        nimbra.read_with(cx, |n, _| {
            let db = n.db_of(&n.account_id).expect("its store");
            db.read(|db| {
                let mut all = db.prepare("SELECT message FROM opens ORDER BY message")?;
                let all = all.query_map([], |r| r.get::<_, String>(0))?;
                Ok(all.collect::<Result<Vec<_>, _>>()?)
            })
            .expect("read")
        })
    };
    // A thread of three newsletters, the two older ones folded.
    let fill = |n: &mut Nimbra, id: &str| {
        let row = n.row_of(id, &n.account_id.clone()).expect("listed");
        let of = |name: &str| nimbra_core::listing::Header {
            key: format!("INBOX/{name}"),
            message_id: format!("<{name}@list.example>"),
            unsubscribe: Some("https://list.example/u".into()),
            ..Default::default()
        };
        let m = &mut n.mails[row];
        m.loaded = true;
        m.header = of("latest");
        m.earlier = ["second", "first"]
            .map(|name| nimbra_core::listing::Earlier {
                header: of(name),
                ..Default::default()
            })
            .to_vec()
            .into();
        row
    };
    // Shown by itself, or marked read: not opened.
    nimbra.update(cx, |n, cx| {
        let row = fill(n, "t1");
        n.open(row);
        n.set_unread(row, false, cx);
        cx.notify();
    });
    assert!(opens(cx).is_empty());
    let thread = nimbra.update(cx, |n, cx| {
        n.open_selected(cx);
        n.thread_key(&n.mails[n.selected])
    });
    assert_eq!(opens(cx), ["<latest@list.example>"]);
    // An older one opens from its line.
    nimbra.update(cx, |n, cx| n.fold(&thread, 1, false, cx));
    assert_eq!(opens(cx), ["<first@list.example>", "<latest@list.example>"]);
}

#[test]
fn a_long_list_draws_what_is_near_the_view() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    page(&nimbra, cx, "https://list.example/u");
    let names: Vec<String> = (0..600).map(|i| format!("list{i:03}@x.example")).collect();
    let lines: Vec<Sender> = (names.iter())
        .map(|name| (name.as_str(), (4, 4, 1), "one://x.example/u", &[][..]))
        .collect();
    senders(&nimbra, cx, &lines);
    let shows = |cx: &mut gpui::VisualTestContext, i: usize| {
        let name = format!("subscription-pick list{i:03}@x.example");
        cx.debug_bounds(Box::leak(name.into_boxed_str()))
    };
    assert!(shows(cx, 0).is_some() && shows(cx, 599).is_none());
    // Each row is where it would be with all of them drawn.
    let (first, tenth) = (shows(cx, 0).expect("first"), shows(cx, 10).expect("tenth"));
    let row = (tenth.top() - first.top()) / 10.;
    nimbra.update(cx, |n, cx| {
        let down = gpui::point(px(0.), -row * 300.);
        n.subscriptions.scroll.set_offset(down);
        cx.notify();
    });
    cx.run_until_parked();
    let middle = shows(cx, 300).expect("drawn");
    assert!((middle.top() - first.top()).abs() < px(1.), "{middle:?}");
    assert!(shows(cx, 0).is_none() && shows(cx, 599).is_none());
    // The keys start again from the top, wherever the page was.
    cx.simulate_keystrokes("j");
    cx.run_until_parked();
    assert_eq!(shows(cx, 0).map(|b| b.top()), Some(first.top()));
}

#[test]
fn the_page_opens_from_newsletters_and_goes_back_there() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    let button = |cx: &mut gpui::VisualTestContext| cx.debug_bounds("manage-subscriptions");
    assert!(button(cx).is_none(), "not over the inbox");
    nimbra.update(cx, |n, cx| {
        n.mailbox = View::Promotions;
        cx.notify();
    });
    cx.run_until_parked();
    let is_open = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            assert_eq!(n.mailbox, View::Promotions);
            n.subscriptions.is_open()
        })
    };
    for back in ["escape", "secondary-[", "click"] {
        let at = button(cx).expect("over Newsletters").center();
        cx.simulate_click(at, gpui::Modifiers::none());
        cx.run_until_parked();
        assert!(is_open(cx), "{back}");
        if back == "click" {
            let at = cx
                .debug_bounds("subscriptions-back")
                .expect("back")
                .center();
            cx.simulate_click(at, gpui::Modifiers::none());
        } else {
            cx.simulate_keystrokes(back);
        }
        cx.run_until_parked();
        assert!(!is_open(cx), "{back}");
    }
}

#[test]
fn the_unopened_are_ticked_together_and_each_says_what_came_of_it() {
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    page(&nimbra, cx, "https://list.example/u");
    senders(
        &nimbra,
        cx,
        &[
            ("a", (5, 5, 0), "one://a.example/u", &["t1"]),
            // Some came before openings were counted.
            ("b", (9, 3, 0), "one://b.example/u", &["t2"]),
            ("unticked", (4, 4, 0), "one://c.example/u", &["t3"]),
            ("kept", (4, 4, 0), "one://d.example/u", &[]),
            ("opened", (4, 4, 1), "one://e.example/u", &[]),
            ("begun", (2, 2, 0), "one://f.example/u", &[]),
            ("page", (4, 4, 0), "https://g.example/u", &[]),
        ],
    );
    nimbra.update(cx, |n, cx| {
        let kept = n.subscriptions.lines[3].key();
        n.choose(kept, Some(Choice::Kept), cx);
    });
    cx.run_until_parked();
    let picks = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            let mut names: Vec<_> = n
                .subscriptions
                .picks()
                .into_iter()
                .map(Line::name)
                .collect();
            names.sort();
            names
        })
    };
    click(cx, "subscriptions-pick-unopened");
    assert_eq!(picks(cx), ["a", "b", "page", "unticked"]);
    click(cx, "subscription-pick unticked");
    click(cx, "subscription-pick opened");
    assert_eq!(picks(cx), ["a", "b", "opened", "page"]);
    click(cx, "subscriptions-ask");
    nimbra.update(cx, |n, _| n.subscriptions.archive = true);
    click(cx, "subscriptions-leave");
    assert!(picks(cx).is_empty());
    // Its page is all it takes: nothing is asked.
    assert_eq!(part(&nimbra, cx, "page"), Part::ByHand);
    nimbra.update(cx, |n, _| {
        let mut asked: Vec<_> = n.subscriptions.queue.iter().cloned().collect();
        asked.sort();
        assert_eq!(
            asked,
            [
                "https://a.example/u",
                "https://b.example/u",
                "https://e.example/u"
            ]
        );
        n.notice = None;
    });
    answer(&nimbra, cx, "https://a.example/u", Ok(()));
    answer(&nimbra, cx, "https://b.example/u", refused());
    assert_eq!(part(&nimbra, cx, "a"), Part::Left);
    assert_eq!(part(&nimbra, cx, "b"), Part::ByHand);
    assert_eq!(part(&nimbra, cx, "opened"), Part::Waiting);
    assert_eq!(part(&nimbra, cx, "unticked"), Part::Never);
    nimbra.read_with(cx, |n, _| {
        assert!(n.notice.is_none(), "the lines say it");
        assert_eq!((n.subscriptions.asked, n.subscriptions.took), (3, 1));
    });
    assert_eq!(
        in_inbox(&fake),
        ["t2", "t3"],
        "only what was left is archived"
    );
    // The page closed, the last answer is said.
    nimbra.update(cx, |n, cx| n.close_subscriptions(cx));
    answer(&nimbra, cx, "https://e.example/u", Ok(()));
    nimbra.read_with(cx, |n, _| assert!(n.notice.is_some()));
}

#[test]
fn one_that_still_writes_is_finished_by_hand_and_never_asked_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    let key = page(&nimbra, cx, "https://list.example/u");
    nimbra.update(cx, |n, cx| {
        let left = Choice::Left {
            way: Way::OneClick,
            at_ms: 0,
        };
        n.choose(key.clone(), Some(left), cx);
        let (_, why, opened, _) = n.by_hand(&key).expect("by hand");
        assert_eq!((why, opened), (Why::StillWrites, false));
        assert!(n.subscriptions.picks().is_empty());
    });
    cx.run_until_parked();
    click(cx, "subscription-open deals@city.example");
    nimbra.read_with(cx, |n, _| {
        assert!(n.subscriptions.sent.is_empty());
        assert_eq!(
            n.subscriptions.choices.get(&key),
            Some(&by_hand(Why::StillWrites, true))
        );
    });
}

#[test]
fn one_link_for_two_accounts_is_asked_once() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    page(&nimbra, cx, "https://list.example/u");
    let two: &[Sender<'_>] = &[
        ("a", (5, 5, 0), "one://list.example/u", &[]),
        ("b", (5, 5, 0), "one://list.example/u", &[]),
    ];
    senders(&nimbra, cx, two);
    click(cx, "subscriptions-pick-unopened");
    click(cx, "subscriptions-ask");
    click(cx, "subscriptions-leave");
    nimbra.read_with(cx, |n, _| {
        assert_eq!(
            (n.subscriptions.queue.len(), n.subscriptions.waiting()),
            (1, 2)
        );
    });
    answer(&nimbra, cx, "https://list.example/u", Ok(()));
    assert_eq!(part(&nimbra, cx, "a"), Part::Left);
    assert_eq!(part(&nimbra, cx, "b"), Part::Left);
}

/// The page's one line, ticked and left with its old emails put away once done.
fn leave_and_archive(cx: &mut gpui::VisualTestContext) {
    click(cx, "subscription-pick deals@city.example");
    click(cx, "subscriptions-ask");
    click(cx, "subscriptions-archive");
    click(cx, "subscriptions-leave");
}

#[test]
fn only_the_emails_the_user_was_told_of_are_archived() {
    let link = "https://list.example/u";
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let key = page(&nimbra, cx, link);
    leave_and_archive(cx);
    answer(&nimbra, cx, link, refused());
    // Since then, one came, and someone else wrote in another.
    nimbra.update(cx, |n, _| {
        n.subscriptions.lines[0].sender.in_inbox = vec!["t1".into(), "t3".into()];
    });
    click(cx, "subscription-open deals@city.example");
    nimbra.update(cx, |n, cx| n.done_by_hand(&key, cx));
    cx.run_until_parked();
    assert_eq!(in_inbox(&fake), ["t2", "t3"]);
}

#[test]
fn another_accounts_copy_stays_in_its_inbox() {
    use super::super::app_tests::{combine_in_all_inboxes, dedup_summary, launched_dedup};
    let now = chrono::Utc::now().timestamp_millis();
    let fakes = [Fake::new("a@example.com"), Fake::new("b@example.com")];
    for (fake, name) in fakes.iter().zip(["a", "b"]) {
        for n in 1..=2 {
            let message = format!("<news-{n}@list.example>");
            let id = format!("{name}{n}");
            fake.add(dedup_summary(
                &id,
                &["INBOX"],
                now - n * 1_000,
                "",
                &message,
            ));
        }
    }
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_dedup(&mut app, &fakes);
    combine_in_all_inboxes(&nimbra, cx);
    nimbra.read_with(cx, |n, _| assert_eq!(n.mails.len(), 2));
    // On screen as one row, in one account then in the other.
    nimbra.update(cx, |n, cx| n.archive_in(&ids[0], "a1", cx));
    nimbra.update(cx, |n, cx| n.archive_in(&ids[1], "b2", cx));
    cx.run_until_parked();
    let kept = |fake: &Fake, id: &str| fake.labels_of(id).iter().any(|l| l == "INBOX");
    let all = [
        kept(&fakes[0], "a1"),
        kept(&fakes[0], "a2"),
        kept(&fakes[1], "b1"),
        kept(&fakes[1], "b2"),
    ];
    assert_eq!(all, [false, true, true, false]);
}

#[test]
fn a_list_left_from_an_email_is_not_asked_again_once_the_page_has_it() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    let link = "https://list.example/older";
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        let key = format!("{account}\ndeals@city.example");
        // Before the page read anything, and by an older email's link.
        n.subscriptions.from_mail.insert(link.into(), key);
        n.unsubscribing.insert(link.into(), reading::Leaving::Asked);
        cx.notify();
    });
    page(&nimbra, cx, "https://list.example/newer");
    assert_eq!(part(&nimbra, cx, "deals@city.example"), Part::Waiting);
    answer(&nimbra, cx, link, Ok(()));
    assert_eq!(part(&nimbra, cx, "deals@city.example"), Part::Before);

    // The very link that was taken is never sent again either.
    let key = page(&nimbra, cx, link);
    nimbra.update(cx, |n, cx| {
        // What was said of the email is over the page's bar.
        n.notice = None;
        n.choose(key, None, cx);
    });
    cx.run_until_parked();
    leave_and_archive(cx);
    nimbra.read_with(cx, |n, _| assert!(n.subscriptions.queue.is_empty()));
    assert_eq!(part(&nimbra, cx, "deals@city.example"), Part::Left);
}

#[test]
fn a_list_asked_when_nimbra_closed_waits_for_the_user() {
    let link = "https://list.example/u";
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    let key = page(&nimbra, cx, link);
    leave_and_archive(cx);
    let asked = Choice::Asked {
        archive: vec!["t1".into(), "t2".into()],
    };
    nimbra.update(cx, |n, cx| {
        assert_eq!(n.subscriptions.choices.get(&key), Some(&asked));
        // What is left of it at the next launch.
        n.subscriptions.sent.clear();
        n.subscriptions.queue.clear();
        n.subscriptions.last.clear();
        let (_, why, ..) = n.by_hand(&key).expect("by hand");
        assert_eq!(why, Why::Unsure);
        assert!(n.subscriptions.unopened().is_empty(), "not offered again");
        cx.notify();
    });
    cx.run_until_parked();
    assert_eq!(part(&nimbra, cx, "deals@city.example"), Part::ByHand);
    click(cx, "subscription-again deals@city.example");
    nimbra.read_with(cx, |n, _| assert_eq!(n.subscriptions.queue, [link]));
}

#[test]
fn a_page_is_never_asked_in_place_of_the_list_that_did_not_answer() {
    let link = "https://list.example/u";
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    let key = page(&nimbra, cx, link);
    leave_and_archive(cx);
    answer(&nimbra, cx, link, Err(anyhow::anyhow!("offline")));
    let again = "subscription-again deals@city.example";
    assert!(cx.debug_bounds(again).is_some());
    // Its newest email only has a page.
    nimbra.update(cx, |n, cx| {
        n.subscriptions.lines[0].sender.unsubscribe = "https://list.example/page".into();
        n.subscriptions.lines[0].sender.one_click = false;
        n.ask_again(&key, cx);
        assert!(n.subscriptions.sent.is_empty());
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds(again).is_none());
}

#[test]
fn an_account_removed_takes_what_was_decided_with_it() {
    let link = "https://list.example/u";
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    let key = page(&nimbra, cx, link);
    leave_and_archive(cx);
    nimbra.update(cx, |n, cx| {
        let account = n.account_id.clone();
        let other = "other\nx@y.example".to_string();
        n.subscriptions.choices.insert(other.clone(), Choice::Kept);
        n.forget_subscriptions(&account, cx);
        assert!(!n.subscriptions.choices.contains_key(&key));
        assert!(n.subscriptions.choices.contains_key(&other));
        assert!(n.subscriptions.queue.is_empty() && n.subscriptions.sent.is_empty());
    });
}

#[test]
fn a_list_whose_email_is_warned_about_is_not_on_the_page() {
    let now = chrono::Utc::now().timestamp_millis();
    let fake = Fake::new("me@example.com");
    let db = MailStore::temp();
    for id in ["good", "scam"] {
        fake.add(Fake::thread(id, &["INBOX"], now - 1_000));
    }
    nimbra_core::mailstore::page(&*fake, &db, View::Inbox, None, None, 10).expect("listed");
    for id in ["good", "scam"] {
        let mut message = mail::Provider::thread(&*fake, id).expect("read").remove(0);
        message.from.address = format!("{id}@list.example");
        message.timestamp_ms = now - 1_000;
        message.unsubscribe = Some("https://list.example/u".into());
        message.one_click = true;
        if id == "scam" {
            // A program dressed as a document: the strong warning, whoever is known.
            message.attachments = vec![mail::Attachment {
                message_id: message.key.clone(),
                attachment_id: "1".into(),
                name: "invoice.pdf.exe".into(),
                mime: "application/octet-stream".into(),
                size: 9,
                rfc_message_id: None,
            }];
        }
        assert!(db.keep_thread(id, vec![message]).expect("kept"));
    }
    assert_eq!(db.subscriptions(0).expect("read").len(), 2);
    let suspects = Mutex::new(Suspects::new());
    let sources = [("a".to_string(), db.clone(), None)];
    // The second time from what the first one found.
    for _ in 0..2 {
        let found = read(&sources, 0, true, &suspects).expect("settled");
        let addresses: Vec<_> = (found.lines.into_iter())
            .map(|l| l.sender.address)
            .collect();
        assert_eq!(addresses, ["good@list.example"]);
    }
}

#[test]
fn nothing_reaches_the_list_under_the_page() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    // A conversation to go back to.
    nimbra.update(cx, |n, _| n.back = vec![1]);
    page(&nimbra, cx, "https://list.example/u");
    let selected = nimbra.read_with(cx, |n, _| n.selected);
    nimbra.update_in(cx, |n, window, cx| {
        n.select_all(cx);
        assert!(n.picked.is_empty(), "nothing picked unseen");
        n.pane = Pane::List;
        n.open_context_menu_here(window, cx);
        assert!(!n.menu_open(), "no menu of a hidden row");
        n.toggle_unread_only(cx);
        assert!(!n.unread_only);
        assert!(!n.menu_state().open);
        n.go_forward(cx);
        assert!(n.subscriptions.is_open());
        // Back leaves the page, and the conversation before stays where it was.
        assert!(n.can_go_back());
        n.go_back(cx);
        assert!(!n.subscriptions.is_open());
        assert_eq!((n.selected, n.back.clone()), (selected, vec![1]));
    });
}

#[test]
fn the_keys_come_back_when_the_page_is_left_from_one_of_its_buttons() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    page(&nimbra, cx, "https://list.example/u");
    // A sender ticked: the bar has its buttons.
    cx.simulate_keystrokes("j x tab");
    cx.run_until_parked();
    nimbra.update_in(cx, |n, window, _| {
        assert!(n.subscriptions.stops.has_focus(window))
    });
    nimbra.update(cx, |n, cx| {
        n.leave_subscriptions();
        cx.notify();
    });
    cx.run_until_parked();
    nimbra.update_in(cx, |n, window, _| assert!(n.focus.is_focused(window)));
}

#[test]
fn the_last_account_signed_out_leaves_the_page() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    page(&nimbra, cx, "https://list.example/u");
    nimbra.update(cx, |n, cx| {
        n.subscriptions.reading = true;
        let read = n.subscriptions.serial;
        n.sign_out(cx);
        assert!(!n.subscriptions.is_open());
        assert!(n.subscriptions.lines.is_empty());
        // A read under way does not bring its senders back, nor hold up the next one.
        assert!(n.subscriptions.serial != read && !n.subscriptions.reading);
    });
}

#[test]
fn a_list_answered_while_it_waited_its_turn_is_not_asked_again() {
    let link = "https://list.example/u";
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    page(&nimbra, cx, link);
    leave_and_archive(cx);
    nimbra.update(cx, |n, _| assert_eq!(n.subscriptions.queue, [link]));
    // The reader's button asked it meanwhile.
    answer(&nimbra, cx, link, refused());
    nimbra.update(cx, |n, _| assert!(n.subscriptions.queue.is_empty()));
}

#[test]
fn nothing_is_archived_for_a_sender_no_longer_read() {
    let link = "https://list.example/u";
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    let key = page(&nimbra, cx, link);
    leave_and_archive(cx);
    // Another Space is shown before the list answers.
    nimbra.update(cx, |n, _| n.subscriptions.lines.clear());
    answer(&nimbra, cx, link, Ok(()));
    assert_eq!(in_inbox(&fake), ["t1", "t2", "t3"]);
    nimbra.read_with(cx, |n, _| {
        assert!(matches!(
            n.subscriptions.choices.get(&key),
            Some(Choice::Left { .. })
        ));
    });
}

#[test]
fn the_page_is_used_with_the_keyboard_alone() {
    use super::super::a11y_tests::{A11yTree as Tree, press, screen_reader_on};
    let link = "https://list.example/u";
    let fake = inbox();
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, fake.clone());
    page(&nimbra, cx, link);
    screen_reader_on(cx);
    let keys = |cx: &mut gpui::VisualTestContext, keys: &'static str| {
        for key in keys.split(' ') {
            cx.simulate_keystrokes(key);
            // GPUI presses a focused control as the key comes back up.
            let up = gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse(key).expect("a key"),
            };
            cx.update(|window, cx| window.dispatch_event(gpui::PlatformInput::KeyUp(up), cx));
            cx.run_until_parked();
        }
    };
    let on = |cx: &mut gpui::VisualTestContext| {
        let node = Tree::of(cx).focused();
        node.and_then(|n| n.label().map(str::to_string))
            .unwrap_or_default()
    };
    // The line, then the last button: Unsubscribe, which asks.
    keys(cx, "j x shift-tab");
    assert_eq!(on(cx), "Unsubscribe");
    keys(cx, "enter");
    let state = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            (
                n.subscriptions.asking,
                n.subscriptions.archive,
                n.subscriptions.waiting(),
            )
        })
    };
    assert_eq!(state(cx), (true, false, 0));
    // The keys are on Cancel: pressing Return twice leaves nobody.
    assert_eq!(on(cx), "Cancel");
    keys(cx, "tab tab space");
    assert_eq!(state(cx), (true, true, 0));
    keys(cx, "shift-tab enter");
    assert_eq!(state(cx).2, 1);
    answer(&nimbra, cx, link, Err(anyhow::anyhow!("offline")));
    // A screen reader hears whose button it is.
    let again = (Tree::of(cx).with_role("Button").into_iter())
        .find(|b| b.label().is_some_and(|l| l.starts_with("Try again")))
        .expect("try again");
    assert!(
        again
            .label()
            .is_some_and(|l| l.contains("deals@city.example"))
    );
    press(cx, &again);
    cx.run_until_parked();
    assert_eq!(state(cx).2, 1);
    answer(&nimbra, cx, link, Ok(()));
    assert_eq!(in_inbox(&fake), ["t3"]);
}

#[test]
fn the_page_is_about_the_account_shown_and_about_all_from_all_inboxes() {
    use super::super::app_tests::{combine_in_all_inboxes, launched_dedup};
    let now = chrono::Utc::now().timestamp_millis();
    let fakes = [Fake::new("a@example.com"), Fake::new("b@example.com")];
    fakes[0].add(Fake::thread("a1", &["INBOX"], now));
    fakes[1].add(Fake::thread("b1", &["INBOX"], now));
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_dedup(&mut app, &fakes);
    let link = "https://list.example/u";
    let open = |cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |n, cx| n.show_subscriptions(cx));
        cx.run_until_parked();
        // One sender in each account, as the kept mail would give them.
        nimbra.update(cx, |n, cx| {
            n.subscriptions.lines = (ids.iter().zip(["a1", "b1"]))
                .map(|(id, thread)| {
                    let mut line = line("deals@city.example", (5, 5, 0));
                    line.account = id.clone();
                    line.sender.one_click = true;
                    line.sender.unsubscribe = format!("{link}/{thread}");
                    line.sender.in_inbox = vec![thread.into()];
                    line
                })
                .collect();
            cx.notify();
        });
        cx.run_until_parked();
    };
    let listed = |cx: &mut gpui::VisualTestContext| -> Vec<String> {
        nimbra.read_with(cx, |n, _| {
            let page = &n.subscriptions;
            (page.items(&[]).iter())
                .filter_map(|item| match item {
                    Item::Row(_, i, ..) => Some(page.lines[*i].account.clone()),
                    _ => None,
                })
                .collect()
        })
    };
    let switch = |cx: &mut gpui::VisualTestContext, id: &String| {
        nimbra.update(cx, |n, cx| n.switch_account(id.clone(), cx));
        cx.run_until_parked();
    };

    switch(cx, &ids[0]);
    open(cx);
    assert_eq!(listed(cx), [ids[0].clone()]);
    // Only what is seen is ticked and left.
    click(cx, "subscriptions-pick-unopened");
    click(cx, "subscriptions-ask");
    click(cx, "subscriptions-archive");
    click(cx, "subscriptions-leave");
    nimbra.read_with(cx, |n, _| assert_eq!(n.subscriptions.waiting(), 1));

    switch(cx, &ids[1]);
    nimbra.read_with(cx, |n, _| assert!(!n.subscriptions.is_open()));
    open(cx);
    assert_eq!(listed(cx), [ids[1].clone()]);
    // The first account's list answers meanwhile: its emails are archived all the same.
    answer(&nimbra, cx, &format!("{link}/a1"), Ok(()));
    let kept = |fake: &Fake, id: &str| fake.labels_of(id).iter().any(|l| l == "INBOX");
    assert!(!kept(&fakes[0], "a1") && kept(&fakes[1], "b1"));
    assert_eq!(listed(cx), [ids[1].clone()]);

    nimbra.update(cx, |n, cx| n.close_subscriptions(cx));
    combine_in_all_inboxes(&nimbra, cx);
    open(cx);
    assert_eq!(listed(cx).len(), 2);
}

#[test]
fn those_left_are_out_of_the_way_once_the_page_is_opened_again() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    page(&nimbra, cx, "https://list.example/u");
    let three: &[Sender<'_>] = &[
        ("a", (5, 5, 0), "one://a.example/u", &[]),
        ("b", (5, 5, 0), "one://b.example/u", &[]),
        ("c", (5, 5, 0), "one://c.example/u", &[]),
    ];
    senders(&nimbra, cx, three);
    click(cx, "subscriptions-pick-unopened");
    click(cx, "subscriptions-ask");
    click(cx, "subscriptions-leave");
    answer(&nimbra, cx, "https://a.example/u", Ok(()));
    answer(&nimbra, cx, "https://b.example/u", refused());
    assert_eq!(part(&nimbra, cx, "a"), Part::Left);
    let again = |cx: &mut gpui::VisualTestContext| {
        nimbra.update(cx, |n, cx| {
            assert!(n.close_subscriptions(cx));
            // Not read again: the test's senders are in no kept mail.
            let lines = n.subscriptions.lines.clone();
            n.show_subscriptions(cx);
            n.subscriptions.serial += 1;
            n.subscriptions.lines = lines;
        });
        cx.run_until_parked();
    };
    again(cx);
    assert_eq!(part(&nimbra, cx, "a"), Part::Before);
    // What is not done stays on top.
    assert_eq!(part(&nimbra, cx, "b"), Part::ByHand);
    assert_eq!(part(&nimbra, cx, "c"), Part::Waiting);
    // Answered while the page shows: said there, until it is opened again.
    answer(&nimbra, cx, "https://c.example/u", Ok(()));
    assert_eq!(part(&nimbra, cx, "c"), Part::Left);
    again(cx);
    assert_eq!(part(&nimbra, cx, "c"), Part::Before);
}

#[test]
fn the_page_has_a_row_in_the_sidebar_without_any_category() {
    use crate::keyboard::Row as SidebarRow;
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    let rows = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            assert!(n.sidebar_now().split.is_empty(), "no categories");
            n.sidebar_now().rows()
        })
    };
    let listed = rows(cx);
    let at = (listed.iter()).position(|r| *r == SidebarRow::Subscriptions);
    assert_eq!(
        listed[at.expect("listed") + 1],
        SidebarRow::Mailbox(View::Files)
    );
    click(cx, "sidebar-subscriptions");
    // A page like the others there: nothing to go back to.
    assert!(cx.debug_bounds("subscriptions-back").is_none());
    nimbra.read_with(cx, |n, _| {
        assert!(n.subscriptions.is_open());
        assert_eq!(n.sidebar_now().here(), SidebarRow::Subscriptions);
    });
    // The mailbox under it, clicked, takes its place.
    nimbra.update(cx, |n, cx| {
        n.go_to_row(SidebarRow::Mailbox(View::Inbox), cx)
    });
    nimbra.read_with(cx, |n, _| assert!(!n.subscriptions.is_open()));
    // Hidden, it is there only while the page is open.
    nimbra.update(cx, |n, _| n.mark_hidden(Listed::Subscriptions, true));
    assert!(!rows(cx).contains(&SidebarRow::Subscriptions));
    nimbra.update(cx, |n, cx| n.show_subscriptions(cx));
    assert!(rows(cx).contains(&SidebarRow::Subscriptions));
    nimbra.update(cx, |n, cx| {
        n.close_subscriptions(cx);
        n.show_hidden_in("mailbox", cx);
    });
    assert!(rows(cx).contains(&SidebarRow::Subscriptions));
}

#[test]
fn its_row_moves_and_resets_as_a_mailbox_does() {
    use crate::keyboard::Row as SidebarRow;
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    let above = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| {
            let rows = n.sidebar_now().rows();
            let at = rows.iter().position(|r| *r == SidebarRow::Subscriptions);
            rows[at.expect("listed") - 1].clone()
        })
    };
    let first = above(cx);
    // Dropped on Drafts, it takes its place.
    nimbra.update(cx, |n, cx| {
        n.move_in_sidebar("mailbox", Listed::Subscriptions, View::Drafts, cx)
    });
    let order = nimbra.read_with(cx, |n, _| n.settings.sidebar_order["mailbox"].clone());
    let at = |name: &str| order.iter().position(|n| n == name).expect("kept");
    assert_eq!(at("subscriptions") + 1, at("drafts"));
    // A mailbox dropped on it, too, and its menu moves it back up.
    nimbra.update(cx, |n, cx| {
        n.move_in_sidebar("mailbox", View::Trash, Listed::Subscriptions, cx)
    });
    assert_eq!(above(cx), SidebarRow::Mailbox(View::Trash));
    nimbra.update(cx, |n, cx| {
        assert!(n.move_sidebar_row(Listed::Subscriptions, -1, cx))
    });
    assert_ne!(above(cx), SidebarRow::Mailbox(View::Trash));
    nimbra.update(cx, |n, cx| n.reset_sidebar_section("mailbox", cx));
    assert_eq!(above(cx), first);
}

#[test]
fn a_screen_reader_hears_the_sender_the_keys_are_on() {
    use crate::app::a11y_tests::{A11yTree, screen_reader_on};
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    page(&nimbra, cx, "https://list.example/u");
    let both: &[Sender<'_>] = &[
        ("a", (5, 5, 0), "one://a.example/u", &[]),
        ("b", (4, 4, 0), "one://b.example/u", &[]),
    ];
    senders(&nimbra, cx, both);
    screen_reader_on(cx);
    let said = |cx: &mut gpui::VisualTestContext, name: &str| {
        cx.run_until_parked();
        let focused = A11yTree::of(cx).focused().expect("a node said as focused");
        assert_eq!(focused.role(), "CheckBox");
        let label = focused.label().unwrap_or_default().to_string();
        assert!(label.starts_with(name), "{label}");
    };
    cx.simulate_keystrokes("j");
    said(cx, "a");
    cx.simulate_keystrokes("j");
    said(cx, "b");
}

#[test]
fn a_part_folds_and_can_still_be_ticked_whole() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = signed_in(&mut app, inbox());
    page(&nimbra, cx, "https://list.example/u");
    let both: &[Sender<'_>] = &[
        ("a", (5, 5, 0), "one://a.example/u", &[]),
        ("b", (4, 4, 0), "one://b.example/u", &[]),
        ("opened", (5, 5, 2), "one://c.example/u", &[]),
    ];
    senders(&nimbra, cx, both);
    let listed = |cx: &mut gpui::VisualTestContext| -> Vec<String> {
        nimbra.read_with(cx, |n, _| {
            let page = &n.subscriptions;
            (page.items(&n.settings.collapsed).into_iter())
                .filter_map(|item| match item {
                    Item::Row(_, i, ..) => Some(page.lines[i].name()),
                    _ => None,
                })
                .collect()
        })
    };
    let picked = |cx: &mut gpui::VisualTestContext| {
        nimbra.read_with(cx, |n, _| n.subscriptions.picks().len())
    };
    assert_eq!(listed(cx), ["a", "b", "opened"]);
    click(cx, "subscriptions-never");
    assert_eq!(listed(cx), ["opened"]);
    // The keys go to what is listed.
    cx.simulate_keystrokes("j x");
    cx.run_until_parked();
    assert_eq!(picked(cx), 1);
    // Ticked out of sight, and unticked by the same button.
    click(cx, "subscriptions-pick-unopened");
    assert_eq!(picked(cx), 3);
    click(cx, "subscriptions-pick-unopened");
    assert_eq!(picked(cx), 1);
    // It stays folded once the page is opened again.
    nimbra.update(cx, |n, cx| {
        assert!(n.close_subscriptions(cx));
        let lines = n.subscriptions.lines.clone();
        n.show_subscriptions(cx);
        n.subscriptions.serial += 1;
        n.subscriptions.lines = lines;
    });
    cx.run_until_parked();
    assert_eq!(listed(cx), ["opened"]);
    click(cx, "subscriptions-never");
    click(cx, "subscriptions-others");
    assert_eq!(listed(cx), ["a", "b"]);
    // Alone, the others have no heading to unfold them from: they show.
    senders(&nimbra, cx, &both[2..]);
    assert_eq!(listed(cx), ["opened"]);
}

#[test]
fn the_page_goes_from_a_mailbox_to_another_with_what_is_ticked() {
    use super::super::app_tests::{combine_in_all_inboxes, launched_dedup};
    let now = chrono::Utc::now().timestamp_millis();
    let fakes = [Fake::new("a@example.com"), Fake::new("b@example.com")];
    fakes[0].add(Fake::thread("a1", &["INBOX"], now));
    fakes[1].add(Fake::thread("b1", &["INBOX"], now));
    let mut app = gpui::TestAppContext::single();
    let (_one, ids, nimbra, cx) = launched_dedup(&mut app, &fakes);
    combine_in_all_inboxes(&nimbra, cx);
    nimbra.update(cx, |n, cx| n.show_subscriptions(cx));
    cx.run_until_parked();
    // Two senders for the second account, none for the first.
    nimbra.update(cx, |n, cx| {
        n.subscriptions.lines = (["x@city.example", "y@city.example"].iter())
            .map(|address| {
                let mut line = line(address, (5, 5, 0));
                line.account = ids[1].clone();
                line
            })
            .collect();
        cx.notify();
    });
    cx.run_until_parked();
    assert!(cx.debug_bounds("subscriptions-mailbox").is_some());
    click(cx, "subscription-pick x@city.example");
    nimbra.update(cx, |n, cx| {
        let (items, counts) = n.subscription_mailbox_items(&Theme::dark());
        // Every mailbox, then those with senders before those with none.
        assert_eq!((items.len(), counts.len()), (3, 3));
        assert_eq!(counts, ["2", "2", "0"]);
        assert_eq!(
            n.subscriptions.mailboxes,
            [None, Some(ids[1].clone()), Some(ids[0].clone())]
        );
        assert!(n.subscription_mailbox_tree().is_none(), "few: no search");
        n.pick_subscription_mailbox(2, cx);
    });
    cx.run_until_parked();
    nimbra.read_with(cx, |n, _| {
        let page = &n.subscriptions;
        assert_eq!(page.only.as_ref(), Some(&ids[0]));
        assert!(page.items(&[]).is_empty());
        // Still ticked, and the bar says where.
        let picks = page.picks();
        assert_eq!(picks.len(), 1);
        let said = n.picked_where(&picks).expect("two mailboxes");
        assert!(said.starts_with("1 in "), "{said}");
    });
    assert!(cx.debug_bounds("subscriptions-ask").is_some());
    // Its account gone, the page is about all of them again.
    nimbra.update(cx, |n, cx| n.forget_subscriptions(&ids[0], cx));
    nimbra.read_with(cx, |n, _| assert_eq!(n.subscriptions.only, None));
}
