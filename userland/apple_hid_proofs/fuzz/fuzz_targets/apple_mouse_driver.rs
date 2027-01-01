// NONOS Operating System (AGPL-3.0-or-later)
//! Any reports of a trackpad that speaks as a mouse, among finger reports
//! and new descriptors, while a key is held: the driver never panics; the
//! key is not let go; a button goes down only when it is up and up only when
//! it is down; none is down once the relay closes; and no report moves the
//! pointer further than a byte says.

#![no_main]

use apple_hid_proofs::hid_record::{KIND_DESCRIPTOR, KIND_FEATURE, KIND_REPORT};
use apple_hid_proofs::interfaces::Interfaces;
use apple_hid_proofs::model::m5::{keys, KEYBOARD, TRACKPAD, VENDOR};
use libfuzzer_sys::fuzz_target;
use nonos_libc::*;

const KEYBOARD_AT: u8 = 2;
const PAD_AT: u8 = 1;

#[derive(Default)]
struct Mac {
    driver: Interfaces,
    seq: u32,
    down: u32,
}

impl Mac {
    fn record(&mut self, kind: u8, iface: u8, bytes: &[u8]) {
        let mut r = vec![kind, iface];
        r.extend((bytes.len() as u16).to_le_bytes());
        r.extend(self.seq.to_le_bytes());
        r.extend(bytes);
        self.seq += 1;
        self.driver.take(&r);
        self.look(false);
    }

    fn look(&mut self, closed: bool) {
        for e in take_posted() {
            let bit = 1u32.checked_shl(e.code).unwrap_or(0);
            match e.kind {
                INPUT_KIND_BUTTON_DOWN => {
                    assert!((1..=3).contains(&e.code) && self.down & bit == 0, "down twice");
                    self.down |= bit;
                }
                INPUT_KIND_BUTTON_UP => {
                    assert!(self.down & bit != 0, "up and not down");
                    self.down &= !bit;
                }
                INPUT_KIND_POINTER_REL => {
                    assert!(e.delta_x.abs() <= 128 && e.delta_y.abs() <= 128)
                }
                kind => assert!(closed || kind != INPUT_KIND_KEY_UP, "the key let go"),
            }
        }
    }
}

fuzz_target!(|data: &[u8]| {
    reset();
    let mut mac = Mac::default();
    mac.record(KIND_DESCRIPTOR, KEYBOARD_AT, KEYBOARD);
    mac.record(KIND_DESCRIPTOR, PAD_AT, TRACKPAD);
    mac.record(KIND_REPORT, KEYBOARD_AT, &keys(&[4], 0));
    let mut rest = data;
    while let Some((&op, tail)) = rest.split_first() {
        let len = match op & 7 {
            0 => 16,
            1 => 45 + 30 * usize::from(op >> 3 & 3),
            _ => usize::from(op >> 3 & 15),
        };
        let (arg, tail) = tail.split_at(len.min(tail.len()));
        rest = tail;
        let report = |id: u8| [&[id][..], arg].concat();
        match op & 7 {
            0 => mac.record(KIND_FEATURE, PAD_AT, &report(0xd9)),
            1 => mac.record(KIND_REPORT, PAD_AT, &report(0x75)),
            2 => mac.record(KIND_REPORT, PAD_AT, arg),
            3 => mac.record(KIND_DESCRIPTOR, PAD_AT, if op >> 7 == 0 { TRACKPAD } else { VENDOR }),
            _ => mac.record(KIND_REPORT, PAD_AT, &report(2)),
        }
    }
    mac.driver.close();
    mac.look(true);
    assert_eq!(mac.down, 0, "a button left down");
});
