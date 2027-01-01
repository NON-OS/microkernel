// NONOS Operating System (AGPL-3.0-or-later)
//! Any reports of the keyboard, Fn and media keys among them, any time
//! between them and records lost: the driver never panics, no key comes up
//! that is not down, and none is down once the relay closes.

#![no_main]

use std::collections::BTreeMap;

use apple_hid_proofs::hid_record::{HDR, KIND_DESCRIPTOR, KIND_REPORT};
use apple_hid_proofs::interfaces::Interfaces;
use apple_hid_proofs::model::keyboard::{KEYBOARD, KEYS_ID, MEDIA_ID};
use libfuzzer_sys::fuzz_target;
use nonos_libc::*;

const KEYBOARD_AT: u8 = 1;

#[derive(Default)]
struct Mac {
    driver: Interfaces,
    seq: u32,
    now: u64,
    down: BTreeMap<u32, usize>,
}

impl Mac {
    fn record(&mut self, kind: u8, bytes: &[u8]) {
        let mut r = vec![kind, KEYBOARD_AT];
        r.extend((bytes.len() as u16).to_le_bytes());
        r.extend(self.seq.to_le_bytes());
        assert_eq!(r.len(), HDR);
        r.extend(bytes);
        self.seq += 1;
        self.driver.take(&r);
    }

    /// Two keys may share a code, as 1 and keypad 1 do: it is down until the
    /// last of them is up. A repeat goes down again, under a new code only
    /// once the old one is up, as when Shift came down in between.
    fn look(&mut self, repeats: bool) {
        let mut freed = !repeats;
        for e in take_posted() {
            let n = self.down.entry(e.code).or_default();
            match e.kind {
                INPUT_KIND_KEY_DOWN if !freed => assert!(*n > 0, "a repeat of no key"),
                INPUT_KIND_KEY_DOWN => *n += 1,
                INPUT_KIND_KEY_UP => {
                    *n = n.checked_sub(1).expect("up and not down");
                    freed = true;
                    continue;
                }
                other => panic!("event {other} from a keyboard"),
            }
            freed = !repeats;
        }
    }
}

fuzz_target!(|data: &[u8]| {
    reset();
    let mut mac = Mac::default();
    mac.record(KIND_DESCRIPTOR, KEYBOARD);
    let mut rest = data;
    while let Some((&op, tail)) = rest.split_first() {
        let (arg, tail) = tail.split_at(usize::from(op >> 4).min(tail.len()));
        rest = tail;
        match op & 7 {
            0 => mac.seq += 1,
            1 => mac.record(KIND_REPORT, &[&[MEDIA_ID], arg].concat()),
            2 | 3 => {
                mac.now += u64::from(op >> 3) * 30;
                mac.driver.tick(mac.now);
            }
            _ => mac.record(KIND_REPORT, &[&[KEYS_ID], arg].concat()),
        }
        mac.look(op & 7 == 2 || op & 7 == 3);
    }
    mac.driver.close();
    mac.look(false);
    assert!(mac.down.values().all(|&n| n == 0), "a key left down");
});
