//! Settings › Assistants: whether assistants (Claude, Cursor… through MCP, `crate::mcp`)
//! may use Nimbra, what each account allows them, connecting them, the assistants the user
//! answered for, and what they did lately.

use super::*;
use crate::a11y::{live_of, spoken_join, spoken_lines, spoken_sentences};
use crate::mcp::access::{self, Access, Entry, Level, Outcome};
use crate::mcp::connect::{self, App as ConnectApp};
use crate::mcp::local::Files;
use gpui::Role;

/// A row with no control (an empty list, what an action said, an activity entry), read by
/// a screen reader as text: `label`, with `description` after it. `role` is `Label`, or
/// `Status` for words that change as something happens.
fn spoken_row(
    id: impl Into<gpui::ElementId>,
    role: Role,
    label: impl Into<SharedString>,
    description: impl Into<SharedString>,
    row: AnyElement,
) -> AnyElement {
    let description: SharedString = description.into();
    div()
        .id(id)
        .role(role)
        .when_some(live_of(role), |d, live| d.aria_live(live))
        .aria_label(label)
        .when(!description.is_empty(), |d| d.aria_description(description))
        .child(row)
        .into_any_element()
}

/// The levels in the order the choice shows them.
const LEVELS: [Level; 5] = [
    Level::Off,
    Level::Read,
    Level::Triage,
    Level::Drafts,
    Level::Send,
];

/// The choice's ids, one per account (ids are static).
const LEVEL_IDS: [&str; 16] = [
    "mcp-level-0",
    "mcp-level-1",
    "mcp-level-2",
    "mcp-level-3",
    "mcp-level-4",
    "mcp-level-5",
    "mcp-level-6",
    "mcp-level-7",
    "mcp-level-8",
    "mcp-level-9",
    "mcp-level-10",
    "mcp-level-11",
    "mcp-level-12",
    "mcp-level-13",
    "mcp-level-14",
    "mcp-level-15",
];

/// The latest activity on the section itself; the rest is on its page.
const LATEST_ENTRIES: usize = 3;
/// The most the activity page shows (the log keeps more).
const SHOWN_ENTRIES: usize = 200;

/// What the tab shows, read off the main thread when it opens.
pub(super) struct Assistants {
    on: bool,
    access: Access,
    log: Vec<Entry>,
    connected: Vec<(ConnectApp, bool, bool)>,
    /// What the last action said (a copied command, a file that couldn't be changed).
    said: Option<SharedString>,
}

impl SettingsWindow {
    pub(super) fn assistants(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let Some(state) = &self.assistants else {
            self.load_assistants(cx);
            return vec![group(
                t,
                None,
                vec![spoken_row(
                    "mcp-loading",
                    Role::Status,
                    t!("settings-assistants-loading"),
                    "",
                    row(t, &t!("settings-assistants-loading"), "", div()),
                )],
            )];
        };
        if self.activity_page {
            return self.activity_page(t, cx);
        }
        let on = state.on;
        let mut out = vec![group(
            t,
            None,
            vec![row(
                t,
                &setting!(
                    Assistants,
                    "mcp-on",
                    "settings-assistants-on",
                    "settings-assistants-on-detail",
                    keywords = ["assistant", "mcp"]
                )
                .label(),
                &t!("settings-assistants-on-detail"),
                switch(t, "mcp-on", on)
                    .aria_label(t!("settings-assistants-on"))
                    .aria_description(t!("settings-assistants-on-detail"))
                    .stop(self.stops.get("mcp-on", cx).round(10.5), t)
                    .on_click(cx.listener(|this, _, _, cx| this.turn_assistants(cx))),
            )],
        )];
        if let Some(said) = &state.said {
            out.push(group(
                t,
                None,
                vec![spoken_row(
                    "mcp-said",
                    Role::Status,
                    said.clone(),
                    "",
                    row(t, said, "", div()),
                )],
            ));
        }
        if !on {
            out.push(self.assistant_facts(t));
            return out;
        }
        // Connecting comes first: nothing else matters until an assistant can reach Nimbra.
        out.push(self.connect_group(t, cx));
        // Each account's level.
        let accounts: Vec<(String, String)> = self
            .owner
            .read(cx)
            .settings
            .accounts
            .iter()
            .map(|a| (a.id.clone(), a.email.clone()))
            .collect();
        let labels = [
            t!("settings-assistants-off"),
            t!("settings-assistants-read"),
            t!("settings-assistants-triage"),
            t!("settings-assistants-drafts"),
            t!("settings-assistants-send"),
        ];
        let options: Vec<&str> = labels.iter().map(|l| l.as_ref()).collect();
        let mut rows = Vec::new();
        for (index, (id, email)) in accounts.into_iter().enumerate().take(LEVEL_IDS.len()) {
            let level = state.access.level(&id);
            let selected = LEVELS.iter().position(|l| *l == level).unwrap_or(0);
            let choice = self.choice_with(
                t,
                LEVEL_IDS[index],
                "",
                &options,
                selected,
                cx,
                move |this, i, cx| this.set_level(id.clone(), LEVELS[i], cx),
            );
            // Named for a screen reader by its account: the choice has the row's width.
            let detail = level_detail(level);
            let choice = div()
                .id(("mcp-level-group", index))
                .role(Role::Group)
                .aria_label(email.clone())
                .aria_description(detail.clone())
                .child(choice);
            rows.push(stacked_row(t, &email, &detail, choice));
        }
        let title = setting!(
            Assistants,
            "mcp-accounts",
            "settings-assistants-accounts",
            keywords = ["permissions", "access", "send", "drafts", "read", "triage"],
            target_id = |_| "mcp-on".into()
        )
        .label();
        out.push(group(t, Some(&title), rows));
        out.push(self.files_group(t, cx));
        if let Some(clients) = self.clients_group(t, cx) {
            out.push(clients);
        }
        out.push(self.activity_group(t, cx));
        out.push(self.assistant_facts(t));
        out
    }

    fn load_assistants(&mut self, cx: &mut Context<Self>) {
        if self.assistants_loading {
            return;
        }
        self.assistants_loading = true;
        // The screenshot state: sample answers, nothing read.
        let screen = std::env::var("NIMBRA_SCREEN").unwrap_or_default();
        if matches!(
            screen.as_str(),
            "settings-assistants" | "settings-assistants-files"
        ) {
            let accounts: Vec<String> = self
                .owner
                .read(cx)
                .settings
                .accounts
                .iter()
                .map(|a| a.id.clone())
                .collect();
            self.assistants = Some(sample(&accounts, screen == "settings-assistants-files"));
            return;
        }
        cx.spawn(async move |this, cx| {
            let loaded = cx
                .background_executor()
                .spawn(async move { read_assistants() })
                .await;
            this.update(cx, |this, cx| {
                this.assistants_loading = false;
                this.assistants = Some(loaded);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    /// Reads it all again (after a change, or when assistants did something).
    fn reload_assistants(&mut self, said: Option<SharedString>, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let mut loaded = cx
                .background_executor()
                .spawn(async move { read_assistants() })
                .await;
            loaded.said = said;
            this.update(cx, |this, cx| {
                this.assistants = Some(loaded);
                cx.notify();
            })
            .ok();
        })
        .detach();
    }

    fn turn_assistants(&mut self, cx: &mut Context<Self>) {
        let Some(state) = &mut self.assistants else {
            return;
        };
        let on = !state.on;
        state.on = on;
        cx.notify();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    access::set_turned_on(on)?;
                    if on {
                        crate::mcp::start();
                    } else {
                        crate::mcp::stop();
                    }
                    anyhow::Ok(())
                })
                .await;
            this.update(cx, |this, cx| {
                let said = result.err().map(|e| SharedString::from(format!("{e:#}")));
                this.reload_assistants(said, cx);
            })
            .ok();
        })
        .detach();
    }

    fn set_level(&mut self, account: String, level: Level, cx: &mut Context<Self>) {
        if let Some(state) = &mut self.assistants {
            state.access.levels.insert(account.clone(), level);
            cx.notify();
        }
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    access::change(|a| {
                        if level == Level::Off {
                            a.levels.remove(&account);
                        } else {
                            a.levels.insert(account, level);
                        }
                    })
                })
                .await;
            this.update(cx, |this, cx| {
                let said = result.err().map(|e| SharedString::from(format!("{e:#}")));
                this.reload_assistants(said, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Files on this computer: none (the default), one folder chosen in the system's folder
    /// picker, or any file, with a warning under it.
    fn files_group(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let files = self
            .assistants
            .as_ref()
            .map(|s| s.access.files.clone())
            .unwrap_or_default();
        // The folder chosen by its name (picking it again changes it), else the way to pick one.
        let folder = match &files {
            Files::Folder(folder) => short(&crate::saving::folder_name(folder), 18).to_string(),
            _ => t!("settings-assistants-files-folder").to_string(),
        };
        let (none, any) = (
            t!("settings-assistants-files-none"),
            t!("settings-assistants-files-any"),
        );
        let detail = match &files {
            Files::Off => t!("settings-assistants-files-none-detail").to_string(),
            Files::Folder(folder) => t!(
                "settings-assistants-files-folder-detail",
                folder = folder.display().to_string()
            )
            .to_string(),
            Files::Any => t!("settings-assistants-files-any-detail").to_string(),
        };
        let label = t!("settings-assistants-files-label");
        let line = row(
            t,
            &label,
            &detail,
            self.choice_with(
                t,
                "mcp-files",
                &label,
                &[none.as_ref(), folder.as_str(), any.as_ref()],
                match files {
                    Files::Off => 0,
                    Files::Folder(_) => 1,
                    Files::Any => 2,
                },
                cx,
                |this, i, cx| this.pick_files(i, cx),
            ),
        );
        // Any file: what it lets an email ask for, across the row, under it.
        let line = if files == Files::Any {
            div()
                .flex()
                .flex_col()
                .child(line)
                .child(div().px(dp(16.)).pb(dp(12.)).child(crate::ui::callout(
                    t,
                    t.amber,
                    t!("settings-assistants-files-any-warning"),
                    None,
                )))
                .into_any_element()
        } else {
            line
        };
        let title = setting!(
            Assistants,
            "mcp-files",
            "settings-assistants-files",
            keywords = ["attach", "drafts", "folder", "attachments"],
            target_id = |_| "mcp-on".into()
        )
        .label();
        group(t, Some(&title), vec![line])
    }

    /// Files on this computer: none (0), a folder picked in the system's folder picker (1;
    /// cancelling keeps what was there), or any file (2).
    fn pick_files(&mut self, i: usize, cx: &mut Context<Self>) {
        match i {
            0 => self.set_files(Files::Off, cx),
            2 => self.set_files(Files::Any, cx),
            _ => {
                let picked = cx.prompt_for_paths(gpui::PathPromptOptions {
                    files: false,
                    directories: true,
                    multiple: false,
                    prompt: Some(t!("settings-assistants-files-choose")),
                });
                cx.spawn(async move |this, cx| {
                    let mut folders = match crate::picker::answer(picked.await) {
                        Ok(Some(folders)) => folders,
                        Ok(None) => return,
                        Err(said) => {
                            this.update(cx, |this, cx| this.reload_assistants(Some(said), cx))
                                .ok();
                            return;
                        }
                    };
                    let Some(folder) = folders.pop().filter(|f| f.is_dir()) else {
                        return;
                    };
                    this.update(cx, |this, cx| this.set_files(Files::Folder(folder), cx))
                        .ok();
                })
                .detach();
            }
        }
    }

    fn set_files(&mut self, files: Files, cx: &mut Context<Self>) {
        if let Some(state) = &mut self.assistants {
            state.access.files = files.clone();
            cx.notify();
        }
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { access::change(|a| a.files = files) })
                .await;
            this.update(cx, |this, cx| {
                let said = result.err().map(|e| SharedString::from(format!("{e:#}")));
                this.reload_assistants(said, cx);
            })
            .ok();
        })
        .detach();
    }

    /// Connect an assistant: Claude Code by its command, Claude Desktop and Cursor by
    /// adding Nimbra to their settings, any other by the helper's command.
    fn connect_group(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        // Who is using Nimbra right now, each by its own name, wrapping on a narrow window.
        let mut now: Vec<String> = self
            .owner
            .read(cx)
            .assistants_connected
            .iter()
            .map(|client| crate::app::assistant_name(client))
            .collect();
        now.sort();
        now.dedup();
        let mut rows = Vec::new();
        if !now.is_empty() {
            let names = now.join(", ");
            rows.push(
                div()
                    // "Using Nimbra now", the assistants' names after it.
                    .id("mcp-live")
                    .role(Role::Status)
                    .aria_live(gpui::Live::Polite)
                    .aria_label(t!("settings-assistants-live"))
                    .aria_description(names)
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(dp(8.))
                    .px(dp(16.))
                    .py(dp(12.))
                    .child(
                        div()
                            .mr(dp(4.))
                            .font_weight(FontWeight::MEDIUM)
                            .child(t!("settings-assistants-live")),
                    )
                    .children(now.into_iter().map(|name| {
                        div()
                            .flex()
                            .items_center()
                            .gap(dp(6.))
                            .px(dp(10.))
                            .py(dp(3.))
                            .rounded_full()
                            .bg(t.surface)
                            .border_1()
                            .border_color(t.border)
                            .child(div().size(dp(6.)).rounded_full().bg(t.mint))
                            .child(meta(name, t.text))
                    }))
                    .into_any_element(),
            );
        }
        rows.push(command_row(
            t,
            "Claude Code",
            &t!("settings-assistants-claude-code"),
            connect::claude_code(),
            "mcp-copy-claude-code",
            self.just_copied("mcp-copy-claude-code"),
            cx.listener(|this, _, _, cx| {
                if let Some(command) = connect::claude_code() {
                    this.copy_text("mcp-copy-claude-code", command, cx);
                    let said = t!("settings-assistants-copied");
                    this.reload_assistants(Some(said), cx);
                }
            }),
        ));
        let connected = self
            .assistants
            .as_ref()
            .map(|s| s.connected.clone())
            .unwrap_or_default();
        for (app, present, on) in connected {
            let (name, id) = match app {
                ConnectApp::ClaudeDesktop => ("Claude Desktop", "mcp-connect-claude"),
                ConnectApp::Cursor => ("Cursor", "mcp-connect-cursor"),
            };
            let (status, tone) = if on {
                (t!("settings-assistants-status-connected"), t.mint)
            } else if present {
                (t!("settings-assistants-status-ready"), t.text3)
            } else {
                (t!("settings-assistants-status-missing"), t.text3)
            };
            let label = div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(dp(8.))
                .gap_y(dp(2.))
                .child(div().font_weight(FontWeight::MEDIUM).child(name))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(dp(5.))
                        // Filled when connected, a ring otherwise: Mono draws both in grey.
                        .child(
                            div()
                                .size(dp(7.))
                                .rounded_full()
                                .when(on, |d| d.bg(tone))
                                .when(!on, |d| d.border_1().border_color(tone)),
                        )
                        .child(meta(status.clone(), if on { tone } else { t.text3 })),
                )
                .into_any_element();
            let detail = if on {
                t!("settings-assistants-connected", name = name)
            } else if present {
                t!("settings-assistants-not-connected", name = name)
            } else {
                t!("settings-assistants-not-installed", name = name)
            };
            let control = if on {
                button(
                    t,
                    ButtonKind::Secondary,
                    &t!("settings-assistants-disconnect"),
                    None,
                )
            } else {
                button(
                    t,
                    ButtonKind::Primary,
                    &t!("settings-assistants-connect"),
                    None,
                )
            }
            .id(id)
            // Connect or Disconnect, the app and its state in the description.
            .role(Role::Button)
            .aria_label(if on {
                t!("settings-assistants-disconnect")
            } else {
                t!("settings-assistants-connect")
            })
            .when(speaking(), |d| {
                d.aria_description(spoken_sentences([
                    spoken_join([name, status.as_ref()]).as_str(),
                    detail.as_ref(),
                ]))
            })
            .press_soft()
            .on_click(cx.listener(move |this, _, _, cx| this.connect_app(app, !on, cx)));
            rows.push(row_with(t, label, &detail, control));
        }
        rows.push(command_row(
            t,
            &t!("settings-assistants-other"),
            &t!("settings-assistants-other-detail"),
            connect::command_line(),
            "mcp-copy-command",
            self.just_copied("mcp-copy-command"),
            cx.listener(|this, _, _, cx| {
                if let Some(command) = connect::command_line() {
                    this.copy_text("mcp-copy-command", command, cx);
                    let said = t!("settings-assistants-copied");
                    this.reload_assistants(Some(said), cx);
                }
            }),
        ));
        let title = setting!(
            Assistants,
            "mcp-connect-title",
            "settings-assistants-connect-title",
            keywords = ["mcp", "connection", "claude", "cursor"],
            target_id = |_| "mcp-on".into()
        )
        .label();
        group(t, Some(&title), rows)
    }

    fn connect_app(&mut self, app: ConnectApp, connect: bool, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move {
                    if connect {
                        app.connect()
                    } else {
                        app.disconnect()
                    }
                })
                .await;
            this.update(cx, |this, cx| {
                let said = match result {
                    Ok(()) if connect => t!("settings-assistants-restart-app"),
                    Ok(()) => t!("settings-assistants-removed"),
                    Err(why) => why.into(),
                };
                this.reload_assistants(Some(said), cx);
            })
            .ok();
        })
        .detach();
    }

    /// The assistants the user allowed or refused, each to be forgotten (asked again).
    fn clients_group(&self, t: &Theme, cx: &mut Context<Self>) -> Option<AnyElement> {
        let state = self.assistants.as_ref()?;
        if state.access.clients.is_empty() {
            return None;
        }
        let rows = state
            .access
            .clients
            .iter()
            .enumerate()
            .map(|(i, client)| {
                let name = crate::app::assistant_name(&client.name);
                let detail = if client.allowed {
                    t!("settings-assistants-allowed")
                } else {
                    t!("settings-assistants-refused")
                };
                let client = client.clone();
                row(
                    t,
                    &name,
                    &detail,
                    button(
                        t,
                        ButtonKind::Secondary,
                        &t!("settings-assistants-forget"),
                        None,
                    )
                    .id(("mcp-forget", i))
                    .role(Role::Button)
                    .aria_label(t!("settings-assistants-forget"))
                    .when(speaking(), |d| {
                        d.aria_description(spoken_join([name.as_ref(), detail.as_ref()]))
                    })
                    .stop(self.stops.get(("mcp-forget", i), cx), t)
                    .press_soft()
                    .on_click(cx.listener(move |_, _, _, cx| {
                        let client = client.clone();
                        cx.spawn(async move |this, cx| {
                            let result = cx
                                .background_executor()
                                .spawn(async move { access::change(|a| a.forget_client(&client)) })
                                .await;
                            this.update(cx, |this, cx| {
                                let said =
                                    result.err().map(|e| SharedString::from(format!("{e:#}")));
                                this.reload_assistants(said, cx);
                            })
                            .ok();
                        })
                        .detach();
                    })),
                )
            })
            .collect();
        let title = setting!(
            Assistants,
            "mcp-clients",
            "settings-assistants-clients",
            keywords = ["permissions", "forget", "revoke"],
            target_id = |_| "mcp-on".into()
        )
        .label();
        Some(group(t, Some(&title), rows))
    }

    /// What assistants did lately, newest first.
    /// The latest few things assistants did, and a row to the page with all of them.
    fn activity_group(&self, t: &Theme, cx: &mut Context<Self>) -> AnyElement {
        let log: &[Entry] = self.assistants.as_ref().map_or(&[], |s| &s.log);
        let title = setting!(
            Assistants,
            "mcp-activity",
            "settings-assistants-activity",
            keywords = ["history", "audit", "clear"],
            target_id = |_| "mcp-on".into()
        )
        .label();
        if log.is_empty() {
            return group(
                t,
                Some(&title),
                vec![spoken_row(
                    "mcp-no-activity",
                    Role::Label,
                    t!("settings-assistants-no-activity"),
                    "",
                    row(t, &t!("settings-assistants-no-activity"), "", div()),
                )],
            );
        }
        let hover = t.hover;
        let mut rows: Vec<AnyElement> = log
            .iter()
            .rev()
            .take(LATEST_ENTRIES)
            .map(|entry| activity_row(t, entry, false))
            .collect();
        rows.push(
            div()
                .id("mcp-activity-all")
                // A button to the page with all of it, how many as its value.
                .role(Role::Button)
                .aria_label(t!("settings-assistants-activity-all"))
                .aria_value(log.len().to_string())
                .stop(self.stops.get("mcp-activity-all", cx), t)
                .cursor_pointer()
                .hover(move |s| s.bg(hover))
                .child(row(
                    t,
                    &t!("settings-assistants-activity-all"),
                    "",
                    div()
                        .flex()
                        .items_center()
                        .gap(dp(6.))
                        .text_color(t.text3)
                        .child(log.len().to_string())
                        .child(icon("next", 14., t.text3)),
                ))
                .on_click(cx.listener(|this, _, _, cx| {
                    this.activity_page = true;
                    cx.notify();
                }))
                .into_any_element(),
        );
        group(t, Some(&title), rows)
    }

    /// Everything assistants did, newest first, with what each touched; and Clear.
    fn activity_page(&mut self, t: &Theme, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let log: Vec<Entry> = self.assistants.as_ref().map_or_else(Vec::new, |s| {
            s.log.iter().rev().take(SHOWN_ENTRIES).cloned().collect()
        });
        let armed = self.is_armed("mcp-clear");
        let clear = row(
            t,
            &t!("settings-assistants-clear"),
            &t!("settings-assistants-clear-detail"),
            button(
                t,
                ButtonKind::Secondary,
                &if armed {
                    t!("settings-assistants-clear-armed")
                } else {
                    t!("settings-assistants-clear-button")
                },
                None,
            )
            .id("mcp-clear")
            .role(Role::Button)
            .aria_label(if armed {
                t!("settings-assistants-clear-armed")
            } else {
                t!("settings-assistants-clear-button")
            })
            .aria_description(t!("settings-assistants-clear-detail"))
            .stop(self.stops.get("mcp-clear", cx), t)
            .press_soft()
            .when(armed, |d| d.text_color(t.rose))
            .aria_disabled(log.is_empty())
            .when(log.is_empty(), |d| d.opacity(0.4).cursor_default())
            .on_click(cx.listener(move |this, _, _, cx| {
                if this.assistants.as_ref().is_none_or(|s| s.log.is_empty()) {
                    return;
                }
                if this.arm("mcp-clear", cx) {
                    this.clear_activity(cx);
                }
            })),
        );
        let mut out = vec![group(t, None, vec![clear])];
        out.push(if log.is_empty() {
            group(
                t,
                None,
                vec![spoken_row(
                    "mcp-no-activity",
                    Role::Label,
                    t!("settings-assistants-no-activity"),
                    "",
                    row(t, &t!("settings-assistants-no-activity"), "", div()),
                )],
            )
        } else {
            group(
                t,
                None,
                log.iter()
                    .map(|entry| activity_row(t, entry, true))
                    .collect(),
            )
        });
        out
    }

    fn clear_activity(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { access::clear_log() })
                .await;
            this.update(cx, |this, cx| {
                let said = result.err().map(|e| SharedString::from(format!("{e:#}")));
                this.reload_assistants(said, cx);
            })
            .ok();
        })
        .detach();
    }

    /// What assistants can and can't do, plainly.
    fn assistant_facts(&self, t: &Theme) -> AnyElement {
        // As Privacy & Security draws its facts: an accent icon, a heading, then the fact.
        let fact = |name: &'static str, title: SharedString, text: SharedString| {
            div()
                .id(format!("mcp-fact-{name}"))
                .role(Role::Label)
                .aria_label(title.clone())
                .aria_description(text.clone())
                .flex()
                .gap(dp(12.))
                .px(dp(16.))
                .py(dp(12.))
                // Level with the title's 18pt line.
                .child(div().pt(dp(1.)).child(icon(name, 16., t.violet)))
                .child(
                    div()
                        .flex_1()
                        .min_w(dp(0.))
                        .flex()
                        .flex_col()
                        .gap(dp(2.))
                        .child(div().font_weight(FontWeight::MEDIUM).child(title))
                        .child(meta(text, t.text3)),
                )
                .into_any_element()
        };
        let title = t!("settings-assistants-facts");
        group(
            t,
            Some(&title),
            vec![
                fact(
                    "lock",
                    t!("settings-assistants-fact-provider-title"),
                    t!("settings-assistants-fact-provider"),
                ),
                fact(
                    "send",
                    t!("settings-assistants-fact-send-title"),
                    t!("settings-assistants-fact-send"),
                ),
                fact(
                    "ban",
                    t!("settings-assistants-fact-never-title"),
                    t!("settings-assistants-fact-asks"),
                ),
                fact(
                    "alert",
                    t!("settings-assistants-fact-injection-title"),
                    t!("settings-assistants-fact-injection"),
                ),
            ],
        )
    }
}

fn level_detail(level: Level) -> String {
    match level {
        Level::Off => t!("settings-assistants-off-detail"),
        Level::Read => t!("settings-assistants-read-detail"),
        Level::Triage => t!("settings-assistants-triage-detail"),
        Level::Drafts => t!("settings-assistants-drafts-detail"),
        Level::Send => t!("settings-assistants-send-detail"),
    }
    .to_string()
}

/// Blocking: the switch, the store (the keychain may ask), the apps' settings files.
/// A row for an assistant set up with a command: its name and what to do, then the command
/// itself on one line in a well, with the button that copies it.
fn command_row(
    t: &Theme,
    label: &str,
    detail: &str,
    command: Option<String>,
    id: &'static str,
    copied: bool,
    copy: impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let command = command.unwrap_or_default();
    div()
        // A group named by the assistant, what to do as its description; the command and
        // Copy inside it.
        .id((id, 0usize))
        .role(Role::Group)
        .aria_label(label.to_string())
        .aria_description(detail.to_string())
        .flex()
        .flex_col()
        .gap(dp(10.))
        .px(dp(16.))
        .py(dp(12.))
        .child(
            div()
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
        .child(
            div()
                .flex()
                .items_center()
                .gap(dp(10.))
                .pl(dp(12.))
                .pr(dp(4.))
                .py(dp(4.))
                .rounded(dp(10.))
                .bg(t.surface)
                .border_1()
                .border_color(t.border)
                .child(
                    div()
                        .flex_1()
                        .min_w(dp(0.))
                        .truncate()
                        .font_family(crate::theme::MONO)
                        // Geist Mono's ligatures join " --" and lose the space before it.
                        .font_features(gpui::FontFeatures(std::sync::Arc::new(
                            ["calt", "liga", "clig", "dlig"]
                                .map(|tag| (tag.to_string(), 0))
                                .to_vec(),
                        )))
                        .text_size(dp(12.))
                        .text_color(t.text2)
                        .id((id, 1usize))
                        .role(Role::Label)
                        .aria_label(command.clone())
                        .child(command),
                )
                .child(
                    copied_mark(
                        button(
                            t,
                            ButtonKind::Secondary,
                            &t!("settings-assistants-copy"),
                            None,
                        ),
                        copied,
                        t,
                    )
                    .id(id)
                    .role(Role::Button)
                    .aria_label(if copied {
                        t!("reading-copied")
                    } else {
                        t!("settings-assistants-copy")
                    })
                    .aria_description(label.to_string())
                    .press_soft()
                    .on_click(copy),
                ),
        )
        .into_any_element()
}

/// One thing an assistant did, in words: who did what, then the account and when; how it
/// ended on the right when it didn't go through. `full`: with what it touched (the
/// activity page).
fn activity_row(t: &Theme, entry: &Entry, full: bool) -> AnyElement {
    let name = crate::app::assistant_name(&entry.client);
    let what = did(&name, &entry.tool);
    let when = crate::when::millis(entry.at_ms, crate::when::LONG);
    let mut detail = if entry.account.is_empty() {
        when
    } else {
        format!("{} · {when}", entry.account)
    };
    let touched = readable(&entry.detail);
    if full && !touched.is_empty() {
        detail = format!("{detail}\n{touched}");
    }
    let outcome = match entry.outcome {
        Outcome::Done => None,
        Outcome::Refused => Some((t!("settings-assistants-was-refused"), t.text3)),
        Outcome::Failed => Some((t!("settings-assistants-failed"), t.error)),
    };
    // One entry for a screen reader: what was done, then the account, when, and how it
    // ended when it didn't go through.
    // (Its own punctuation, not the row's " · ": built only while a screen reader listens.)
    let said = if speaking() {
        let when = crate::when::millis(entry.at_ms, crate::when::LONG);
        let mut said = spoken_join([entry.account.as_str(), when.as_str()]);
        if full && !touched.is_empty() {
            said = spoken_sentences([said, spoken_lines(&touched)]);
        }
        if let Some((word, _)) = &outcome {
            said = spoken_sentences([said.as_str(), word.as_ref()]);
        }
        said.into()
    } else {
        SharedString::default()
    };
    spoken_row(
        format!("mcp-entry-{}-{}-{}", entry.at_ms, entry.client, entry.tool),
        Role::Label,
        what.clone(),
        said,
        row(
            t,
            &what,
            &detail,
            div()
                .flex_none()
                .children(outcome.map(|(word, color)| meta(word, color))),
        ),
    )
}

/// What an entry touched, without the ids of threads, messages and drafts (long runs of
/// letters and digits no one reads): the recipients, a search, a mailbox stay.
fn readable(detail: &str) -> String {
    let id = |word: &str| {
        let word = word.trim_matches([',', ';']);
        word.len() >= 10
            && !word.contains(['@', ':', '.'])
            && word.chars().any(|c| c.is_ascii_digit())
            && word
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || "-_".contains(c))
    };
    detail
        .split_whitespace()
        .filter(|word| !id(word))
        .collect::<Vec<_>>()
        .join(" ")
}

/// What a tool call did, said of the assistant `name`.
fn did(name: &str, tool: &str) -> String {
    let said = match tool {
        "list_accounts" | "account" => t!("settings-assistants-did-accounts", name = name),
        "list_mailboxes" => t!("settings-assistants-did-mailboxes", name = name),
        "list_threads" => t!("settings-assistants-did-list", name = name),
        "search_threads" => t!("settings-assistants-did-search", name = name),
        "read_thread" => t!("settings-assistants-did-read", name = name),
        "get_open" => t!("settings-assistants-did-open", name = name),
        "list_attachments" | "get_attachment" | "search_files" => {
            t!("settings-assistants-did-attachments", name = name)
        }
        "change_threads" | "change_messages" | "label_threads" => {
            t!("settings-assistants-did-change", name = name)
        }
        "create_draft" => t!("settings-assistants-did-draft", name = name),
        "update_draft" => t!("settings-assistants-did-edit-draft", name = name),
        "delete_draft" => t!("settings-assistants-did-delete-draft", name = name),
        "send_draft" => t!("settings-assistants-did-send", name = name),
        "list_filters" => t!("settings-assistants-did-filters", name = name),
        // Only the user's yes adds or deletes one.
        "create_filter" => t!("settings-assistants-did-add-filter", name = name),
        "delete_filter" => t!("settings-assistants-did-delete-filter", name = name),
        "list_smart_mailboxes" => t!("settings-assistants-did-smart", name = name),
        "list_settings" | "read_settings_json" => {
            t!("settings-assistants-did-settings", name = name)
        }
        // Only the user's yes does these.
        "create_smart_mailbox" => t!("settings-assistants-did-add-smart", name = name),
        "update_smart_mailbox" => t!("settings-assistants-did-change-smart", name = name),
        "delete_smart_mailbox" => t!("settings-assistants-did-delete-smart", name = name),
        "change_setting" => t!("settings-assistants-did-change-setting", name = name),
        "change_settings_json" => t!("settings-assistants-did-change-settings", name = name),
        _ => return format!("{name} · {tool}"),
    };
    said.to_string()
}

fn read_assistants() -> Assistants {
    let on = access::turned_on();
    let (access, log) = if on {
        (access::load().unwrap_or_default(), access::entries())
    } else {
        (Access::default(), Vec::new())
    };
    let connected = [ConnectApp::ClaudeDesktop, ConnectApp::Cursor]
        .into_iter()
        .map(|app| (app, app.present(), app.connected()))
        .collect();
    Assistants {
        on,
        access,
        log,
        connected,
        said: None,
    }
}

/// What the screenshot state shows: assistants on, the first accounts at Send and Read,
/// Claude allowed and connected to Claude Desktop, and a little activity. With
/// `any_file`, assistants may attach any file on this computer (its warning).
fn sample(accounts: &[String], any_file: bool) -> Assistants {
    let mut access = Access::default();
    if any_file {
        access.files = Files::Any;
    }
    for (account, level) in accounts.iter().zip([Level::Send, Level::Read]) {
        access.levels.insert(account.clone(), level);
    }
    access.clients.push(access::Client {
        name: "Claude".into(),
        allowed: true,
        answered_ms: 1,
        seen_ms: 0,
    });
    let now = access::now_ms();
    let entry = |minutes: i64, tool: &str, outcome| Entry {
        at_ms: now - minutes * 60_000,
        client: "Claude".into(),
        tool: tool.into(),
        account: "luan@example.com".into(),
        detail: String::new(),
        outcome,
    };
    Assistants {
        on: true,
        access,
        log: vec![
            entry(42, "search_threads", Outcome::Done),
            entry(41, "read_thread", Outcome::Done),
            entry(40, "create_draft", Outcome::Done),
            entry(39, "send_draft", Outcome::Refused),
        ],
        connected: vec![
            (ConnectApp::ClaudeDesktop, true, true),
            (ConnectApp::Cursor, true, false),
        ],
        said: None,
    }
}

#[cfg(test)]
mod tests {
    use super::readable;

    #[test]
    fn ids_are_left_out_of_what_an_entry_touched() {
        assert_eq!(
            readable("r-977470382351685525 to: ana@example.com"),
            "to: ana@example.com"
        );
        assert_eq!(readable("18c2f0a9b7e4d311, 18c2f0a9b7e4d312"), "");
        assert_eq!(readable("inbox"), "inbox");
        assert_eq!(readable("from:bo invoice 2026"), "from:bo invoice 2026");
    }
}
