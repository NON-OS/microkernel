// NONOS Operating System (AGPL-3.0-or-later)
//! MTP offering records to the relay of the kernel, and the driver taking
//! its turns over it.

use apple_proofs::apple::hid_relay::{
    Relay, BYTES_MAX, KIND_DESCRIPTOR, KIND_FEATURE, KIND_REPORT,
};
use apple_proofs::hid_call::{lock::RELAY, user};
use nonos_libc::{advance_ms, reset, take_posted, InputEvent};
use nonos_libc::{INPUT_KIND_BUTTON_DOWN, INPUT_KIND_BUTTON_UP, INPUT_KIND_POINTER_REL};
use nonos_libc::{INPUT_KIND_KEY_DOWN, INPUT_KIND_KEY_UP, INPUT_KIND_WHEEL};

use super::keyboard::{keys, KEYBOARD};
use crate::read::buffer;
use crate::turn::Driver;

/// The interface the model gives the keyboard.
pub const KEYBOARD_AT: u8 = 2;

pub struct Mac {
    pub driver: Driver,
    buf: Vec<u8>,
}

impl Mac {
    /// A Mac whose MTP is not up.
    pub fn off() -> Self {
        reset();
        *RELAY.lock() = None;
        Mac { driver: Driver::default(), buf: buffer() }
    }

    /// One whose keyboard is up and described.
    pub fn up() -> Self {
        let mut mac = Self::off();
        mac.open();
        mac.turn();
        mac
    }

    /// MTP comes up: a relay of its own, the keyboard described first.
    pub fn open(&mut self) {
        *RELAY.lock() = Some(Relay::default());
        self.describe(KEYBOARD_AT, KEYBOARD);
    }

    pub fn close(&mut self) {
        *RELAY.lock() = None;
    }

    /// The driver died and another was started in its place.
    pub fn driver_started_again(&mut self) {
        user::start_again();
        self.driver = Driver::default();
    }

    pub fn describe(&mut self, iface: u8, descriptor: &[u8]) {
        assert!(self.offer(KIND_DESCRIPTOR, iface, descriptor), "refused by the relay");
    }

    pub fn report(&mut self, iface: u8, bytes: &[u8]) {
        assert!(self.offer(KIND_REPORT, iface, bytes), "refused by the relay");
    }

    /// What `iface` answered when the kernel asked it for a feature report.
    pub fn feature(&mut self, iface: u8, bytes: &[u8]) {
        assert!(self.offer(KIND_FEATURE, iface, bytes), "refused by the relay");
    }

    /// The keyboard reports `down` held under `mods`.
    pub fn hold(&mut self, mods: u8, down: &[u8]) {
        self.report(KEYBOARD_AT, &keys(mods, down));
    }

    /// A record the relay refuses, longer than any may be.
    pub fn lose_one(&mut self) {
        assert!(!self.offer(KIND_REPORT, KEYBOARD_AT, &vec![0; BYTES_MAX + 1]));
    }

    fn offer(&mut self, kind: u8, iface: u8, bytes: &[u8]) -> bool {
        RELAY.lock().as_mut().expect("the relay is open").push(kind, iface, bytes)
    }

    /// One turn of the driver, and the idle it asks for: what it
    /// posted (`events`).
    pub fn turn(&mut self) -> Vec<String> {
        let ms = self.driver.turn(&mut self.buf);
        advance_ms(ms as i64);
        events()
    }
}

/// Every event posted since the last look: a key by its code, a button by
/// its number, a move and a wheel by how far.
pub fn events() -> Vec<String> {
    take_posted().iter().map(name).collect()
}

fn name(e: &InputEvent) -> String {
    let key = match char::from_u32(e.code).filter(char::is_ascii_graphic) {
        Some(c) => c.to_string(),
        None => format!("{:#x}", e.code),
    };
    match e.kind {
        INPUT_KIND_KEY_DOWN => format!("+{key}"),
        INPUT_KIND_KEY_UP => format!("-{key}"),
        INPUT_KIND_BUTTON_DOWN => format!("+button{}", e.code),
        INPUT_KIND_BUTTON_UP => format!("-button{}", e.code),
        INPUT_KIND_POINTER_REL => format!("move {},{}", e.delta_x, e.delta_y),
        INPUT_KIND_WHEEL => format!("wheel {}", e.delta_y),
        other => format!("event {other}"),
    }
}
