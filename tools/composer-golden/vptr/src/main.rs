//! A pointer for a headless wlroots compositor (zwlr_virtual_pointer_v1), where no mouse
//! exists: `vptr WIDTH HEIGHT -` reads commands from stdin, one or more per line:
//! `move X Y`, `down`, `up`, `click`, `rclick`, `sleep MS`.

use std::io::BufRead;
use std::thread::sleep;
use std::time::{Duration, Instant};

use wayland_client::globals::{registry_queue_init, GlobalListContents};
use wayland_client::protocol::wl_pointer::ButtonState;
use wayland_client::protocol::{wl_registry, wl_seat::WlSeat};
use wayland_client::{Connection, Dispatch, Proxy, QueueHandle};
use wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_manager_v1::ZwlrVirtualPointerManagerV1;
use wayland_protocols_wlr::virtual_pointer::v1::client::zwlr_virtual_pointer_v1::ZwlrVirtualPointerV1;

struct State;

impl Dispatch<wl_registry::WlRegistry, GlobalListContents> for State {
    fn event(_: &mut Self, _: &wl_registry::WlRegistry, _: wl_registry::Event, _: &GlobalListContents, _: &Connection, _: &QueueHandle<Self>) {}
}
impl Dispatch<WlSeat, ()> for State {
    fn event(_: &mut Self, _: &WlSeat, _: <WlSeat as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}
impl Dispatch<ZwlrVirtualPointerManagerV1, ()> for State {
    fn event(_: &mut Self, _: &ZwlrVirtualPointerManagerV1, _: <ZwlrVirtualPointerManagerV1 as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}
impl Dispatch<ZwlrVirtualPointerV1, ()> for State {
    fn event(_: &mut Self, _: &ZwlrVirtualPointerV1, _: <ZwlrVirtualPointerV1 as Proxy>::Event, _: &(), _: &Connection, _: &QueueHandle<Self>) {}
}

const LEFT: u32 = 0x110;
const RIGHT: u32 = 0x111;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (w, h): (u32, u32) = (args[0].parse().unwrap(), args[1].parse().unwrap());
    let conn = Connection::connect_to_env().unwrap();
    let (globals, mut queue) = registry_queue_init::<State>(&conn).unwrap();
    let qh = queue.handle();
    let seat: WlSeat = globals.bind(&qh, 1..=1, ()).unwrap();
    let manager: ZwlrVirtualPointerManagerV1 = globals.bind(&qh, 1..=1, ()).unwrap();
    let pointer = manager.create_virtual_pointer(Some(&seat), &qh, ());
    let start = Instant::now();
    let now = || start.elapsed().as_millis() as u32;
    let press = |button: u32| {
        pointer.button(now(), button, ButtonState::Pressed);
        pointer.frame();
        conn.flush().unwrap();
        sleep(Duration::from_millis(60));
        pointer.button(now(), button, ButtonState::Released);
        pointer.frame();
    };
    let mut state = State;
    for line in std::io::stdin().lock().lines() {
        let line = line.unwrap();
        let words: Vec<&str> = line.split_whitespace().collect();
        let mut i = 0;
        while i < words.len() {
            match words[i] {
                "move" => {
                    let x: u32 = words[i + 1].parse().unwrap();
                    let y: u32 = words[i + 2].parse().unwrap();
                    pointer.motion_absolute(now(), x, y, w, h);
                    pointer.frame();
                    i += 3;
                }
                "down" | "up" => {
                    let state = if words[i] == "down" { ButtonState::Pressed } else { ButtonState::Released };
                    pointer.button(now(), LEFT, state);
                    pointer.frame();
                    i += 1;
                }
                "click" => {
                    press(LEFT);
                    i += 1;
                }
                "rclick" => {
                    press(RIGHT);
                    i += 1;
                }
                "sleep" => {
                    conn.flush().unwrap();
                    sleep(Duration::from_millis(words[i + 1].parse().unwrap()));
                    i += 2;
                }
                other => panic!("vptr: unknown command {other}"),
            }
            conn.flush().unwrap();
            queue.roundtrip(&mut state).unwrap();
        }
    }
}
