//! Linux: Nimbra's tray icon, a StatusNotifierItem (the freedesktop tray KDE, GNOME's
//! AppIndicator extension, waybar, quickshell and others show) with its menu as a
//! `com.canonical.dbusmenu`, served on a session bus connection of its own (zbus's async API,
//! driven by `zbus::block_on`; zbus's own thread serves the calls after). A click on the
//! icon opens Nimbra; the menu has Open Nimbra, Check for mail and Quit Nimbra.
//!
//! Without a tray on the desktop (plain GNOME), there is no icon (`install` says so), until
//! one comes (`watch`).

use std::collections::HashMap;
use std::sync::Mutex;

use futures::StreamExt as _;
use zbus::{Connection, MessageStream, OwnedObjectPath, OwnedVariant, Type, Variant};

use super::Clicked;
use crate::integration::{Event, post};

const ITEM_PATH: &str = "/StatusNotifierItem";
const MENU_PATH: &str = "/MenuBar";
/// A tooltip, as StatusNotifierItem gives one: icon name, icon pixmaps, title, text.
type ToolTip = (String, Vec<(i32, i32, Vec<u8>)>, String, String);

const WATCHER: &str = "org.kde.StatusNotifierWatcher";

/// The menu's items, by their dbusmenu id. 0 is the root.
const OPEN: i32 = 1;
const CHECK: i32 = 2;
const SEPARATOR: i32 = 3;
const QUIT: i32 = 4;

/// The connection the icon is served on, kept for as long as the icon shows.
static SERVED: Mutex<Option<Connection>> = Mutex::new(None);

/// The menu's labels, in the app's language.
pub struct Labels {
    pub open: String,
    pub check: String,
    pub quit: String,
}

/// Shows the icon. False when the desktop has no tray to show it in.
pub fn install(labels: Labels) -> bool {
    match zbus::block_on(serve(labels)) {
        Ok(connection) => {
            *SERVED.lock().unwrap_or_else(|e| e.into_inner()) = Some(connection);
            true
        }
        Err(error) => {
            log::info!("no tray icon: {error}");
            false
        }
    }
}

/// Takes the icon away: its connection closes, and the tray forgets it.
pub fn remove() {
    SERVED.lock().unwrap_or_else(|e| e.into_inner()).take();
}

/// Whether the desktop has a tray: a StatusNotifierWatcher on the session bus.
pub fn available() -> bool {
    zbus::block_on(async { has_tray(&Connection::session().await?).await }).unwrap_or(false)
}

async fn has_tray(connection: &Connection) -> zbus::Result<bool> {
    let bus = zbus::fdo::DBusProxy::new(connection).await?;
    let watcher = zbus::names::BusName::try_from(WATCHER)?;
    bus.name_has_owner(watcher).await.map_err(zbus::Error::from)
}

/// Says (`Event::TrayCame`) whenever a tray starts, for as long as the app runs: a bar that
/// starts after Nimbra at login, or that is started again and has forgotten the icon.
pub fn watch() {
    std::thread::spawn(|| {
        if let Err(error) = zbus::block_on(follow()) {
            log::info!("a tray that starts later is not noticed: {error}");
        }
    });
}

async fn follow() -> zbus::Result<()> {
    let connection = Connection::session().await?;
    let rule = zbus::MatchRule::builder()
        .msg_type(zbus::message::Type::Signal)
        .sender("org.freedesktop.DBus")
        .interface("org.freedesktop.DBus")
        .member("NameOwnerChanged")
        .arg(0, WATCHER)
        .build()?;
    let mut changes = MessageStream::for_match_rule(rule, &connection, None).await?;
    // One that came between `install` and now.
    let missing = SERVED.lock().unwrap_or_else(|e| e.into_inner()).is_none();
    if missing && has_tray(&connection).await? {
        post(Event::TrayCame);
    }
    while let Some(change) = changes.next().await {
        let owners = change?.body().deserialize::<(String, String, String)>();
        if owners.is_ok_and(|(_, _, now)| !now.is_empty()) {
            post(Event::TrayCame);
        }
    }
    Ok(())
}

async fn serve(labels: Labels) -> zbus::Result<Connection> {
    let name = format!("org.kde.StatusNotifierItem-{}-1", std::process::id());
    let connection = zbus::connection::Builder::session()
        .name(name.as_str())
        .serve_at(ITEM_PATH, Item)
        .serve_at(MENU_PATH, Menu { labels })
        .build()
        .await?;
    connection
        .call_method(
            Some(WATCHER),
            "/StatusNotifierWatcher",
            Some(WATCHER),
            "RegisterStatusNotifierItem",
            &(name.as_str(),),
        )
        .await?;
    Ok(connection)
}

/// The icon: Nimbra's, as a 36 pixel ARGB picture (the tray scales it), so it shows the
/// same from the AppImage or a build, whatever icon theme is installed.
fn pixmap() -> Vec<(i32, i32, Vec<u8>)> {
    let Ok(image) = image::load_from_memory(include_bytes!("../assets/app-icon-36.png")) else {
        return Vec::new();
    };
    let rgba = image.to_rgba8();
    let (width, height) = rgba.dimensions();
    // ARGB32 in network byte order.
    let argb = rgba
        .pixels()
        .flat_map(|p| [p[3], p[0], p[1], p[2]])
        .collect();
    vec![(width as i32, height as i32, argb)]
}

struct Item;

#[zbus::interface(name = "org.kde.StatusNotifierItem")]
impl Item {
    fn activate(&self, _x: i32, _y: i32) {
        post(Event::Tray(Clicked::Open));
    }

    fn secondary_activate(&self, _x: i32, _y: i32) {
        post(Event::Tray(Clicked::Open));
    }

    /// The token for the click that comes next, from a tray that makes one (KDE's): what
    /// lets the window come forward on Wayland (`activation`).
    fn provide_xdg_activation_token(&self, token: String) {
        crate::activation::offer(&token);
    }

    /// Hosts show the menu themselves (`Menu`).
    fn context_menu(&self, _x: i32, _y: i32) {}

    fn scroll(&self, _delta: i32, _orientation: &str) {}

    #[zbus(property)]
    fn category(&self) -> &str {
        "Communications"
    }

    #[zbus(property)]
    fn id(&self) -> &str {
        "nimbra"
    }

    #[zbus(property)]
    fn title(&self) -> &str {
        "Nimbra"
    }

    #[zbus(property)]
    fn status(&self) -> &str {
        "Active"
    }

    #[zbus(property)]
    fn window_id(&self) -> i32 {
        0
    }

    #[zbus(property)]
    fn icon_name(&self) -> &str {
        ""
    }

    #[zbus(property)]
    fn icon_pixmap(&self) -> Vec<(i32, i32, Vec<u8>)> {
        pixmap()
    }

    #[zbus(property)]
    fn tool_tip(&self) -> ToolTip {
        (String::new(), Vec::new(), "Nimbra".into(), String::new())
    }

    #[zbus(property)]
    fn item_is_menu(&self) -> bool {
        false
    }

    #[zbus(property)]
    fn menu(&self) -> OwnedObjectPath {
        OwnedObjectPath::try_from(MENU_PATH).expect("a valid object path")
    }
}

struct Menu {
    labels: Labels,
}

impl Menu {
    /// An item's properties (dbusmenu's), by name.
    fn properties(&self, id: i32) -> HashMap<String, OwnedVariant> {
        let mut properties = HashMap::new();
        let mut put = |name: &str, value: Variant<'_>| {
            if let Ok(value) = value.try_into_owned() {
                properties.insert(name.to_string(), value);
            }
        };
        match id {
            0 => put("children-display", Variant::from("submenu")),
            SEPARATOR => put("type", Variant::from("separator")),
            OPEN => put("label", Variant::from(self.labels.open.as_str())),
            CHECK => put("label", Variant::from(self.labels.check.as_str())),
            QUIT => put("label", Variant::from(self.labels.quit.as_str())),
            _ => {}
        }
        properties
    }

    /// One item, with its children when it is the root.
    fn node(&self, id: i32) -> Layout {
        let children = if id == 0 {
            [OPEN, CHECK, SEPARATOR, QUIT]
                .into_iter()
                .filter_map(|child| OwnedVariant::try_from(self.node(child)).ok())
                .collect()
        } else {
            Vec::new()
        };
        Layout {
            id,
            properties: self.properties(id),
            children,
        }
    }
}

/// A menu item as dbusmenu lays it out: `(ia{sv}av)`, its children each a variant of one.
#[derive(Debug, serde::Serialize, serde::Deserialize, Type, zbus::Variant, zbus::OwnedVariant)]
struct Layout {
    id: i32,
    properties: HashMap<String, OwnedVariant>,
    children: Vec<OwnedVariant>,
}

#[zbus::interface(name = "com.canonical.dbusmenu")]
impl Menu {
    fn get_layout(
        &self,
        parent_id: i32,
        _recursion_depth: i32,
        _property_names: Vec<String>,
    ) -> (u32, Layout) {
        (1, self.node(parent_id))
    }

    fn get_group_properties(
        &self,
        ids: Vec<i32>,
        _property_names: Vec<String>,
    ) -> Vec<(i32, HashMap<String, OwnedVariant>)> {
        ids.into_iter()
            .map(|id| (id, self.properties(id)))
            .collect()
    }

    fn get_property(&self, id: i32, name: &str) -> zbus::fdo::Result<OwnedVariant> {
        self.properties(id)
            .remove(name)
            .ok_or_else(|| zbus::fdo::Error::InvalidArgs(name.to_string()))
    }

    fn event(&self, id: i32, event_id: &str, _data: Variant<'_>, _timestamp: u32) {
        if event_id != "clicked" {
            return;
        }
        let clicked = match id {
            OPEN => Clicked::Open,
            CHECK => Clicked::Check,
            QUIT => Clicked::Quit,
            _ => return,
        };
        post(Event::Tray(clicked));
    }

    fn event_group(&self, events: Vec<(i32, String, OwnedVariant, u32)>) -> Vec<i32> {
        for (id, event_id, data, timestamp) in events {
            self.event(id, &event_id, Variant::from(data), timestamp);
        }
        Vec::new()
    }

    fn about_to_show(&self, _id: i32) -> bool {
        false
    }

    fn about_to_show_group(&self, _ids: Vec<i32>) -> (Vec<i32>, Vec<i32>) {
        (Vec::new(), Vec::new())
    }

    #[zbus(property)]
    fn version(&self) -> u32 {
        3
    }

    #[zbus(property)]
    fn text_direction(&self) -> &str {
        "ltr"
    }

    #[zbus(property)]
    fn status(&self) -> &str {
        "normal"
    }

    #[zbus(property)]
    fn icon_theme_path(&self) -> Vec<String> {
        Vec::new()
    }
}
