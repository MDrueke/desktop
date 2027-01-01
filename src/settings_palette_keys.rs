//! Settings › Shortcuts › From the command palette: the mailboxes, labels, accounts and the
//! like given a key there with ⌘↵ (`palette_keys.rs`), each to change or take away here.

use super::*;
use crate::shortcuts;

/// A row of Settings › Shortcuts: what has keys, and what the button beside them does.
pub(super) struct Given {
    pub(super) id: SharedString,
    pub(super) name: SharedString,
    pub(super) keys: Vec<String>,
    /// Nothing to undo: no button.
    pub(super) change: Option<Change>,
}

#[derive(Clone, Copy)]
pub(super) enum Change {
    /// An action's own keys again.
    Reset,
    /// No key any more: what the palette gave one to has none of its own.
    Remove,
}

impl SettingsWindow {
    /// The list, in a card: what it is and a way to the palette, then a row for each with a
    /// key. While searching, only those whose name `found` takes, and none is no card.
    pub(super) fn palette_group(
        &self,
        t: &Theme,
        searching: bool,
        found: impl Fn(&str) -> bool,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let title = setting!(
            Shortcuts,
            "palette-keys",
            "settings-palette-keys",
            "settings-palette-keys-detail",
            keywords = [
                "mailbox", "label", "folder", "account", "space", "category", "go to"
            ]
        );
        let now = shortcuts::current();
        let mut given: Vec<(SharedString, &String, &Vec<String>)> = shortcuts::rows(&now)
            .map(|(id, keys)| (self.owner.read(cx).shortcut_name(id), id, keys))
            .filter(|(name, ..)| found(name))
            .collect();
        given.sort_by_cached_key(|(name, id, _)| (name.to_lowercase(), id.to_string()));
        let mut rows: Vec<AnyElement> = Vec::new();
        if !searching {
            rows.push(row(
                t,
                &title.label(),
                &title.detail(),
                button(
                    t,
                    ButtonKind::Secondary,
                    &t!("settings-palette-keys-open"),
                    None,
                )
                .id("palette-keys")
                .a11y_button(t!("settings-palette-keys-open"))
                .in_row(&title.label(), &title.detail())
                .stop(self.stops.get("palette-keys", cx), t)
                .press_soft()
                .on_click(cx.listener(|this, _, _, cx| this.show_palette(cx))),
            ));
        }
        let count = given.len();
        for (n, (name, id, keys)) in given.into_iter().enumerate() {
            let given = Given {
                id: id.clone().into(),
                name,
                keys: keys.clone(),
                change: Some(Change::Remove),
            };
            // Numbered after the actions, which share its element ids.
            let i = shortcuts::TABLE.len() + n;
            rows.push(self.shortcut_row(t, i, given, n + 1 == count, cx));
        }
        (!rows.is_empty()).then(|| group(t, searching.then(|| title.label()).as_deref(), rows))
    }

    /// The main window in front, with the palette open.
    fn show_palette(&mut self, cx: &mut Context<Self>) {
        crate::show_main_window(cx);
        self.owner.update(cx, |n, cx| n.show_commands(cx));
    }

    /// Takes the key of what the palette gave it to. Its row goes with it.
    pub(super) fn remove_row_key(&mut self, id: &str, cx: &mut Context<Self>) {
        self.ask = None;
        self.refused = None;
        let next = shortcuts::clear(&shortcuts::current(), id);
        self.apply_shortcuts(next, cx);
        // The button over them is not there in a search's results.
        let search = self.sc_search.read(cx);
        self.pending_focus = Some(match search.text().trim().is_empty() {
            true => self.stops.handle("palette-keys", cx),
            false => search.focus_handle(cx),
        });
    }
}
