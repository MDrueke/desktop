//! The small window that asks before an assistant's message goes (`mcp`), over whatever app
//! the user is in: they answer without leaving their conversation, and Nimbra's own window
//! stays where it is. After a yes, a pill in the same place counts down the Undo delay.
//!
//! On a Mac, where a panel can take the keyboard while another app stays in front. Elsewhere
//! the question is the main window's sheet (`Ask::SendForAssistant`).
//!
//! It never takes the keyboard by itself: the user may be typing. A click in it gives it the
//! keyboard, and so does bringing Nimbra forward while it asks
//! (`Nimbra::question_takes_keys`); before either, Return and Space are no answer.

use std::rc::Rc;
use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{
    App, Bounds, Context, DisplayId, FocusHandle, FontWeight, KeyDownEvent, Pixels, Point, Render,
    ScrollHandle, SharedString, Subscription, Window, WindowHandle, div, prelude::*, px, size,
};

use super::menus::{MENU_MARGIN, popup_shadows, remove_popup};
use super::reading::button_width;
use super::{
    AssistantChoice, AssistantSend, assistant_name, assistant_send_text, short, text_width,
    title_text,
};
use crate::a11y::{Accessible as _, spoken_join};
use crate::mcp::choices::Choice;
use crate::mcp::text;
use crate::theme::Theme;
use crate::ui::{ButtonKind, OwnPress as _, Press as _, button, dp, icon, to_screen};

/// Whether the question has its own window here.
pub(crate) const ON: bool = cfg!(target_os = "macos");

/// The same, or as a test has it.
pub(super) fn on() -> bool {
    #[cfg(test)]
    if let Some(on) = TEST_ON.get() {
        return on;
    }
    ON
}

#[cfg(test)]
thread_local! {
    /// Tests ask in the window, or in the sheet, whatever they run on.
    pub(super) static TEST_ON: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
}

/// The question's card, in design points.
const WIDTH: f32 = 440.;
const MOST_HEIGHT: f32 = 600.;
const PILL_HEIGHT: f32 = 48.;
/// The most people a question about mail names; a number says how many more.
const MOST_NAMED: usize = 6;
/// The most files a message names; a number says how many more.
const MOST_FILES: usize = 3;
/// A message to more people than this says how many: their list may scroll.
const MOST_UNCOUNTED: usize = 3;

/// Send does nothing this soon after the window opens: the second click of a double click
/// on the conversation's own Send. Nor by a key this soon after the last Tab, or after the
/// window took the keyboard.
pub(super) const SETTLE: Duration = Duration::from_millis(600);

/// How long "Not sent" stays.
const SAID: Duration = Duration::from_secs(5);

/// What the user did in the window. Closed in any other way, it is a no.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Did {
    /// Yes: to send it, to delete it, or to what was asked about mail.
    Send,
    Edit,
    Cancel,
    Undo,
}

/// Hears it, and in which window.
pub(super) type Tell = Rc<dyn Fn(Did, WindowHandle<SendWindow>, &mut App)>;

/// Where the window goes: in the middle of the display the pointer is on. The pill comes
/// back to the same place.
#[derive(Clone, Copy)]
pub(super) struct Place {
    display: Option<DisplayId>,
    area: Bounds<Pixels>,
}

impl Place {
    pub(super) fn at_pointer(cx: &App) -> Place {
        // Tests have no screens of their own to ask about.
        let display = (!cfg!(test))
            .then(|| crate::popup::display_at(crate::blur::screen_pointer(), cx))
            .flatten()
            .or_else(|| cx.primary_display().map(|d| d.id()));
        let area = display
            .and_then(|display| crate::popup::usable_area(display, cx))
            .unwrap_or_else(|| Bounds::new(Point::default(), size(px(1200.), px(800.))));
        Place { display, area }
    }

    /// A card of this size in design points, with the margin its shadow needs.
    fn bounds(&self, width: f32, height: f32) -> Bounds<Pixels> {
        let room = |card: f32, most: Pixels| to_screen(card + 2. * MENU_MARGIN).min(most);
        let window = size(
            room(width, self.area.size.width),
            room(height, self.area.size.height),
        );
        Bounds::centered_at(self.area.center(), window)
    }
}

enum Stage {
    Asking {
        send: Arc<AssistantSend>,
        can_edit: bool,
    },
    /// About mail in the conversation: leave a list, let someone in…
    Choosing(Arc<AssistantChoice>),
    /// The user said yes: it goes at this moment, after this long.
    Leaving(Instant, Duration),
    /// They pressed Undo.
    Unsent,
}

pub(super) struct SendWindow {
    stage: Stage,
    handle: WindowHandle<SendWindow>,
    opened: Instant,
    /// It has been answered: a second click says nothing more.
    answered: bool,
    focus: FocusHandle,
    /// The user brought the keyboard here (a click, or Nimbra brought forward), and no other
    /// window has had it since: Return and Space are meant for this one.
    armed: bool,
    /// The user has had the keyboard here: bringing Nimbra forward doesn't give it again.
    had_keys: bool,
    /// Since when a key may answer (`SETTLE`): the last Tab, or the keyboard coming here.
    keys_since: Instant,
    /// The button Tab went to, which Return presses. None at first.
    picked: Option<Did>,
    people: ScrollHandle,
    text: ScrollHandle,
    tell: Tell,
    _activation: Subscription,
}

/// Asks about `send`. It only shows: the user may be typing.
pub(super) fn ask(
    send: Arc<AssistantSend>,
    place: Place,
    can_edit: bool,
    tell: Tell,
    cx: &mut App,
) -> anyhow::Result<WindowHandle<SendWindow>> {
    open(
        Stage::Asking { send, can_edit },
        place.bounds(WIDTH, MOST_HEIGHT),
        place,
        tell,
        cx,
    )
}

/// Asks about mail the user pressed something on, in the conversation.
pub(super) fn ask_choice(
    choice: Arc<AssistantChoice>,
    place: Place,
    tell: Tell,
    cx: &mut App,
) -> anyhow::Result<WindowHandle<SendWindow>> {
    open(
        Stage::Choosing(choice),
        place.bounds(WIDTH, MOST_HEIGHT),
        place,
        tell,
        cx,
    )
}

/// The pill after a yes, for as long as Undo can stop the message.
pub(super) fn leaving(
    delay: Duration,
    place: Place,
    tell: Tell,
    cx: &mut App,
) -> anyhow::Result<WindowHandle<SendWindow>> {
    let says = in_seconds(delay.as_secs());
    let undo = button_width(&t!("keyboard-undo-send"), cx);
    let width = pill_words(&says, cx) + 12. + undo;
    let handle = open(
        Stage::Leaving(Instant::now() + delay, delay),
        place.bounds(width, PILL_HEIGHT),
        place,
        tell,
        cx,
    )?;
    handle.update(cx, |_, _, cx| {
        cx.spawn(async move |this, cx| {
            // Drawn again often enough that no second is skipped; until it closes.
            while this.update(cx, |_, cx| cx.notify()).is_ok() {
                cx.background_executor()
                    .timer(Duration::from_millis(250))
                    .await;
            }
        })
        .detach();
    })?;
    Ok(handle)
}

/// "Not sent", a few seconds, in the place of the pill Undo was pressed in.
pub(super) fn unsent(place: Place, cx: &mut App) {
    let width = pill_words(&t!("app-assistant-unsent"), cx) + 10.;
    let opened = open(
        Stage::Unsent,
        place.bounds(width, PILL_HEIGHT),
        place,
        Rc::new(|_, _, _| {}),
        cx,
    );
    if let Ok(handle) = opened {
        cx.spawn(async move |cx| {
            cx.background_executor().timer(SAID).await;
            cx.update(|cx| remove_popup(handle, cx));
        })
        .detach();
    }
}

fn open(
    stage: Stage,
    bounds: Bounds<Pixels>,
    place: Place,
    tell: Tell,
    cx: &mut App,
) -> anyhow::Result<WindowHandle<SendWindow>> {
    crate::popup::open_over_apps(cx, bounds, place.display, false, |window, cx| {
        crate::popup::enter(window, false);
        let handle = window.window_handle();
        let handle = handle.downcast().expect("this window's own view");
        let view = cx.new(|cx| SendWindow {
            stage,
            handle,
            opened: Instant::now(),
            answered: false,
            focus: cx.focus_handle(),
            armed: false,
            had_keys: false,
            keys_since: Instant::now(),
            picked: None,
            people: ScrollHandle::new(),
            text: ScrollHandle::new(),
            tell,
            _activation: cx.observe_window_activation(
                window,
                |this: &mut SendWindow, window, cx| {
                    if window.is_window_active() {
                        this.keys_since = Instant::now();
                    } else {
                        // Coming back by itself, it is no more the user's doing than at first.
                        this.armed = false;
                        this.picked = None;
                    }
                    cx.notify();
                },
            ),
        });
        let focus = view.read(cx).focus.clone();
        window.focus(&focus, cx);
        view
    })
}

/// The width of a pill's words with the padding before them, and its border.
fn pill_words(words: &str, cx: &App) -> f32 {
    // A little air: the widths are measured a character at a time.
    (16. + text_width(words, 13., crate::theme::SANS, cx) * 1.07 + 8.).ceil()
}

fn in_seconds(n: u64) -> SharedString {
    t!("app-assistant-send-in", n = n.to_string())
}

/// Each person of a To, Cc or Bcc, split as sending splits them, without the characters no
/// one sees: their name (if any) and their address.
pub(super) fn people(list: &str) -> Vec<(String, String)> {
    list.split([',', ';'])
        .map(|person| text::clean(person).trim().to_string())
        .filter(|person| !person.is_empty())
        .map(|person| {
            let address = nimbra_core::mail::address_of(&person);
            let name = match person.rfind('<') {
                Some(at) if address != person => {
                    person[..at].trim().trim_matches('"').trim().to_string()
                }
                _ => String::new(),
            };
            (name, address)
        })
        .collect()
}

/// A row's label, before what it says.
fn labelled(t: &Theme, label: SharedString) -> gpui::Div {
    div().flex().gap(dp(10.)).child(
        div()
            .w(dp(56.))
            .flex_none()
            .text_color(t.text3)
            .child(label),
    )
}

/// A warning, `most` lines of it, beside its sign in `tone`.
fn warned(
    t: &Theme,
    says: SharedString,
    tone: gpui::Hsla,
    most: usize,
) -> gpui::Stateful<gpui::Div> {
    div()
        .id("send-warning")
        .role(gpui::Role::Note)
        .aria_label(says.clone())
        .flex()
        .gap(dp(8.))
        .text_color(t.text)
        .child(icon("alert", 15., tone).mt(dp(1.5)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .line_clamp(most)
                .text_ellipsis()
                .child(says),
        )
}

impl SendWindow {
    fn did(&mut self, did: Did, cx: &mut Context<Self>) {
        if self.answered || did == Did::Send && self.opened.elapsed() < SETTLE {
            return;
        }
        self.answered = true;
        // Once the window is done with this press: the answer closes it.
        let (tell, handle) = (self.tell.clone(), self.handle);
        cx.defer(move |cx| tell(did, handle, cx));
    }

    /// The user brought Nimbra forward: the question takes the keyboard, once, so it can be
    /// answered without the mouse.
    pub(super) fn take_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.had_keys {
            self.give_keys(window, cx);
        }
    }

    /// The user asked for the question itself (the command palette).
    pub(super) fn give_keys(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.answered {
            return;
        }
        self.had_keys = true;
        self.armed = true;
        self.picked = None; // nothing pressed before counts
        self.keys_since = Instant::now();
        window.activate_window();
        cx.notify();
    }

    /// The user's answer, long enough after the window opened.
    #[cfg(test)]
    pub(super) fn answer(&mut self, did: Did, cx: &mut Context<Self>) {
        // As if just opened: a test that typed first may have taken longer than `SETTLE`.
        self.opened = Instant::now();
        self.did(Did::Send, cx); // too soon: nothing
        self.settle();
        self.did(did, cx);
    }

    /// As if it had been open, and the last key pressed, a while ago.
    #[cfg(test)]
    pub(super) fn settle(&mut self) {
        self.opened -= SETTLE;
        self.keys_since -= SETTLE;
    }

    /// The button Tab is on.
    #[cfg(test)]
    pub(super) fn picked(&self) -> Option<Did> {
        self.picked
    }

    fn key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let stops: &[Did] = match &self.stage {
            Stage::Asking { send, can_edit } if *can_edit && !send.delete => {
                &[Did::Edit, Did::Cancel, Did::Send]
            }
            Stage::Asking { .. } | Stage::Choosing(_) => &[Did::Cancel, Did::Send],
            _ => return,
        };
        let modifiers = event.keystroke.modifiers;
        let key = event.keystroke.key.as_str();
        let back = key == "tab" && modifiers.shift && modifiers.number_of_modifiers() == 1;
        if event.is_held || modifiers.modified() && !back {
            return;
        }
        match key {
            "tab" => {
                let at = stops.iter().position(|s| Some(*s) == self.picked);
                let last = stops.len() - 1;
                self.keys_since = Instant::now();
                self.picked = Some(
                    stops[match at {
                        // Never the yes, by a single key.
                        None if back => last - 1,
                        None => 0,
                        Some(at) if back => at.checked_sub(1).unwrap_or(last),
                        Some(at) => (at + 1) % stops.len(),
                    }],
                );
                cx.notify();
            }
            "enter" | "space" => {
                let meant = self.armed && self.keys_since.elapsed() >= SETTLE;
                if let Some(did) = self.picked.filter(|_| meant) {
                    self.did(did, cx);
                }
            }
            "escape" => self.did(Did::Cancel, cx),
            _ => return,
        }
        cx.stop_propagation();
    }

    fn press(
        &self,
        t: &Theme,
        kind: ButtonKind,
        label: SharedString,
        did: Did,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<gpui::Div> {
        button(t, kind, &label, None)
            .id(match did {
                Did::Send => "send",
                Did::Edit => "edit",
                Did::Cancel => "cancel",
                Did::Undo => "undo",
            })
            .a11y_button(label)
            .press_soft()
            .relative()
            .when(self.picked == Some(did), |d| {
                d.aria_active_descendant()
                    .child(crate::ui::focus_edge(t, 9.))
            })
            .on_click(cx.listener(move |this, _, _, cx| this.did(did, cx)))
    }

    fn question(
        &self,
        t: &Theme,
        send: &AssistantSend,
        can_edit: bool,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        let draft = &send.draft;
        let title = if send.delete {
            t!("app-assistant-delete-title")
        } else {
            t!(
                "app-assistant-send-title",
                name = short(&assistant_name(&send.client), 30)
            )
        };
        let subject = match text::clean_to_edit(&draft.subject).trim() {
            "" => t!("reading-print-no-subject"),
            subject => SharedString::from(subject.to_string()),
        };
        // A row, read as one line: what it is, then who or what.
        let row = |id: &'static str, label: SharedString, says: &[String]| {
            let words = std::iter::once(label.as_ref()).chain(says.iter().map(String::as_str));
            labelled(t, label.clone())
                .id(id)
                .role(gpui::Role::Paragraph)
                .aria_label(spoken_join(words))
        };
        let value = || div().flex_1().min_w_0().flex().flex_col();
        let new = t!("app-assistant-send-new");
        let list = |id: &'static str, label: SharedString, list: &str| {
            let people = people(list);
            let says: Vec<String> = people
                .iter()
                .map(|(name, address)| {
                    let new = if send.is_unknown(address) {
                        new.as_ref()
                    } else {
                        ""
                    };
                    let parts = [name.as_str(), address, new];
                    parts
                        .into_iter()
                        .filter(|p| !p.is_empty())
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect();
            (!people.is_empty()).then(|| {
                row(id, label, &says).child(value().children(people.into_iter().map(
                    |(name, address)| {
                        let named = !name.is_empty();
                        let unknown = send.is_unknown(&address);
                        // The address on a line of its own where both don't fit.
                        div()
                            .flex()
                            .flex_wrap()
                            .gap_x(dp(6.))
                            .when(named, |d| d.child(div().max_w_full().child(name)))
                            .child(
                                div()
                                    .max_w_full()
                                    .when(named, |d| d.text_color(t.text3))
                                    .child(address),
                            )
                            .when(unknown, |d| {
                                d.child(
                                    div()
                                        .flex()
                                        .items_center()
                                        .gap(dp(4.))
                                        .child(icon("alert", 12., t.amber))
                                        .child(new.clone()),
                                )
                            })
                    },
                )))
            })
        };
        let from = draft
            .from
            .as_ref()
            .map_or_else(|| send.email.clone(), |p| p.address.clone());
        let files: Vec<String> = draft
            .attachments
            .iter()
            .map(|a| text::clean(&a.name))
            .collect();
        let more_files = files.len().saturating_sub(MOST_FILES);
        let count: usize = [&draft.to, &draft.cc, &draft.bcc]
            .iter()
            .map(|list| people(list).len())
            .sum();
        let unknown = send
            .unknown
            .iter()
            .map(|u| text::clean(u))
            .collect::<Vec<_>>()
            .join(", ");
        let words = SharedString::from(text::clean_to_edit(&assistant_send_text(draft)));
        let scrolled = |id: &'static str, most: f32, handle: &ScrollHandle| {
            div()
                .id(id)
                .max_h(dp(most))
                .overflow_y_scroll()
                .track_scroll(handle)
        };
        div()
            .id("send-question")
            .role(gpui::Role::AlertDialog)
            .aria_label(title.clone())
            .w_full()
            .max_h_full()
            .flex()
            .flex_col()
            .rounded(dp(14.))
            .overflow_hidden()
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .child(
                div()
                    .flex_none()
                    .px(dp(20.))
                    .pt(dp(16.))
                    .flex()
                    .flex_col()
                    .gap(dp(4.))
                    .child(div().text_color(t.text3).child(title))
                    .child(
                        title_text(&subject, 17., t.text)
                            .line_clamp(3)
                            .text_ellipsis()
                            .id("send-subject")
                            .role(gpui::Role::Heading)
                            .aria_label(subject.clone()),
                    ),
            )
            .when(count > MOST_UNCOUNTED, |d| {
                let says = t!("app-assistant-send-people", n = count);
                d.child(
                    div()
                        .id("send-count")
                        .role(gpui::Role::Paragraph)
                        .aria_label(says.clone())
                        .flex_none()
                        .px(dp(20.))
                        .pt(dp(8.))
                        .text_color(t.text2)
                        .child(says),
                )
            })
            .child(
                div()
                    .relative()
                    .flex_none()
                    .child(
                        scrolled("send-people", 150., &self.people)
                            .px(dp(20.))
                            .pt(dp(8.))
                            .flex()
                            .flex_col()
                            .gap(dp(2.))
                            .line_height(dp(20.))
                            .children(list("send-to", t!("app-assistant-send-to"), &draft.to))
                            .children(list("send-cc", t!("app-assistant-send-cc"), &draft.cc))
                            .children(list("send-bcc", t!("app-assistant-send-bcc"), &draft.bcc)),
                    )
                    .child(crate::scrollbars::bar(t, &self.people)),
            )
            // Always in sight, however many people there are.
            .child(
                div()
                    .flex_none()
                    .px(dp(20.))
                    .pt(dp(2.))
                    .pb(dp(12.))
                    .flex()
                    .flex_col()
                    .gap(dp(2.))
                    .line_height(dp(20.))
                    .child(
                        row(
                            "send-from",
                            t!("app-assistant-send-from"),
                            std::slice::from_ref(&from),
                        )
                        .child(value().child(from.clone())),
                    )
                    .when(!files.is_empty(), |d| {
                        let named = files.iter().take(MOST_FILES).cloned();
                        d.child(
                            row("send-files", t!("app-assistant-send-files"), &files).child(
                                value()
                                    // Cut in the middle: how a name ends says what it is.
                                    .children(named.map(|name| {
                                        div().truncate().text_ellipsis_middle().child(name)
                                    }))
                                    .when(more_files > 0, |d| d.child(format!("+{more_files}"))),
                            ),
                        )
                    }),
            )
            .when(!unknown.is_empty() && !send.delete, |d| {
                // Each of them is marked in the list too.
                let says = t!("app-assistant-send-unknown", people = unknown);
                d.child(
                    warned(t, says, t.amber, 4)
                        .flex_none()
                        .px(dp(20.))
                        .pb(dp(12.)),
                )
            })
            .child(
                div()
                    .relative()
                    .min_h(dp(60.))
                    .flex()
                    .flex_col()
                    .border_t_1()
                    .border_color(t.border)
                    .child(
                        scrolled("send-text", 216., &self.text)
                            .px(dp(20.))
                            .py(dp(14.))
                            .text_size(dp(14.))
                            .line_height(dp(21.))
                            .text_color(t.text2)
                            .role(gpui::Role::Paragraph)
                            .aria_label(words.clone())
                            .child(words),
                    )
                    .child(crate::scrollbars::bar(t, &self.text)),
            )
            .child(
                div()
                    .flex_none()
                    .pl(dp(20.))
                    .pr(dp(14.))
                    .py(dp(12.))
                    .border_t_1()
                    .border_color(t.border)
                    .child(crate::ui::dialog_buttons(
                        (can_edit && !send.delete).then(|| {
                            let label = t!("app-assistant-edit");
                            // Its words in line with the message's.
                            div()
                                .ml(dp(-14.))
                                .child(self.press(t, ButtonKind::Ghost, label, Did::Edit, cx))
                                .into_any_element()
                        }),
                        [
                            self.press(t, ButtonKind::Secondary, t!("app-cancel"), Did::Cancel, cx)
                                .into_any_element(),
                            if send.delete {
                                let label = t!("reading-delete");
                                self.press(t, ButtonKind::Secondary, label, Did::Send, cx)
                                    .text_color(t.rose)
                                    .into_any_element()
                            } else {
                                let label = t!("app-assistant-send");
                                self.press(t, ButtonKind::Primary, label, Did::Send, cx)
                                    .into_any_element()
                            },
                        ],
                    )),
            )
            .own_press()
            .into_any_element()
    }

    /// What a yes does, in the app's own words for it, to whose mail and in which account.
    fn choosing(
        &self,
        t: &Theme,
        asked: &AssistantChoice,
        cx: &mut Context<Self>,
    ) -> gpui::AnyElement {
        // Its button's word, the title where that says more, and a line under it.
        let same = |label: SharedString, says| (label.clone(), label, says);
        let (label, title, says) = match &asked.choice {
            Choice::Archive => same(t!("system-notification-archive"), None),
            Choice::Inbox => same(t!("list-move-to-inbox"), None),
            Choice::Snooze(until) => {
                let until = chrono::DateTime::from_timestamp_millis(*until)
                    .unwrap_or_default()
                    .with_timezone(&chrono::Local);
                let when = crate::when::soon(until, crate::when::now_local());
                same(t!("snooze-menu-confirm"), Some(when.into()))
            }
            Choice::Unsubscribe(site) => same(
                t!("reading-unsubscribe"),
                // Whole: how it ends says whose it is.
                Some(t!("reading-unsubscribe-asks", host = text::clean(site))),
            ),
            Choice::LetIn => (t!("screener-yes"), t!("screener-yes-tip"), None),
            Choice::Block => (t!("screener-no"), t!("screener-no-tip"), None),
        };
        let row = |id: &'static str, label: SharedString, says: Vec<String>| {
            let words = std::iter::once(label.to_string()).chain(says);
            labelled(t, label.clone())
                .id(id)
                .role(gpui::Role::Paragraph)
                .aria_label(spoken_join(words))
        };
        let value = || div().flex_1().min_w_0().flex().flex_col();
        let warning = asked
            .warning
            .as_ref()
            .filter(|_| asked.choice == Choice::LetIn);
        let strong = warning.is_some_and(|w| w.strong);
        let named = |(name, address): &(String, String)| {
            format!("{} {}", text::clean(name), text::clean(address))
                .trim()
                .to_string()
        };
        let emails: Vec<String> = asked.emails.iter().map(|e| text::clean(e)).collect();
        let more = asked.people.len().saturating_sub(MOST_NAMED);
        let people = asked.people.iter().take(MOST_NAMED).map(|(name, address)| {
            let named = !name.is_empty();
            div()
                .flex()
                .flex_wrap()
                .gap_x(dp(6.))
                .when(named, |d| {
                    d.child(div().max_w_full().child(text::clean(name)))
                })
                .child(
                    div()
                        .max_w_full()
                        .when(named, |d| d.text_color(t.text3))
                        .child(text::clean(address)),
                )
        });
        div()
            .id("choice-question")
            .role(gpui::Role::AlertDialog)
            .aria_label(title.clone())
            .w_full()
            .flex()
            .flex_col()
            .rounded(dp(14.))
            .overflow_hidden()
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .child(
                div()
                    .px(dp(20.))
                    .pt(dp(16.))
                    .pb(dp(14.))
                    .flex()
                    .flex_col()
                    .gap(dp(4.))
                    .child(
                        title_text(&title, 17., t.text)
                            .id("choice-title")
                            .role(gpui::Role::Heading)
                            .aria_label(title.clone()),
                    )
                    .children(says.map(|says: SharedString| {
                        div()
                            .id("choice-says")
                            .role(gpui::Role::Paragraph)
                            .aria_label(says.clone())
                            .text_color(t.text2)
                            .child(says)
                    })),
            )
            .children(warning.map(|warning| {
                let tone = if warning.strong { t.rose } else { t.amber };
                warned(t, warning.why.clone().into(), tone, 10)
                    .px(dp(20.))
                    .pb(dp(14.))
            }))
            .child(
                div()
                    .px(dp(20.))
                    .pb(dp(16.))
                    .flex()
                    .flex_col()
                    .gap(dp(4.))
                    .line_height(dp(20.))
                    .child(
                        row(
                            "choice-from",
                            t!("app-assistant-send-from"),
                            asked.people.iter().map(named).collect(),
                        )
                        .child(
                            value()
                                .children(people)
                                .when(more > 0, |d| d.child(format!("+{more}"))),
                        ),
                    )
                    .child(
                        row("choice-to", t!("app-assistant-send-to"), emails.clone())
                            .child(value().children(emails)),
                    ),
            )
            .child(
                div()
                    .px(dp(14.))
                    .py(dp(12.))
                    .border_t_1()
                    .border_color(t.border)
                    .child(crate::ui::dialog_buttons(
                        None,
                        [
                            self.press(t, ButtonKind::Secondary, t!("app-cancel"), Did::Cancel, cx)
                                .into_any_element(),
                            if asked.choice == Choice::Block {
                                self.press(t, ButtonKind::Secondary, label, Did::Send, cx)
                                    .text_color(t.rose)
                                    .into_any_element()
                            } else {
                                // Not what the window invites, over a strong warning.
                                let kind = if strong {
                                    ButtonKind::Secondary
                                } else {
                                    ButtonKind::Primary
                                };
                                self.press(t, kind, label, Did::Send, cx).into_any_element()
                            },
                        ],
                    )),
            )
            .own_press()
            .into_any_element()
    }

    /// `spoken`: the same without the seconds, which would be said at each one.
    fn pill(
        &self,
        t: &Theme,
        says: SharedString,
        spoken: SharedString,
        undo: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        div()
            .h(dp(PILL_HEIGHT))
            .flex()
            .items_center()
            .justify_between()
            .gap(dp(12.))
            .pl(dp(16.))
            .pr(dp(8.))
            .rounded(dp(14.))
            .bg(t.raised)
            .border_1()
            .border_color(t.border_strong)
            .child(
                div()
                    .id("send-status")
                    .role(gpui::Role::Status)
                    .aria_label(spoken)
                    .whitespace_nowrap()
                    .font_weight(FontWeight::MEDIUM)
                    .child(says),
            )
            .when(undo, |d| {
                let label = t!("keyboard-undo-send");
                d.child(self.press(t, ButtonKind::Secondary, label, Did::Undo, cx))
            })
    }
}

impl Render for SendWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::ui::apply_zoom(window);
        // The app's now, also when it changed while this was open.
        let t = Theme::of(crate::theme::shown_dark());
        let card = match &self.stage {
            Stage::Asking { send, can_edit } => {
                let (send, can_edit) = (send.clone(), *can_edit);
                self.question(&t, &send, can_edit, cx)
            }
            Stage::Choosing(asked) => {
                let asked = asked.clone();
                self.choosing(&t, &asked, cx)
            }
            Stage::Leaving(at, whole) => {
                let left = at.saturating_duration_since(Instant::now());
                // Never 0: it closes then.
                let says = in_seconds((left.as_secs_f32().ceil() as u64).max(1));
                let spoken = in_seconds(whole.as_secs());
                self.pill(&t, says, spoken, true, cx).into_any_element()
            }
            Stage::Unsent => {
                let says = t!("app-assistant-unsent");
                self.pill(&t, says.clone(), says, false, cx)
                    .into_any_element()
            }
        };
        div()
            .size_full()
            .p(dp(MENU_MARGIN))
            .id("send-window")
            // What has the keyboard needs a role to be in a screen reader's tree.
            .role(gpui::Role::Group)
            .track_focus(&self.focus)
            .capture_any_mouse_down(cx.listener(|this, _, _, _| {
                this.armed = true;
                this.had_keys = true;
            }))
            .on_key_down(cx.listener(|this, event, _, cx| this.key(event, cx)))
            .flex()
            .flex_col()
            .justify_center()
            .font_family(crate::theme::SANS)
            .text_size(dp(13.))
            .line_height(dp(18.))
            .text_color(t.text)
            .child(
                div()
                    .max_h_full()
                    .flex()
                    .flex_col()
                    .rounded(dp(14.))
                    .shadow(popup_shadows(&t))
                    .child(card),
            )
    }
}

/// The assistants' demo's message (`mcp::demo`), from a JSON file.
#[cfg(all(target_os = "macos", debug_assertions))]
pub(super) fn made_up(path: &std::ffi::OsStr) -> (serde_json::Value, nimbra_core::mail::Draft) {
    use nimbra_core::mail;
    let said: serde_json::Value = std::fs::read(path)
        .ok()
        .and_then(|said| serde_json::from_slice(&said).ok())
        .expect("the message, as JSON");
    let word = |key: &str| said[key].as_str().unwrap_or_default().to_string();
    let files = said["files"].as_array().cloned().unwrap_or_default();
    let draft = mail::Draft {
        id: "demo".into(),
        thread_id: String::new(),
        from: None,
        to: word("to"),
        cc: word("cc"),
        bcc: word("bcc"),
        attachments: files
            .iter()
            .filter_map(|name| name.as_str())
            .map(|name| mail::Attachment {
                message_id: String::new(),
                attachment_id: String::new(),
                name: name.into(),
                mime: String::new(),
                size: 0,
                rfc_message_id: None,
            })
            .collect(),
        subject: word("subject"),
        body: word("body"),
        quoted: None,
        html: None,
        reply: None,
        protection: Default::default(),
    };
    (said, draft)
}

/// The window alone, about a made-up message: the assistants' demo asks with it, and nothing
/// is ever sent. `NIMBRA_SEND_WINDOW` names the JSON file; what the user did is printed
/// ("send", "edit" or "cancel"), and the app ends.
#[cfg(all(target_os = "macos", debug_assertions))]
pub(crate) fn try_out(path: &std::ffi::OsStr, cx: &mut App) {
    crate::system::out_of_the_dock();
    let (said, draft) = made_up(path);
    let word = |key: &str| said[key].as_str().unwrap_or_default().to_string();
    let unknown = said["unknown"].as_array().cloned().unwrap_or_default();
    // Without an Undo delay to count down: a draft to delete, a question about mail.
    let delete = said["delete"] == true || said["stage"] == "choice";
    let (answer, _) = futures::channel::oneshot::channel();
    let (ended, _) = futures::channel::oneshot::channel();
    let send = Arc::new(AssistantSend {
        client: word("client"),
        account: String::new(),
        email: word("email"),
        was: crate::mcp::says(&draft),
        draft,
        edited: false,
        delete,
        unknown: unknown
            .iter()
            .filter_map(|address| address.as_str().map(String::from))
            .collect(),
        until: Instant::now() + crate::mcp::SEND_WAIT,
        answer: super::Answer::new(answer),
        ended: super::Answer::new(ended),
    });
    crate::theme::set_dark(super::system_events::system_is_dark(cx));
    let place = Place::at_pointer(cx);
    let shown: Rc<std::cell::Cell<Option<WindowHandle<SendWindow>>>> = Rc::default();
    let showing = shown.clone();
    let quit_in = |after: Duration, cx: &mut App| {
        cx.spawn(async move |cx| {
            cx.background_executor().timer(after).await;
            cx.update(|cx| cx.quit());
        })
        .detach();
    };
    let tell: Tell = Rc::new(move |did, _, cx| {
        if let Some(handle) = showing.take() {
            remove_popup(handle, cx);
        }
        match did {
            Did::Send if delete => {
                println!("send");
                quit_in(Duration::from_millis(300), cx);
            }
            Did::Send => {
                println!("send");
                let undone: Tell = {
                    let showing = showing.clone();
                    Rc::new(move |_, _, cx| {
                        if let Some(handle) = showing.take() {
                            remove_popup(handle, cx);
                        }
                        unsent(place, cx);
                    })
                };
                // As long as the user's own setting has it.
                let delay = crate::outbox::undo_delay(crate::settings::load().undo_send);
                showing.set(leaving(delay, place, undone, cx).ok());
                // Gone as the message goes.
                let showing = showing.clone();
                cx.spawn(async move |cx| {
                    cx.background_executor().timer(delay).await;
                    cx.update(|cx| {
                        if let Some(handle) = showing.take() {
                            remove_popup(handle, cx);
                        }
                    });
                })
                .detach();
                quit_in(delay + SAID, cx);
            }
            _ => {
                println!("{}", if did == Did::Edit { "edit" } else { "cancel" });
                quit_in(Duration::from_millis(300), cx);
            }
        }
        // Its end closes nothing else here: the demo reads the line, then waits no more.
        use std::io::Write as _;
        let _ = std::io::stdout().flush();
    });
    match said["stage"].as_str() {
        Some("choice") => {
            let words = |key: &str| -> Vec<String> {
                let list = said[key].as_array().cloned().unwrap_or_default();
                list.iter()
                    .filter_map(|w| w.as_str().map(String::from))
                    .collect()
            };
            let (answer, _) = futures::channel::oneshot::channel();
            let choice = Arc::new(AssistantChoice {
                choice: match word("choice").as_str() {
                    "archive" => Choice::Archive,
                    "inbox" => Choice::Inbox,
                    "snooze" => Choice::Snooze(said["until"].as_i64().unwrap_or_default()),
                    "accept" => Choice::LetIn,
                    "block" => Choice::Block,
                    _ => Choice::Unsubscribe(word("site")),
                },
                account: String::new(),
                emails: words("emails"),
                people: words("names").into_iter().zip(words("people")).collect(),
                warning: said["warning"]["why"].as_str().map(|why| {
                    crate::mcp::choices::ChoiceWarning {
                        strong: said["warning"]["strong"] == true,
                        why: why.into(),
                    }
                }),
                until: Instant::now() + crate::mcp::SEND_WAIT,
                answer: super::Answer::new(answer),
            });
            shown.set(ask_choice(choice, place, tell, cx).ok());
        }
        Some("leaving") => {
            leaving(Duration::from_secs(10), place, tell, cx).ok();
        }
        Some("unsent") => unsent(place, cx),
        _ => shown.set(ask(send, place, true, tell, cx).ok()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_a_message_goes_to_is_named_as_sending_reads_them() {
        let person = |name: &str, address: &str| (name.to_string(), address.to_string());
        assert_eq!(
            people("Léa <lea@x.test>, \"Ben\" <ben@x.test>; carl@x.test,"),
            [
                person("Léa", "lea@x.test"),
                person("Ben", "ben@x.test"),
                person("", "carl@x.test"),
            ]
        );
        // A name that looks like an address doesn't hide the real one, nor do characters
        // no one sees.
        assert_eq!(
            people("lea@x.test\u{202e} <eve@y.test>"),
            [person("lea@x.test", "eve@y.test")]
        );
    }
}
