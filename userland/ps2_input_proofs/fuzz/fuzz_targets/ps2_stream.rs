// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

//! Any bytes as what a PS/2 keyboard and mouse send, garbage and a device
//! that stops part way through a key or a packet among them: the first
//! byte splits the rest into a keyboard stream and an aux stream. The
//! keyboard's bytes are framed, decoded and posted as the driver does, and
//! nothing panics; a key whose last byte was its break is never held, so no
//! noise or cut stream leaves a key stuck down once its break comes; a
//! release carries the code its key was pressed with. The aux bytes, at any
//! pace, give only mouse events within their bounds.

#![no_main]

use std::collections::HashMap;

use libfuzzer_sys::fuzz_target;
use nonos_keymap::HeldKeys;
use nonos_libc::{take_events, INPUT_KIND_KEY_DOWN, INPUT_KIND_KEY_UP};
use ps2_input_proofs::keymap::{publish, translate};
use ps2_input_proofs::mouse::parser::MouseParser;
use ps2_input_proofs::mouse::ring::MouseRing;
use ps2_input_proofs::prefix::{Prefix, Scan};

fn keyboard(bytes: &[u8]) {
    let (mut prefix, mut held) = (Prefix::IDLE, HeldKeys::new());
    let mut last: HashMap<u32, bool> = HashMap::new();
    let mut pressed_with: HashMap<u32, u32> = HashMap::new();
    let _ = take_events();
    for &b in bytes {
        let Scan::Key { scancode, flags } = prefix.take(b) else { continue };
        let Some(t) = translate(scancode, flags) else { continue };
        let (key, release) = (t.keycode, t.is_release);
        let before = held.code(key);
        let _ = publish(t, 0, false, &mut held);
        let events = take_events();
        // A press the layout gives no code posts nothing and holds nothing.
        if release || events.iter().any(|e| e.kind == INPUT_KIND_KEY_DOWN) {
            last.insert(key, !release);
        }
        for ev in events {
            match ev.kind {
                INPUT_KIND_KEY_DOWN => {
                    pressed_with.insert(key, ev.code);
                }
                INPUT_KIND_KEY_UP if release && before.is_some() => {
                    let code = pressed_with.remove(&key);
                    assert_eq!(code, Some(ev.code), "a release under another code");
                }
                _ => {}
            }
        }
    }
    for (key, down) in last {
        assert!(down || held.code(key).is_none(), "key {key:#x} stuck down after its break");
    }
}

fn aux(bytes: &[u8], wheel: bool) {
    let (mut p, mut ring) = (MouseParser::new(wheel), MouseRing::new());
    let mut now = 0u64;
    for (i, &b) in bytes.iter().enumerate() {
        now += u64::from(i as u8 & 0x0f) * 7;
        p.absorb(b, now, &mut ring);
        while let Some(ev) = ring.pop() {
            assert!((-256..=255).contains(&ev.dx) && (-255..=256).contains(&ev.dy));
            assert_eq!(ev.buttons & !0x07, 0);
            assert!(wheel || ev.dz == 0);
        }
    }
}

fuzz_target!(|data: &[u8]| {
    let Some((&split, rest)) = data.split_first() else { return };
    let cut = usize::from(split).min(rest.len());
    keyboard(&rest[..cut]);
    aux(&rest[cut..], split & 1 == 1);
});
