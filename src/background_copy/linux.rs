//! The clipboard of a Wayland session, for an app without the keyboard: through the
//! data-control protocol where the compositor has it (KDE, Hyprland, Sway, niri), as
//! clipboard managers do; and on GNOME, which doesn't, through XWayland, whose clipboard
//! GNOME keeps in step with its own whichever window is in front.
//!
//! Each copy has a connection and a thread of its own, which hands the text to the apps that
//! paste it, and ends once something else is copied. The text is never logged.

use std::io::Write as _;
use std::os::fd::OwnedFd;
use std::sync::{OnceLock, mpsc};
use std::time::Duration;

/// How long a compositor or an X server that doesn't answer is waited for.
const ANSWER: Duration = Duration::from_secs(3);

/// The forms the text is offered in, as GPUI offers what it copies.
const FORMS: [&str; 3] = ["text/plain;charset=utf-8", "UTF8_STRING", "text/plain"];

/// Offered beside them, with this answer, it asks clipboard histories not to keep what is
/// copied: KDE's own mark, which others follow.
const HINT: &str = "x-kde-passwordManagerHint";
const SECRET: &[u8] = b"secret";

/// The way to the clipboard this session has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    DataControl,
    XWayland,
}

fn way() -> Option<Way> {
    static WAY: OnceLock<Option<Way>> = OnceLock::new();
    *WAY.get_or_init(|| {
        let set = |name: &str| std::env::var(name).unwrap_or_default();
        way_in(
            data_control::offered(),
            &set("XDG_CURRENT_DESKTOP"),
            &set("DISPLAY"),
        )
    })
}

/// XWayland only on GNOME: other compositors may take an X app's copy only while it has the
/// keyboard, and nothing would say that it was not taken.
fn way_in(data_control: bool, desktop: &str, display: &str) -> Option<Way> {
    if data_control {
        return Some(Way::DataControl);
    }
    let gnome = desktop
        .split(':')
        .any(|name| name.eq_ignore_ascii_case("GNOME"));
    (gnome && !display.is_empty()).then_some(Way::XWayland)
}

pub fn possible() -> bool {
    way().is_some()
}

/// Copies `text`, and says whether it was taken. Blocks until then.
pub fn copy(text: String) -> bool {
    let Some(way) = way() else {
        return false;
    };
    let (taken, answer) = mpsc::channel();
    let serving = std::thread::Builder::new()
        .name("nimbra-clipboard".into())
        .spawn(move || {
            // Dropped without an answer when it fails: not taken.
            match way {
                Way::DataControl => data_control::serve(text, &taken),
                Way::XWayland => x::serve(&text, &taken),
            };
        });
    serving.is_ok() && answer.recv_timeout(ANSWER).is_ok()
}

mod data_control {
    use super::*;
    use wayland_client::globals::{GlobalList, GlobalListContents, registry_queue_init};
    use wayland_client::protocol::{wl_registry, wl_seat};
    use wayland_client::{
        Connection, Dispatch, EventQueue, Proxy, QueueHandle, event_created_child,
    };
    use wayland_protocols::ext::data_control::v1::client as ext;
    use wayland_protocols_wlr::data_control::v1::client as wlr;

    /// What is copied, until something else is.
    struct Copied {
        text: String,
        replaced: bool,
    }

    /// Whether the compositor has the protocol, under either of its names.
    pub fn offered() -> bool {
        let Some((_, globals, _)) = connect() else {
            return false;
        };
        globals.contents().with_list(|list| {
            list.iter().any(|global| {
                global.interface
                    == ext::ext_data_control_manager_v1::ExtDataControlManagerV1::interface().name
                    || global.interface
                        == wlr::zwlr_data_control_manager_v1::ZwlrDataControlManagerV1::interface()
                            .name
            })
        })
    }

    fn connect() -> Option<(Connection, GlobalList, EventQueue<Copied>)> {
        let connection = Connection::connect_to_env().ok()?;
        let (globals, queue) = registry_queue_init(&connection).ok()?;
        Some((connection, globals, queue))
    }

    pub fn serve(text: String, taken: &mpsc::Sender<()>) -> Option<()> {
        let (_connection, globals, mut queue) = connect()?;
        let handle = queue.handle();
        let seat: wl_seat::WlSeat = globals.bind(&handle, 1..=1, ()).ok()?;
        // The protocol's own name since it was made a standard, or the one it began with.
        macro_rules! offer {
            ($manager:ty) => {
                globals
                    .bind::<$manager, _, _>(&handle, 1..=1, ())
                    .map(|manager| {
                        let source = manager.create_data_source(&handle, ());
                        for form in FORMS.into_iter().chain([HINT]) {
                            source.offer(form.to_string());
                        }
                        manager
                            .get_data_device(&seat, &handle, ())
                            .set_selection(Some(&source));
                    })
            };
        }
        offer!(ext::ext_data_control_manager_v1::ExtDataControlManagerV1)
            .or_else(|_| offer!(wlr::zwlr_data_control_manager_v1::ZwlrDataControlManagerV1))
            .ok()?;
        let mut copied = Copied {
            text,
            replaced: false,
        };
        // Answered only once the compositor has gone through the request.
        queue.roundtrip(&mut copied).ok()?;
        if copied.replaced {
            return None;
        }
        taken.send(()).ok()?;
        while !copied.replaced {
            queue.blocking_dispatch(&mut copied).ok()?;
        }
        Some(())
    }

    impl Copied {
        fn give(&self, form: &str, to: OwnedFd) {
            let data = if form == HINT {
                SECRET
            } else {
                self.text.as_bytes()
            };
            // An app that stopped listening gets nothing: not worth a line.
            std::fs::File::from(to).write_all(data).ok();
        }
    }

    macro_rules! dispatch {
        ($protocol:ident: $manager:ident $Manager:ident, $device:ident $Device:ident,
         $source:ident $Source:ident, $offer:ident $Offer:ident) => {
            impl Dispatch<$protocol::$manager::$Manager, ()> for Copied {
                fn event(
                    _: &mut Self,
                    _: &$protocol::$manager::$Manager,
                    _: $protocol::$manager::Event,
                    _: &(),
                    _: &Connection,
                    _: &QueueHandle<Self>,
                ) {
                }
            }

            impl Dispatch<$protocol::$source::$Source, ()> for Copied {
                fn event(
                    copied: &mut Self,
                    _: &$protocol::$source::$Source,
                    event: $protocol::$source::Event,
                    _: &(),
                    _: &Connection,
                    _: &QueueHandle<Self>,
                ) {
                    match event {
                        $protocol::$source::Event::Send { mime_type, fd } => {
                            copied.give(&mime_type, fd)
                        }
                        $protocol::$source::Event::Cancelled => copied.replaced = true,
                        _ => {}
                    }
                }
            }

            impl Dispatch<$protocol::$device::$Device, ()> for Copied {
                fn event(
                    copied: &mut Self,
                    _: &$protocol::$device::$Device,
                    event: $protocol::$device::Event,
                    _: &(),
                    _: &Connection,
                    _: &QueueHandle<Self>,
                ) {
                    match event {
                        // What others copy is never read, only let go of.
                        $protocol::$device::Event::Selection { id: Some(offer) } => {
                            offer.destroy()
                        }
                        $protocol::$device::Event::PrimarySelection { id: Some(offer) } => {
                            offer.destroy()
                        }
                        $protocol::$device::Event::Finished => copied.replaced = true,
                        _ => {}
                    }
                }

                event_created_child!(Copied, $protocol::$device::$Device, [
                    $protocol::$device::EVT_DATA_OFFER_OPCODE => ($protocol::$offer::$Offer, ()),
                ]);
            }

            impl Dispatch<$protocol::$offer::$Offer, ()> for Copied {
                fn event(
                    _: &mut Self,
                    _: &$protocol::$offer::$Offer,
                    _: $protocol::$offer::Event,
                    _: &(),
                    _: &Connection,
                    _: &QueueHandle<Self>,
                ) {
                }
            }
        };
    }

    dispatch!(ext: ext_data_control_manager_v1 ExtDataControlManagerV1,
        ext_data_control_device_v1 ExtDataControlDeviceV1,
        ext_data_control_source_v1 ExtDataControlSourceV1,
        ext_data_control_offer_v1 ExtDataControlOfferV1);
    dispatch!(wlr: zwlr_data_control_manager_v1 ZwlrDataControlManagerV1,
        zwlr_data_control_device_v1 ZwlrDataControlDeviceV1,
        zwlr_data_control_source_v1 ZwlrDataControlSourceV1,
        zwlr_data_control_offer_v1 ZwlrDataControlOfferV1);

    impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for Copied {
        fn event(
            _: &mut Self,
            _: &wl_registry::WlRegistry,
            _: wl_registry::Event,
            _: &GlobalListContents,
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }

    impl Dispatch<wl_seat::WlSeat, ()> for Copied {
        fn event(
            _: &mut Self,
            _: &wl_seat::WlSeat,
            _: wl_seat::Event,
            _: &(),
            _: &Connection,
            _: &QueueHandle<Self>,
        ) {
        }
    }
}

mod x {
    use super::*;
    use x11rb::connection::Connection as _;
    use x11rb::protocol::Event;
    use x11rb::protocol::xproto::{
        Atom, AtomEnum, ConnectionExt as _, CreateWindowAux, EventMask, PropMode,
        SELECTION_NOTIFY_EVENT, SelectionNotifyEvent, WindowClass,
    };
    use x11rb::wrapper::ConnectionExt as _;

    pub fn serve(text: &str, taken: &mpsc::Sender<()>) -> Option<()> {
        let (x, screen) = x11rb::connect(None).ok()?;
        let atom = |name: &str| -> Option<Atom> {
            let asked = x.intern_atom(false, name.as_bytes()).ok()?;
            Some(asked.reply().ok()?.atom)
        };
        let (clipboard, targets) = (atom("CLIPBOARD")?, atom("TARGETS")?);
        let hint = atom(HINT)?;
        let mut forms = Vec::new();
        for form in FORMS {
            forms.push(atom(form)?);
        }
        // Never shown: X gives the clipboard to a window.
        let window = x.generate_id().ok()?;
        x.create_window(
            0,
            window,
            x.setup().roots.get(screen)?.root,
            0,
            0,
            1,
            1,
            0,
            WindowClass::INPUT_ONLY,
            x11rb::COPY_FROM_PARENT,
            &CreateWindowAux::new(),
        )
        .ok()?;
        x.set_selection_owner(window, clipboard, x11rb::CURRENT_TIME)
            .ok()?;
        let owner = x.get_selection_owner(clipboard).ok()?.reply().ok()?.owner;
        if owner != window {
            return None;
        }
        taken.send(()).ok()?;
        loop {
            match x.wait_for_event().ok()? {
                Event::SelectionClear(cleared) if cleared.selection == clipboard => {
                    return Some(());
                }
                Event::SelectionRequest(asked) if asked.selection == clipboard => {
                    // An older app names no property: the form's own name stands for it.
                    let property = if asked.property == x11rb::NONE {
                        asked.target
                    } else {
                        asked.property
                    };
                    let given = if asked.target == targets {
                        let list: Vec<Atom> =
                            [targets, hint].into_iter().chain(forms.clone()).collect();
                        x.change_property32(
                            PropMode::REPLACE,
                            asked.requestor,
                            property,
                            AtomEnum::ATOM,
                            &list,
                        )
                        .is_ok()
                    } else {
                        let data = if asked.target == hint {
                            SECRET
                        } else {
                            text.as_bytes()
                        };
                        (asked.target == hint || forms.contains(&asked.target))
                            && x.change_property8(
                                PropMode::REPLACE,
                                asked.requestor,
                                property,
                                asked.target,
                                data,
                            )
                            .is_ok()
                    };
                    let answer = SelectionNotifyEvent {
                        response_type: SELECTION_NOTIFY_EVENT,
                        sequence: 0,
                        time: asked.time,
                        requestor: asked.requestor,
                        selection: asked.selection,
                        target: asked.target,
                        property: if given { property } else { x11rb::NONE },
                    };
                    x.send_event(false, asked.requestor, EventMask::NO_EVENT, answer)
                        .ok()?;
                    x.flush().ok()?;
                }
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_way_to_the_clipboard_follows_the_desktop() {
        assert_eq!(way_in(true, "KDE", ""), Some(Way::DataControl));
        assert_eq!(way_in(true, "GNOME", ":0"), Some(Way::DataControl));
        assert_eq!(way_in(false, "ubuntu:GNOME", ":0"), Some(Way::XWayland));
        // GNOME without XWayland, and a desktop not known to pass an X app's copy on.
        assert_eq!(way_in(false, "GNOME", ""), None);
        assert_eq!(way_in(false, "COSMIC", ":0"), None);
    }
}
