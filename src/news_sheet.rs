//! The newsletter question over the main window (`crate::news` says when it asks by
//! itself): the address to send the news to, prefilled with the default account's and
//! picked from the accounts when there are several, then "You're on the list".

use super::*;
use crate::news::{self, Failure, NewsPrefs};

pub(super) struct NewsSheet {
    input: Entity<TextInput>,
    _enter: gpui::Subscription,
    state: NewsState,
    /// Opened by itself (not from Settings): says it won't ask again.
    by_itself: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NewsState {
    Ask,
    Sending,
    Invalid,
    Failed,
    Done,
}

impl Nimbra {
    /// Counts this launch and, when it is the one to ask on, asks a minute in: as soon as
    /// it can be shown, looking again every few seconds until then. Quit before that, and
    /// the next launch asks instead.
    pub(super) fn watch_news(&mut self, cx: &mut Context<Self>) {
        self.news_prefs = news::count_launch();
        if !self.news_prefs.due() {
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(news::WAIT).await;
            loop {
                match this.update(cx, |this, cx| this.ask_news_now(cx)) {
                    // Asked (or no longer to): done. The window is gone: the next launch.
                    Ok(true) | Err(_) => return,
                    Ok(false) => cx.background_executor().timer(news::RETRY).await,
                }
            }
        })
        .detach();
    }

    /// Asks now if it can be seen and answered: the window in front, an account to send
    /// it to, nothing else open over the window or being written. Whether it is done.
    fn ask_news_now(&mut self, cx: &mut Context<Self>) -> bool {
        if !self.news_prefs.due() {
            return true;
        }
        let in_front = cx
            .active_window()
            .is_some_and(|active| crate::main_window(cx).is_some_and(|main| active == main.into()));
        let busy = self.modal_open()
            || self.palette
            || self.finder_open
            || self.menu.is_some()
            || self.compose.is_some();
        if !in_front || busy || self.is_demo() || self.settings.accounts.is_empty() {
            return false;
        }
        self.open_news(true, cx);
        true
    }

    /// Opens the question; it counts as asked from this moment, whatever the answer.
    pub(super) fn open_news(&mut self, by_itself: bool, cx: &mut Context<Self>) {
        if !self.news_prefs.asked {
            self.news_prefs = NewsPrefs {
                asked: true,
                ..self.news_prefs
            };
            news::save(self.news_prefs);
        }
        if self.news.is_some() {
            return;
        }
        let t = self.theme();
        let input = cx.new(|cx| {
            let mut input = TextInput::new(cx, &t!("news-address-placeholder"), t.faint, t.violet);
            input.set_label(t!("news-address"));
            input
        });
        if let Some(email) = self.settings.default_email().map(str::to_string) {
            input.update(cx, |input, cx| input.set(email.clone(), email.len(), cx));
        }
        let enter = cx.subscribe(&input, |this, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Enter) {
                this.send_news(cx);
            }
        });
        self.pending_focus = Some(input.read(cx).focus_handle(cx));
        self.news = Some(NewsSheet {
            input,
            _enter: enter,
            state: NewsState::Ask,
            by_itself,
        });
        self.mail_views.hide();
        cx.notify();
    }

    pub(super) fn close_news(&mut self, cx: &mut Context<Self>) {
        self.news = None;
        self.pending_focus = Some(self.focus.clone());
        cx.notify();
    }

    /// Sends the address typed (or picked), off the main thread.
    fn send_news(&mut self, cx: &mut Context<Self>) {
        let Some(sheet) = self.news.as_mut() else {
            return;
        };
        if matches!(sheet.state, NewsState::Sending | NewsState::Done) {
            return;
        }
        let email = sheet.input.read(cx).text().trim().to_string();
        if !news::valid(&email) {
            sheet.state = NewsState::Invalid;
            cx.notify();
            return;
        }
        sheet.state = NewsState::Sending;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let sent = cx
                .background_executor()
                .spawn(async move { news::subscribe(&email) })
                .await;
            this.update(cx, |this, cx| {
                let focus = this.focus.clone();
                let Some(sheet) = this.news.as_mut() else {
                    return;
                };
                sheet.state = match sent {
                    Ok(()) => NewsState::Done,
                    Err(Failure::Refused) => NewsState::Invalid,
                    Err(Failure::Unreachable) => NewsState::Failed,
                };
                // Done: the field is gone, and Esc closes from the window.
                if sheet.state == NewsState::Done {
                    this.pending_focus = Some(focus);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Puts an account's address in the field.
    fn pick_news_address(&mut self, email: String, cx: &mut Context<Self>) {
        let Some(sheet) = self.news.as_mut() else {
            return;
        };
        if sheet.state == NewsState::Sending {
            return;
        }
        sheet.state = NewsState::Ask;
        let field = sheet.input.clone();
        field.update(cx, |input, cx| input.set(email.clone(), email.len(), cx));
        self.pending_focus = Some(field.read(cx).focus_handle(cx));
        cx.notify();
    }

    /// `viewport` is the window's size: a narrow window stacks the buttons full width and
    /// tightens the padding, a short one scrolls the sheet.
    pub(super) fn news_view(
        &self,
        t: &Theme,
        viewport: (f32, f32),
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let Some(sheet) = self.news.as_ref() else {
            return div().into_any_element();
        };
        let done = sheet.state == NewsState::Done;
        let sending = sheet.state == NewsState::Sending;
        let typed = sheet.input.read(cx).text();
        // As wide as the window allows, keeping a margin; under 400 points the buttons
        // stack, full width and without their keys, and the padding tightens.
        let (window_w, window_h) = viewport;
        let width = (window_w - 32.).clamp(220., 460.);
        let narrow = width < 400.;
        let pad = if narrow { 20. } else { 30. };
        let title = if done {
            t!("news-done-title")
        } else {
            t!("news-title")
        };
        let body_words = if done {
            t!("news-done-body")
        } else {
            t!("news-body")
        };
        let badge = div()
            .size(dp(44.))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .rounded(dp(12.))
            .bg(crate::ui::brand_fill())
            .shadow(vec![shadow(c(0x8b7cff, 0.4), 8., 22., -6.)])
            .child(icon(if done { "done" } else { "news" }, 20., gpui::white()));
        let heading = div()
            .flex()
            .flex_col()
            .gap(dp(8.))
            .child(overline(
                crate::i18n::upper(&if done {
                    t!("news-done-overline")
                } else {
                    t!("news-overline")
                }),
                t.text3,
            ))
            .child(
                title_text(&title, if narrow { 20. } else { 22. }, t.text)
                    .id("news-title")
                    .role(gpui::Role::Heading)
                    .aria_level(1)
                    .aria_label(title.clone()),
            );
        let body = div()
            .id("news-body")
            .role(gpui::Role::Paragraph)
            .aria_label(body_words.clone())
            .text_size(dp(14.))
            .line_height(dp(22.))
            .text_color(t.text2)
            .child(body_words.clone());
        let promises = (!done).then(|| {
            div()
                .id("news-promises")
                .role(gpui::Role::List)
                .flex()
                .flex_col()
                .gap(dp(8.))
                .children(
                    [
                        t!("news-promise-rare"),
                        t!("news-promise-private"),
                        t!("news-promise-leave"),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(n, promise)| {
                        // A long one wraps beside its check, which stays on its first line.
                        div()
                            .id(("news-promise", n))
                            .role(gpui::Role::ListItem)
                            .aria_label(promise.clone())
                            .aria_position_in_set(n + 1)
                            .aria_size_of_set(3)
                            .flex()
                            .items_start()
                            .gap(dp(10.))
                            .child(
                                div()
                                    .flex_none()
                                    .pt(dp(2.))
                                    .child(icon("done", 15., t.mint)),
                            )
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .text_size(dp(13.))
                                    .line_height(dp(19.))
                                    .text_color(t.text)
                                    .child(promise),
                            )
                    }),
                )
        });
        // The accounts to pick the address from, when there are several.
        let pills = (!done && self.settings.accounts.len() > 1).then(|| {
            div().flex().flex_wrap().gap(dp(6.)).children(
                self.settings
                    .accounts
                    .iter()
                    .enumerate()
                    .map(|(n, account)| {
                        let email = account.email.clone();
                        account_pill(
                            t,
                            ("news-account", n),
                            typed.trim().eq_ignore_ascii_case(&email),
                            account_face(
                                &crate::data::account_initials(account),
                                &email,
                                self.photos.get(&account.id),
                                18.,
                            ),
                            short(&email, 32),
                        )
                        .role(gpui::Role::Button)
                        .aria_label(email.clone())
                        .aria_selected(typed.trim().eq_ignore_ascii_case(&email))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.pick_news_address(email.clone(), cx)
                        }))
                    }),
            )
        });
        let problem = match sheet.state {
            NewsState::Invalid => Some(t!("news-invalid")),
            NewsState::Failed => Some(t!("news-failed")),
            _ => None,
        };
        let address = (!done).then(|| {
            div()
                .flex()
                .flex_col()
                .gap(dp(8.))
                .child(meta(t!("news-address"), t.text3))
                .children(pills)
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .gap(dp(10.))
                        .px(dp(12.))
                        .py(dp(8.))
                        .rounded(dp(10.))
                        .bg(t.hover)
                        .border_1()
                        .border_color(if problem.is_some() { t.rose } else { t.border })
                        .text_size(dp(14.))
                        .child(div().flex_none().child(icon("mail", 15., t.text3)))
                        .child(div().flex_1().min_w_0().child(sheet.input.clone())),
                )
                .children(problem.map(|problem| {
                    meta(problem.clone(), t.error)
                        .id("news-problem")
                        .role(gpui::Role::Alert)
                        .aria_live(gpui::Live::Assertive)
                        .aria_label(problem)
                }))
        });
        // The keys beside the buttons, when there is room for them.
        let key = |k: &'static str| (!narrow).then_some(k);
        let primary = crate::ui::glow(
            button(
                t,
                ButtonKind::Primary,
                &match sheet.state {
                    NewsState::Done => t!("news-done"),
                    NewsState::Sending => t!("news-sending"),
                    _ => t!("news-yes"),
                },
                key(if done { "esc" } else { "↵" }),
            )
            .id("news-yes")
            .a11y_button(match sheet.state {
                NewsState::Done => t!("news-done"),
                NewsState::Sending => t!("news-sending"),
                _ => t!("news-yes"),
            })
            .press_soft()
            .when(narrow, |b| b.w_full().justify_center())
            .when(sending, |b| b.opacity(0.6))
            .on_click(cx.listener(move |this, _, _, cx| {
                if done {
                    this.close_news(cx);
                } else {
                    this.send_news(cx);
                }
            })),
            "news-yes",
            !sending,
        )
        .into_any_element();
        let no = (!done).then(|| {
            button(t, ButtonKind::Ghost, &t!("news-no"), key("esc"))
                .id("news-no")
                .a11y_button(t!("news-no"))
                .press_soft()
                .when(narrow, |b| b.w_full().justify_center())
                .on_click(cx.listener(|this, _, _, cx| this.close_news(cx)))
                .into_any_element()
        });
        let buttons = if narrow {
            // Stacked, the answer first.
            div()
                .flex()
                .flex_col()
                .gap(dp(8.))
                .pt(dp(4.))
                .child(primary)
                .children(no)
        } else {
            crate::ui::dialog_buttons(None, no.into_iter().chain([primary])).pt(dp(4.))
        };
        let once = (sheet.by_itself && !done).then(|| {
            meta(t!("news-once"), t.text3)
                .id("news-once")
                .role(gpui::Role::Paragraph)
                .aria_label(t!("news-once"))
        });
        div()
            .id("news-scrim")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(t.scrim)
            .occlude()
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| this.close_news(cx)),
            )
            .child(
                div()
                    .id("news")
                    .role(gpui::Role::Dialog)
                    .aria_label(title)
                    .aria_description(if done {
                        t!("news-done-overline")
                    } else {
                        t!("news-overline")
                    })
                    .w(dp(width))
                    // A short window: as tall as it allows, scrolled.
                    .max_h(dp((window_h - 32.).max(160.)))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .gap(dp(18.))
                    .px(dp(pad))
                    .pt(dp(pad))
                    .pb(dp(pad - 6.))
                    .rounded(dp(18.))
                    .bg(t.raised)
                    .border_1()
                    .border_color(t.border_strong)
                    .shadow(vec![shadow(
                        c(0x000000, if t.dark { 0.6 } else { 0.2 }),
                        30.,
                        80.,
                        -10.,
                    )])
                    .own_press()
                    .child(badge)
                    .child(heading)
                    .child(body)
                    .children(promises)
                    .children(address)
                    .child(buttons)
                    .children(once),
            )
            .into_any_element()
    }
}
