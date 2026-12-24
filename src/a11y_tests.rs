//! The accessibility tree in tests: what a screen reader would be handed for a window.
//!
//! `screen_reader_on(cx)` connects a pretend screen reader to the window `cx` drives (as
//! VoiceOver, Narrator or Orca connecting) and redraws it; `A11yTree::of(cx)` then reads the
//! last frame's tree. Query it by role and label, and assert on the node's state:
//!
//! ```ignore
//! use crate::app::a11y_tests::{A11yTree, launched_accessible};
//! let mut app = gpui::TestAppContext::single();
//! let (_one, nimbra, cx) = launched_accessible(&mut app);
//! let tree = A11yTree::of(cx);
//! let tab = tree.expect("Tab", "Home");
//! assert_eq!(tab.selected(), Some(true));
//! assert!(tree.children(&tree.expect("TabList", "Spaces")).iter().any(|c| c.role() == "Tab"));
//! ```
//!
//! Roles are AccessKit's names (`"Button"`, `"TextInput"`, `"Navigation"`, …). Labels come
//! from the tests' locale, English. For another window (Settings, a message's own window),
//! make its context with `VisualTestContext::from_window(handle.into(), &cx.cx)` and call
//! `screen_reader_on` on that. After a change, `cx.run_until_parked()` redraws, then read
//! `A11yTree::of(cx)` again. Print `tree.dump()` when a query misses.
//!
//! `press(cx, &node)` presses a node as a screen reader does (`a11y_action` for any other
//! action): through the window's accessibility callback, so the node's `on_a11y_action`
//! listener runs, or else the element's click listeners, as a click on it would (wherever
//! it is: `out_of_view` tells one scrolled away). Read the tree again after.

#![allow(dead_code)] // A toolkit for every area's tests: not each part is used by each.

use super::app_tests::{OneApp, launched_with, server_with};
use super::*;
use serde_json::Value;

/// A screen reader connects to `cx`'s window: from now on each frame builds the tree
/// (`window.is_a11y_active()` is true). The window is redrawn so the tree is there to read.
pub(crate) fn screen_reader_on(cx: &mut gpui::VisualTestContext) {
    cx.simulate_accessibility_activation();
    redraw(cx);
    // As a window notes as it draws (a view alone in a test window has no frame to), here
    // outside a draw: it must not need one.
    cx.update(|window, _| crate::a11y::note_listening(window));
    assert!(crate::a11y::listening());
    redraw(cx);
}

/// Draws `cx`'s window again, so the tree reflects what changed.
pub(crate) fn redraw(cx: &mut gpui::VisualTestContext) {
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
}

/// A screen reader asks for `action` on `node` (a node of `cx`'s window's last tree), as
/// VoiceOver's VO-Space or Narrator's Invoke do: its `on_a11y_action` listener for that
/// action runs, or else GPUI's own handling (Click runs its click listeners, Focus focuses
/// it, ScrollIntoView scrolls it into view).
pub(crate) fn a11y_action(
    cx: &mut gpui::VisualTestContext,
    node: &A11yNode,
    action: gpui::AccessibleAction,
) {
    cx.simulate_a11y_action(node.id(), action);
}

/// A screen reader presses `node` (`a11y_action` with Click).
pub(crate) fn press(cx: &mut gpui::VisualTestContext, node: &A11yNode) {
    a11y_action(cx, node, gpui::AccessibleAction::Click);
}

/// Whether `node` lies wholly outside `cx`'s window (scrolled away), where a click at
/// its centre would hit nothing.
pub(crate) fn out_of_view(cx: &mut gpui::VisualTestContext, node: &A11yNode) -> bool {
    let [x0, y0, x1, y1] = node.bounds().expect("a node's bounds");
    let (size, scale) = cx.update(|window, _| (window.viewport_size(), window.scale_factor()));
    let (w, h) = (
        f64::from(f32::from(size.width) * scale),
        f64::from(f32::from(size.height) * scale),
    );
    y1 <= 0. || y0 >= h || x1 <= 0. || x0 >= w
}

/// The app's window on an account with one thread in its inbox (`app_tests::launched_with`),
/// a screen reader connected. Hold the `OneApp` for the test.
pub(crate) fn launched_accessible(
    app: &mut gpui::TestAppContext,
) -> (OneApp, Entity<Nimbra>, &mut gpui::VisualTestContext) {
    let (one, _ids, nimbra, cx) = launched_with(app, &[server_with("me@example.com", "t1")]);
    screen_reader_on(cx);
    (one, nimbra, cx)
}

/// The last frame's accessibility tree, parsed from `Window::debug_a11y_tree_json`.
pub(crate) struct A11yTree {
    root: String,
    /// The node the platform is told has the focus: the active descendant if one claims
    /// it (`aria_active_descendant`), else the focused element's.
    focus: Option<String>,
    nodes: serde_json::Map<String, Value>,
}

/// One node of an [`A11yTree`]: its role, label and states as the platform gets them.
#[derive(Clone, Debug)]
pub(crate) struct A11yNode {
    /// The node's key in the tree (short and per-frame: `a`, `b`, …).
    pub key: String,
    json: Value,
}

impl A11yTree {
    /// The tree of `cx`'s window as last drawn. Panics if no screen reader is on
    /// (`screen_reader_on`) or nothing was drawn since.
    pub(crate) fn of(cx: &mut gpui::VisualTestContext) -> Self {
        let json = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .expect("no accessibility tree: call screen_reader_on(cx) first");
        let mut value: Value = serde_json::from_str(&json).expect("the tree's JSON");
        let root = value["root"].as_str().unwrap_or_default().to_string();
        let focus = value["active_descendant_focus"]
            .as_str()
            .or(value["gpui_focus"].as_str())
            .map(str::to_string);
        let nodes = match value["nodes"].take() {
            Value::Object(nodes) => nodes,
            _ => Default::default(),
        };
        Self { root, focus, nodes }
    }

    /// The window itself (role `Window`, labelled with its title).
    pub(crate) fn root(&self) -> A11yNode {
        self.node(&self.root).expect("the tree's root")
    }

    /// The node a screen reader is told has the focus, if any has a node.
    pub(crate) fn focused(&self) -> Option<A11yNode> {
        self.node(self.focus.as_deref()?)
    }

    /// The node at `key`.
    pub(crate) fn node(&self, key: &str) -> Option<A11yNode> {
        self.nodes.get(key).map(|json| A11yNode {
            key: key.to_string(),
            json: json.clone(),
        })
    }

    /// Every node, in no particular order.
    pub(crate) fn all(&self) -> Vec<A11yNode> {
        self.nodes.keys().filter_map(|key| self.node(key)).collect()
    }

    /// Every node with this role.
    pub(crate) fn with_role(&self, role: &str) -> Vec<A11yNode> {
        self.all()
            .into_iter()
            .filter(|n| n.role() == role)
            .collect()
    }

    /// The first node with this role and label, if any.
    pub(crate) fn find(&self, role: &str, label: &str) -> Option<A11yNode> {
        self.all()
            .into_iter()
            .find(|n| n.role() == role && n.label() == Some(label))
    }

    /// The node with this role and label; panics with the tree's dump if there is none.
    pub(crate) fn expect(&self, role: &str, label: &str) -> A11yNode {
        self.find(role, label)
            .unwrap_or_else(|| panic!("no {role} \"{label}\" in the tree:\n{}", self.dump()))
    }

    /// The node made by the element with this id (the leaf of its `ElementId`, as
    /// `.id("archive")` gives `"archive"`). Debug builds only, as tests are.
    pub(crate) fn by_element_id(&self, id: &str) -> Option<A11yNode> {
        self.all()
            .into_iter()
            .find(|n| n.element_id().as_deref() == Some(id))
    }

    /// `node`'s children, in order.
    pub(crate) fn children(&self, node: &A11yNode) -> Vec<A11yNode> {
        node.json["children"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|key| self.node(key.as_str()?))
            .collect()
    }

    /// Every node under `node` (not itself), depth first.
    pub(crate) fn descendants(&self, node: &A11yNode) -> Vec<A11yNode> {
        let mut out = Vec::new();
        let mut stack = self.children(node);
        stack.reverse();
        while let Some(next) = stack.pop() {
            let mut kids = self.children(&next);
            kids.reverse();
            stack.extend(kids);
            out.push(next);
        }
        out
    }

    /// `node`'s parent, if it is not the root.
    pub(crate) fn parent(&self, node: &A11yNode) -> Option<A11yNode> {
        self.all().into_iter().find(|p| {
            p.json["children"]
                .as_array()
                .is_some_and(|kids| kids.iter().any(|k| k.as_str() == Some(&node.key)))
        })
    }

    /// The tree as indented lines (`Role "label" [states]`), for failure messages.
    pub(crate) fn dump(&self) -> String {
        let mut out = String::new();
        let mut stack = vec![(self.root(), 0usize)];
        while let Some((node, depth)) = stack.pop() {
            out.push_str(&"  ".repeat(depth));
            out.push_str(node.role());
            if let Some(label) = node.label() {
                out.push_str(&format!(" {label:?}"));
            }
            if let Some(id) = node.element_id() {
                out.push_str(&format!(" #{id}"));
            }
            let aria = &node.json["aria"];
            for key in [
                "value",
                "description",
                "selected",
                "expanded",
                "toggled",
                "placeholder",
                "disabled",
                "live",
            ] {
                if !aria[key].is_null() {
                    out.push_str(&format!(" {key}={}", aria[key]));
                }
            }
            out.push('\n');
            let mut kids = self.children(&node);
            kids.reverse();
            stack.extend(kids.into_iter().map(|k| (k, depth + 1)));
        }
        out
    }
}

impl A11yNode {
    fn aria(&self, key: &str) -> &Value {
        &self.json["aria"][key]
    }

    fn text(&self, key: &str) -> Option<&str> {
        self.aria(key).as_str()
    }

    /// Its AccessKit id, for `a11y_action`.
    pub(crate) fn id(&self) -> gpui::AccessibleNodeId {
        let id = self.json["accesskit_id"].as_str().expect("a node's id");
        gpui::AccessibleNodeId(id.parse().expect("a node's id is a number"))
    }

    /// The id of the element that made it: `.id("archive")` gives `"archive"`.
    pub(crate) fn element_id(&self) -> Option<String> {
        let id = self.json["element_id"].as_str()?;
        Some(
            id.strip_prefix("Name(\"")
                .and_then(|s| s.strip_suffix("\")"))
                .unwrap_or(id)
                .to_string(),
        )
    }

    /// AccessKit's role, as `"Button"`.
    pub(crate) fn role(&self) -> &str {
        self.text("role").unwrap_or_default()
    }
    /// The name a screen reader speaks.
    /// Its name, as a screen reader gets it: a Label is named by its value (AccessKit's
    /// rule; GPUI puts a Label's `aria_label` there), everything else by its label.
    pub(crate) fn label(&self) -> Option<&str> {
        if self.role() == "Label" {
            self.text("label").or_else(|| self.text("value"))
        } else {
            self.text("label")
        }
    }
    pub(crate) fn description(&self) -> Option<&str> {
        self.text("description")
    }
    pub(crate) fn value(&self) -> Option<&str> {
        self.text("value")
    }
    pub(crate) fn placeholder(&self) -> Option<&str> {
        self.text("placeholder")
    }
    pub(crate) fn keyboard_shortcut(&self) -> Option<&str> {
        self.text("keyboard_shortcut")
    }
    pub(crate) fn selected(&self) -> Option<bool> {
        self.aria("selected").as_bool()
    }
    pub(crate) fn expanded(&self) -> Option<bool> {
        self.aria("expanded").as_bool()
    }
    /// `"True"`, `"False"` or `"Mixed"`.
    /// Shown but unavailable (`aria_disabled`).
    pub(crate) fn disabled(&self) -> bool {
        self.aria("disabled").as_bool() == Some(true)
    }
    /// A live region's politeness: `"Polite"` or `"Assertive"` (`aria_live`).
    pub(crate) fn live(&self) -> Option<&str> {
        self.text("live")
    }
    pub(crate) fn toggled(&self) -> Option<&str> {
        self.text("toggled")
    }
    pub(crate) fn level(&self) -> Option<u64> {
        self.aria("level").as_u64()
    }
    pub(crate) fn position_in_set(&self) -> Option<u64> {
        self.aria("position_in_set").as_u64()
    }
    pub(crate) fn size_of_set(&self) -> Option<u64> {
        self.aria("size_of_set").as_u64()
    }
    pub(crate) fn numeric_value(&self) -> Option<f64> {
        self.aria("numeric_value").as_f64()
    }
    /// Where it is in its window, in device pixels: `[x0, y0, x1, y1]`.
    pub(crate) fn bounds(&self) -> Option<[f64; 4]> {
        let b = self.aria("bounds").as_array()?;
        let mut out = [0.; 4];
        for (o, v) in out.iter_mut().zip(b) {
            *o = v.as_f64()?;
        }
        (b.len() == 4).then_some(out)
    }
    /// The actions it takes (`"Click"`, `"Focus"`, …).
    pub(crate) fn actions(&self) -> Vec<&str> {
        self.aria("on_action")
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(Value::as_str)
            .collect()
    }
    /// Any other property by its key in the debug JSON's `aria` map.
    pub(crate) fn get(&self, key: &str) -> &Value {
        self.aria(key)
    }
}

#[test]
fn the_tree_shows_the_spaces_switcher_to_a_screen_reader() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _nimbra, cx) = launched_accessible(&mut app);
    let tree = A11yTree::of(cx);
    assert_eq!(tree.root().role(), "Window");
    let home = tree.expect("Tab", &t!("spaces-home-a11y"));
    assert_eq!(home.selected(), Some(true));
    assert_eq!(home.element_id().as_deref(), Some("space-home"));
    let switcher = tree.parent(&home).expect("the switcher");
    assert_eq!(switcher.role(), "TabList");
}

#[test]
fn the_main_window_s_panes_are_landmarks() {
    let mut app = gpui::TestAppContext::single();
    let (_one, _nimbra, cx) = launched_accessible(&mut app);
    let tree = A11yTree::of(cx);
    eprintln!("{}", tree.dump());
    let sidebar = tree.expect("Navigation", &t!("settings-sidebar"));
    assert!(
        tree.descendants(&sidebar)
            .iter()
            .any(|n| n.role() == "TabList"),
        "the Spaces switcher is in the sidebar:\n{}",
        tree.dump()
    );
    tree.expect("Region", &t!("app-list-a11y"));
    tree.expect("Main", &t!("settings-reading-pane"));
}

/// A pane drawn alone (its scroll, say) leaves the others in the tree: cached panes are
/// drawn anew while a screen reader is on (`panes::embed`).
#[test]
fn a_pane_drawn_alone_keeps_the_others_in_the_tree() {
    let mut app = gpui::TestAppContext::single();
    let (_one, nimbra, cx) = launched_accessible(&mut app);
    nimbra.update(cx, |nimbra, cx| nimbra.notify_reader(cx));
    cx.run_until_parked();
    let tree = A11yTree::of(cx);
    tree.expect("Navigation", &t!("settings-sidebar"));
    tree.expect("Tab", &t!("spaces-home-a11y"));
    tree.expect("Main", &t!("settings-reading-pane"));
}

/// A text field alone in a window.
struct Field(Entity<crate::input::TextInput>);

impl Render for Field {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div().size_full().child(self.0.clone())
    }
}

#[test]
fn a_text_field_is_named_and_says_its_text() {
    let mut app = gpui::TestAppContext::single();
    let (field, cx) = app.add_window_view(|_, cx| {
        let grey = gpui::hsla(0., 0., 0.5, 1.);
        Field(cx.new(|cx| crate::input::TextInput::new(cx, "Search", grey, grey)))
    });
    screen_reader_on(cx);
    let input = field.read_with(cx, |field, _| field.0.clone());
    // Named by its placeholder, empty, and not focused yet.
    let node = A11yTree::of(cx).expect("TextInput", "Search");
    assert_eq!(node.value(), Some(""));
    assert_eq!(node.placeholder(), None);
    assert!(node.actions().contains(&"Focus"), "{:?}", node.actions());

    // Typed into, labelled, and focused: its label, its text, and its placeholder.
    input.update_in(cx, |input, window, cx| {
        input.set("hello".into(), 5, cx);
        input.set_label("To");
        window.focus(&input.focus_handle(cx), cx);
    });
    redraw(cx);
    let tree = A11yTree::of(cx);
    let node = tree.expect("TextInput", "To");
    assert_eq!(node.value(), Some("hello"));
    assert_eq!(node.placeholder(), Some("Search"));
    assert_eq!(tree.focused().map(|n| n.key), Some(node.key));

    // A password: its own role, and dots for its text.
    input.update(cx, |input, _| input.set_secret(true));
    redraw(cx);
    let node = A11yTree::of(cx).expect("PasswordInput", "To");
    assert_eq!(node.value(), Some("•••••"));

    // A field with suggestions: an editable combo box, collapsed, then expanded.
    input.update(cx, |input, cx| {
        input.set_secret(false);
        input.set_expanded(Some(false), cx);
    });
    redraw(cx);
    let node = A11yTree::of(cx).expect("EditableComboBox", "To");
    assert_eq!(node.expanded(), Some(false));
    input.update(cx, |input, cx| input.set_expanded(Some(true), cx));
    redraw(cx);
    let node = A11yTree::of(cx).expect("EditableComboBox", "To");
    assert_eq!(node.expanded(), Some(true));
    assert_eq!(node.value(), Some("hello"));
}

/// The colour swatches (`ui::color_swatches`) alone in a window, Blue picked.
struct Swatches;

impl Render for Swatches {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let t = crate::theme::Theme::dark();
        crate::ui::color_swatches(&t, "test-color", true, Some("#4a86e8"), |_| {
            Box::new(|_, _, _| {})
        })
        .id("test-swatches")
        .role(gpui::Role::RadioGroup)
        .aria_label("Color")
    }
}

#[test]
fn colour_swatches_are_radio_buttons_named_by_their_colour() {
    let mut app = gpui::TestAppContext::single();
    let (_, cx) = app.add_window_view(|_, _| Swatches);
    screen_reader_on(cx);
    let tree = A11yTree::of(cx);
    let group = tree.expect("RadioGroup", "Color");
    let swatches = tree.children(&group);
    assert_eq!(swatches.len(), nimbra_core::label_colors::PALETTE.len() + 1);
    assert!(swatches.iter().all(|s| s.role() == "RadioButton"));
    assert_eq!(swatches[0].label(), Some(&*t!("color-automatic-a11y")));
    assert_eq!(swatches[0].selected(), Some(false));
    let blue = tree.expect("RadioButton", &t!("spaces-color-blue"));
    assert_eq!(blue.selected(), Some(true));
    assert!(blue.actions().contains(&"Click"), "{:?}", blue.actions());
    assert_eq!(
        swatches
            .iter()
            .filter(|s| s.selected() == Some(true))
            .count(),
        1
    );
}

/// An error callout and a plain one, side by side, the error's with a button.
struct Callouts;

impl Render for Callouts {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let t = crate::theme::Theme::dark();
        let fix = div()
            .id("fix")
            .role(gpui::Role::Button)
            .aria_label("Fix it")
            .child("Fix it")
            .into_any_element();
        div()
            .size_full()
            .child(crate::ui::error_callout(
                &t,
                &"the server said no".into(),
                Some(fix),
            ))
            .child(crate::ui::callout(&t, t.amber, "Mind the gap", None))
            // The same words again beside it: a node of their own, not a duplicate id.
            .child(crate::ui::callout(&t, t.amber, "Mind the gap", None))
    }
}

#[test]
fn an_error_callout_is_an_alert_and_a_callout_a_note() {
    let mut app = gpui::TestAppContext::single();
    let (_, cx) = app.add_window_view(|_, _| Callouts);
    screen_reader_on(cx);
    let tree = A11yTree::of(cx);
    // Said as drawn: a sentence, starting with a capital.
    let alert = tree.expect("Alert", "The server said no");
    assert!(
        tree.children(&alert)
            .iter()
            .any(|n| n.role() == "Button" && n.label() == Some("Fix it"))
    );
    assert_eq!(alert.live(), Some("Assertive"));
    let notes = tree.with_role("Note");
    assert_eq!(notes.len(), 2, "{}", tree.dump());
    assert_eq!(notes[0].live(), None);
}

/// A button that counts its presses, and one shown as unavailable in a live region.
struct Pressable(std::rc::Rc<std::cell::Cell<usize>>);

impl Render for Pressable {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let presses = self.0.clone();
        div()
            .size_full()
            .child(
                div()
                    .id("press-me")
                    .size(dp(30.))
                    .role(gpui::Role::Button)
                    .aria_label("Press me")
                    .on_click(move |_, _, _| presses.set(presses.get() + 1)),
            )
            .child(
                div()
                    .id("saving")
                    .role(gpui::Role::Status)
                    .aria_label("Saving")
                    .aria_live(gpui::Live::Polite)
                    .child(
                        div()
                            .id("unavailable")
                            .role(gpui::Role::Button)
                            .aria_label("Unavailable")
                            .aria_disabled(true),
                    ),
            )
    }
}

#[test]
fn a_screen_reader_presses_a_button_and_hears_its_states() {
    let mut app = gpui::TestAppContext::single();
    let presses = std::rc::Rc::new(std::cell::Cell::new(0));
    let (_, cx) = app.add_window_view({
        let presses = presses.clone();
        move |_, _| Pressable(presses)
    });
    screen_reader_on(cx);
    let tree = A11yTree::of(cx);
    press(cx, &tree.expect("Button", "Press me"));
    assert_eq!(presses.get(), 1);
    assert!(tree.expect("Button", "Unavailable").disabled());
    assert!(!tree.expect("Button", "Press me").disabled());
    assert_eq!(tree.expect("Status", "Saving").live(), Some("Polite"));
}
