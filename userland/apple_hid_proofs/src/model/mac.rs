// NONOS Operating System (AGPL-3.0-or-later)
//! MTP offering records to the relay of the kernel, and the driver taking
//! its turns over it.

use apple_proofs::apple::hid_relay::{Relay, BYTES_MAX, KIND_DESCRIPTOR, KIND_REPORT};
use apple_proofs::hid_call::lock::RELAY;
use nonos_libc::{advance_ms, reset, take_posted, INPUT_KIND_KEY_DOWN};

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

    pub fn describe(&mut self, iface: u8, descriptor: &[u8]) {
        assert!(self.offer(KIND_DESCRIPTOR, iface, descriptor), "refused by the relay");
    }

    pub fn report(&mut self, iface: u8, bytes: &[u8]) {
        assert!(self.offer(KIND_REPORT, iface, bytes), "refused by the relay");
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

    /// One turn of the driver, and the idle it asks for: the keys that went
    /// down (`+`) and up (`-`), each with its code.
    pub fn turn(&mut self) -> Vec<String> {
        let ms = self.driver.turn(&mut self.buf);
        advance_ms(ms as i64);
        events()
    }
}

/// Every key posted since the last look.
pub fn events() -> Vec<String> {
    let name = |code: u32| match char::from_u32(code).filter(char::is_ascii_graphic) {
        Some(c) => c.to_string(),
        None => format!("{code:#x}"),
    };
    let sign = |kind| if kind == INPUT_KIND_KEY_DOWN { '+' } else { '-' };
    take_posted().iter().map(|e| format!("{}{}", sign(e.kind), name(e.code))).collect()
}
