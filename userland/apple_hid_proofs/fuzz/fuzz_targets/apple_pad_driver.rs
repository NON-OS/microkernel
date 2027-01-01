// NONOS Operating System (AGPL-3.0-or-later)
//! Any records of the trackpad, and any time between them, while a key is
//! held: the driver never panics; the key is not let go; the click goes down
//! only when it is up and up only when it is down, and is up once the relay
//! closes; and no report moves the pointer further than one may.

#![no_main]

use apple_hid_proofs::hid_record::{HDR, KIND_DESCRIPTOR, KIND_FEATURE, KIND_REPORT};
use apple_hid_proofs::interfaces::Interfaces;
use apple_hid_proofs::model::keyboard::{keys, A, KEYBOARD};
use libfuzzer_sys::fuzz_target;
use nonos_libc::*;

const KEYBOARD_AT: u8 = 1;
const PAD_AT: u8 = 2;
/// The cap of the gesture engine on one report, MOTION_CAP.
const FURTHEST: i32 = 36;

#[derive(Default)]
struct Mac {
    driver: Interfaces,
    seq: u32,
    /// The button held: the left or the right one, never both.
    down: Option<u32>,
    now: u64,
}

impl Mac {
    fn record(&mut self, kind: u8, iface: u8, bytes: &[u8]) {
        let mut r = vec![kind, iface];
        r.extend((bytes.len() as u16).to_le_bytes());
        r.extend(self.seq.to_le_bytes());
        assert_eq!(r.len(), HDR);
        r.extend(bytes);
        self.seq += 1;
        self.driver.take(&r);
    }

    fn look(&mut self) {
        for e in take_posted() {
            match e.kind {
                INPUT_KIND_BUTTON_DOWN => {
                    assert!((1..=2).contains(&e.code));
                    assert_eq!(self.down.replace(e.code), None, "a second press");
                }
                INPUT_KIND_BUTTON_UP => {
                    assert_eq!(self.down.take(), Some(e.code), "another button let go")
                }
                INPUT_KIND_POINTER_REL => {
                    assert!(e.delta_x.abs() <= FURTHEST && e.delta_y.abs() <= FURTHEST)
                }
                kind => assert_ne!(kind, INPUT_KIND_KEY_UP, "the key let go"),
            }
        }
    }
}

fuzz_target!(|data: &[u8]| {
    reset();
    let mut mac = Mac::default();
    mac.record(KIND_DESCRIPTOR, KEYBOARD_AT, KEYBOARD);
    mac.record(KIND_REPORT, KEYBOARD_AT, &keys(0, &[A]));
    let mut rest = data;
    while let Some((&op, tail)) = rest.split_first() {
        let len = match op & 3 {
            0 => 17,
            1 | 2 => 38 + 30 * usize::from(op >> 2 & 7) + usize::from(op >> 7),
            _ => 1,
        };
        let (arg, tail) = tail.split_at(len.min(tail.len()));
        rest = tail;
        let mut bytes = arg.to_vec();
        match op & 3 {
            0 => {
                bytes.iter_mut().take(1).for_each(|b| *b = 0xd9);
                mac.record(KIND_FEATURE, PAD_AT, &bytes);
            }
            1 | 2 => {
                bytes.iter_mut().take(1).for_each(|b| *b = 0x75);
                mac.record(KIND_REPORT, PAD_AT, &bytes);
            }
            _ => {
                mac.now += u64::from(arg.first().copied().unwrap_or(0));
                mac.driver.tick(mac.now);
            }
        }
        mac.look();
    }
    mac.driver.close();
    let last = take_posted();
    assert_eq!(last.iter().filter(|e| e.kind == INPUT_KIND_KEY_UP).count(), 1);
    let up = last.iter().filter(|e| e.kind == INPUT_KIND_BUTTON_UP).count();
    assert_eq!(up, usize::from(mac.down.is_some()), "a click left down");
});
