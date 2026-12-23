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
//! Any bytes as a stream of touch frames, through the gesture engine of the
//! touchpad drivers as it ships (`input/gesture/`): eleven bytes a frame,
//! any coordinates, any pad size down to none and up to the widest a
//! descriptor names, any count of contacts, tips, clickpad presses and
//! confidence. No frame panics the engine; no frame moves the cursor more
//! than the motion cap on either axis; no frame scrolls more notches than
//! the pad is tall in notches; over the stream every press is released
//! once, never twice, so the clicks it posts stay paired; and no two-finger
//! tap clicks while the clickpad button is held or changes.

#![no_main]

use i2c_hid_proofs::hid::TouchSample;
use i2c_hid_proofs::input::TouchGesture;
use libfuzzer_sys::fuzz_target;

/// The per-report motion cap (MOTION_CAP in input/gesture/tuning.rs).
const MOTION_CAP: i32 = 36;
/// Wheel notches a full pad height gives (SCROLL_NOTCHES_PER_PAD there).
const NOTCHES: i32 = 32;

fn frame(f: &[u8; 11]) -> TouchSample {
    let wide = f[8] & 0x80 != 0;
    let max = |lo: u8, hi: u8| match wide {
        true => i32::MAX >> (lo & 31),
        false => i32::from(i16::from_le_bytes([lo, hi])),
    };
    let at = |lo: u8, hi: u8| match wide {
        true => u32::from_le_bytes([lo, hi, lo, hi]),
        false => u32::from(u16::from_le_bytes([lo, hi])),
    };
    TouchSample {
        x: at(f[0], f[1]),
        y: at(f[2], f[3]),
        x_max: max(f[4], f[5]),
        y_max: max(f[6], f[7]),
        tip: f[8] & 1 != 0,
        button: f[8] & 2 != 0,
        confidence: f[8] & 4 == 0,
        contacts: u32::from(f[9] & 7),
        contact_id: (f[8] & 8 != 0).then_some(u32::from(f[10] & 3)),
    }
}

fuzz_target!(|data: &[u8]| {
    let mut g = TouchGesture::default();
    let mut held = false;
    for f in data.chunks_exact(11) {
        let s = frame(f.try_into().expect("eleven bytes"));
        let a = g.on_touch(&s);
        if let Some((dx, dy)) = a.motion {
            assert!(dx.abs() <= MOTION_CAP && dy.abs() <= MOTION_CAP, "a jump of {dx},{dy}");
        }
        assert!(a.wheel.abs() <= NOTCHES, "{} notches in one frame", a.wheel);
        let pressing = held || a.button_down || a.button_up;
        assert!(!(a.secondary && pressing), "a secondary click under the clickpad press");
        match (a.button_down, a.button_up) {
            (true, true) => assert!(!held, "a click inside a press"),
            (true, false) => {
                assert!(!held, "a press inside a press");
                held = true;
            }
            (false, true) => {
                assert!(held, "a release with nothing pressed");
                held = false;
            }
            (false, false) => {}
        }
    }
});
