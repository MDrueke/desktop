//! The sample mail to group by sender (`NIMBRA_SCREEN=grouped` and its like): Stripe and
//! Linear have more conversations than in the plain sample.

use super::*;
use crate::when::Age;

/// `inbox()` with the rest of the grouped senders' conversations, each at its date.
pub fn inbox() -> Vec<Mail> {
    let mut mails = super::inbox();
    let start = |mails: &[Mail], age| mails.iter().position(|m| m.age == age);
    let week = start(&mails, Age::ThisWeek).unwrap_or(mails.len());
    mails.extend(
        [
            stripe(
                "Stripe",
                "Payout sent",
                "€19,640.00 arrived in the account ending 4421.",
                "Nov 11",
            ),
            linear("NIM-190 was closed", "Merged by Jonah Reyes.", "Nov 10"),
            stripe(
                "Stripe Billing",
                "Your receipt from Paper & Co",
                "Receipt #2208-4102. Paid with Visa ending 4421.",
                "Nov 9",
            ),
            stripe(
                "Stripe",
                "New login to your account",
                "A new device signed in from Zagreb. Was this you?",
                "Nov 4",
            ),
        ]
        .map(|mut m| {
            m.age = Age::Month(11);
            m
        }),
    );
    let mut support = stripe(
        "Stripe Support",
        "Re: Payout schedule",
        "Your payouts are now weekly. Anything else we can help with?",
        "Wednesday",
    );
    support.age = Age::ThisWeek;
    let mut moved = linear(
        "NIM-208 was moved to Done",
        "Moved by Elena Brooks.",
        "Wednesday",
    );
    moved.age = Age::ThisWeek;
    mails.splice(week..week, [support, moved]);
    let receipt = stripe(
        "Stripe Billing",
        "Your receipt from Lumen Studio",
        "Receipt #2208-4417. Paid with Visa ending 4421.",
        "6:05",
    );
    mails.insert(week, receipt);
    named(mails)
}

/// Each names its sender as a listed row does.
pub fn named(mut mails: Vec<Mail>) -> Vec<Mail> {
    for m in &mut mails {
        if m.header.from.address.is_empty() {
            m.header.from = person(&m.sender, &m.sender_address);
            m.cast = sample_cast(m);
        }
    }
    mails
}

fn stripe(
    sender: &'static str,
    subject: &'static str,
    snippet: &'static str,
    time: &'static str,
) -> Mail {
    let (initials, tone, address) = match sender {
        "Stripe Billing" => ("SB", Tone::Violet, "receipts@stripe.example"),
        "Stripe Support" => ("SS", Tone::Sky, "support@stripe.example"),
        _ => ("S", Tone::Graphite, "payouts@stripe.example"),
    };
    from(
        address,
        mail(sender, initials, tone, subject, snippet, time),
    )
}

fn linear(subject: &'static str, snippet: &'static str, time: &'static str) -> Mail {
    let listed = mail("Linear", "L", Tone::Sky, subject, snippet, time);
    from("notifications@linear.example", listed)
}

/// A one-message conversation from `address`, its snippet its text.
fn from(address: &str, mut m: Mail) -> Mail {
    m.sender_address = address.into();
    m.authenticity = mail::Authenticity::Pass;
    m.body = rich::from_text(vec![m.snippet.to_string()]).into();
    m.cast = sample_cast(&m);
    m
}
